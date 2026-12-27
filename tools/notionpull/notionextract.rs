use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fs;
use std::io::{self, Cursor, IsTerminal, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{anyhow, bail, Context, Result};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use clap::{Args, Parser, Subcommand};
use percent_encoding::{percent_decode_str, utf8_percent_encode, AsciiSet, CONTROLS};
use rand::RngCore;
use rayon::prelude::*;
use reqwest::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, RETRY_AFTER};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::process::{Child, ChildStdout, Command as TokioCommand};
use tokio::sync::{Mutex, Notify, RwLock};
use zip::ZipArchive;

const MAX_ZIP_DEPTH: usize = 4;
const DEFAULT_MCP_URL: &str = "https://mcp.notion.com/mcp";
const MCP_PROTOCOL_VERSION: &str = "2025-03-26";
const MAX_HTTP_RETRIES: usize = 12;

const LINK_ENCODE_SET: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'\'')
    .add(b'(')
    .add(b')')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'[')
    .add(b'\\')
    .add(b']')
    .add(b'^')
    .add(b'`')
    .add(b'{')
    .add(b'|')
    .add(b'}');

const QUERY_ENCODE_SET: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'$')
    .add(b'%')
    .add(b'&')
    .add(b'+')
    .add(b',')
    .add(b'/')
    .add(b':')
    .add(b';')
    .add(b'<')
    .add(b'=')
    .add(b'>')
    .add(b'?')
    .add(b'@')
    .add(b'[')
    .add(b'\\')
    .add(b']')
    .add(b'^')
    .add(b'`')
    .add(b'{')
    .add(b'|')
    .add(b'}');

#[derive(Debug, Parser)]
#[command(
    name = "notionextract",
    version,
    about = "Fast Notion MCP syncer and Markdown/CSV export normalizer for CentralizedNLP"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Authenticate with Notion's hosted MCP server via OAuth 2.1 + PKCE
    Auth(AuthArgs),
    /// List available tools and input schemas exposed by the Notion MCP server
    Tools(ToolsArgs),
    /// Crawl and sync Notion pages/databases directly via Notion MCP into notiondata/
    Sync(SyncArgs),
    /// Normalize one or more Notion Markdown & CSV export .zip files or folders into notiondata/
    Ingest(IngestArgs),
}

#[derive(Debug, Args)]
struct AuthArgs {
    /// Notion MCP Streamable HTTP endpoint
    #[arg(long, default_value = DEFAULT_MCP_URL)]
    mcp_url: String,

    /// Path to store OAuth tokens (defaults to ~/.config/notionextract/oauth.json)
    #[arg(long)]
    token_file: Option<PathBuf>,

    /// Force a fresh OAuth login even if a token already exists
    #[arg(long, default_value_t = false)]
    force: bool,

    /// Print the OAuth URL instead of automatically launching a browser
    #[arg(long, default_value_t = false)]
    no_browser: bool,
}

#[derive(Debug, Args)]
struct ToolsArgs {
    /// Notion MCP Streamable HTTP endpoint
    #[arg(long, default_value = DEFAULT_MCP_URL)]
    mcp_url: String,

    /// Bearer token override (otherwise loaded from --token-file)
    #[arg(long, env = "NOTION_MCP_TOKEN")]
    token: Option<String>,

    /// Path to stored OAuth credentials
    #[arg(long)]
    token_file: Option<PathBuf>,

    /// Print full JSON schemas for every tool
    #[arg(long, default_value_t = false)]
    schemas: bool,
}

#[derive(Debug, Args)]
struct SyncArgs {
    /// Destination directory for synced Notion files
    #[arg(long, default_value = "notiondata")]
    out: PathBuf,

    /// Path to sidebar_map.json (auto-detected if omitted)
    #[arg(long)]
    sidebar_map: Option<PathBuf>,

    /// Notion MCP Streamable HTTP endpoint
    #[arg(long, default_value = DEFAULT_MCP_URL)]
    mcp_url: String,

    /// Bearer token override (otherwise loaded/refreshed from --token-file)
    #[arg(long, env = "NOTION_MCP_TOKEN")]
    token: Option<String>,

    /// Path to stored OAuth credentials
    #[arg(long)]
    token_file: Option<PathBuf>,

    /// Number of concurrent async workers fetching Notion pages via MCP
    #[arg(long, default_value_t = 4)]
    concurrency: usize,

    /// Maximum MCP requests per minute across all workers (0 = unthrottled; Notion Free/Plus cap is 180)
    #[arg(long, default_value_t = 120)]
    rate_limit: u32,

    /// Keep database .csv tables with all rows, but skip fetching individual database row page bodies
    #[arg(long, default_value_t = false)]
    skip_db_rows: bool,

    /// Re-query database views and only re-fetch row pages whose edited timestamp changed
    #[arg(long, default_value_t = false)]
    refresh_dbs: bool,

    /// Maximum subpage recursion depth from sidebar roots
    #[arg(long, default_value_t = 8)]
    max_depth: usize,

    /// Optional cap on total pages fetched (useful for quick smoke tests)
    #[arg(long)]
    max_pages: Option<usize>,

    /// Comma-separated section filter (e.g. Software,Firmware); defaults to all sections
    #[arg(long)]
    sections: Option<String>,

    /// Do not prepend YAML frontmatter to Markdown files
    #[arg(long, default_value_t = false)]
    no_frontmatter: bool,

    /// Keep existing files in --out instead of wiping --out before writing
    #[arg(long, default_value_t = false)]
    no_clean: bool,

    /// Ignore local MCP response cache and re-fetch every page from Notion
    #[arg(long, default_value_t = false)]
    fresh: bool,

    /// Path to local MCP fetch cache (defaults to ~/.cache/notionextract/mcp_cache.json)
    #[arg(long)]
    cache_file: Option<PathBuf>,

    /// Print OAuth URL instead of auto-opening browser if login is needed
    #[arg(long, default_value_t = false)]
    no_browser: bool,

    /// Print one progress line per page instead of an in-place progress bar
    #[arg(short, long, default_value_t = false)]
    verbose: bool,
}

#[derive(Debug, Args)]
struct IngestArgs {
    /// One or more Notion export .zip files or extracted directories
    #[arg(required = true)]
    inputs: Vec<PathBuf>,

    /// Destination directory for normalized Notion files
    #[arg(long, default_value = "notiondata")]
    out: PathBuf,

    /// Path to sidebar_map.json (auto-detected if omitted)
    #[arg(long)]
    sidebar_map: Option<PathBuf>,

    /// Do not prepend YAML frontmatter to Markdown files
    #[arg(long, default_value_t = false)]
    no_frontmatter: bool,

    /// Skip copying non-Markdown/CSV media and binary attachments
    #[arg(long, default_value_t = false)]
    skip_media: bool,

    /// Warn (or skip with --skip-oversized) when an asset exceeds this size in MB
    #[arg(long, default_value_t = 95.0)]
    max_asset_mb: f64,

    /// Skip assets exceeding --max-asset-mb instead of copying them
    #[arg(long, default_value_t = false)]
    skip_oversized: bool,

    /// Keep existing files in --out instead of wiping --out before writing
    #[arg(long, default_value_t = false)]
    no_clean: bool,
}

#[derive(Debug, Clone)]
struct RawEntry {
    raw_segments: Vec<String>,
    bytes: Vec<u8>,
}

#[derive(Debug, Clone, Deserialize)]
struct SidebarMap {
    workspace: String,
    base_url: String,
    sections: Vec<SidebarSection>,
}

#[derive(Debug, Clone, Deserialize)]
struct SidebarSection {
    name: String,
    #[allow(dead_code)]
    kind: String,
    roots: Vec<SidebarRoot>,
}

#[derive(Debug, Clone, Deserialize)]
struct SidebarRoot {
    title: String,
    id: String,
    #[serde(default)]
    aliases: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum EntryKind {
    Markdown,
    Csv,
    Asset,
}

#[derive(Debug, Clone)]
struct PlannedEntry {
    raw_path: String,
    out_path: String,
    title: String,
    notion_id: Option<String>,
    section: String,
    kind: EntryKind,
    bytes: Vec<u8>,
}

#[derive(Debug)]
struct LayoutPlan {
    entries: Vec<PlannedEntry>,
    raw_path_map: HashMap<String, String>,
    id_to_path: HashMap<String, String>,
    unmapped_roots: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum EntityKey {
    NotionId(String),
    Plain(String),
}

#[derive(Debug, Clone, Serialize)]
struct ManifestRecord {
    notion_id: Option<String>,
    title: String,
    section: String,
    path: String,
    notion_url: Option<String>,
    kind: &'static str,
}

impl ManifestRecord {
    fn kind_str(kind: EntryKind) -> &'static str {
        match kind {
            EntryKind::Markdown => "page",
            EntryKind::Csv => "database",
            EntryKind::Asset => "asset",
        }
    }
}

struct PreparedWrite {
    rel_path: String,
    bytes: Vec<u8>,
    rewritten_links: usize,
    record: ManifestRecord,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredOAuth {
    client_id: String,
    #[serde(default)]
    client_secret: Option<String>,
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    expires_at_unix: Option<u64>,
    token_endpoint: String,
    resource: String,
}

#[derive(Debug, Clone, Deserialize)]
struct OAuthServerMetadata {
    authorization_endpoint: String,
    token_endpoint: String,
    registration_endpoint: Option<String>,
    #[serde(default)]
    scopes_supported: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct DynamicClientResponse {
    client_id: String,
    #[serde(default)]
    client_secret: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct TokenResponse {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    expires_in: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
struct McpTool {
    name: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default, rename = "inputSchema")]
    input_schema: Value,
}

#[derive(Debug, Clone)]
struct ChildRef {
    id: String,
    title: String,
    data_source_url: Option<String>,
    last_edited_at: Option<String>,
}

#[derive(Debug, Clone)]
struct ParsedView {
    view_id: String,
    data_source_url: Option<String>,
    view_type: String,
    has_filter: bool,
    filter_signature: String,
}

#[derive(Debug, Clone)]
struct ParsedFetch {
    title: Option<String>,
    url: Option<String>,
    markdown: String,
    children: Vec<ChildRef>,
    data_sources: Vec<String>,
    data_source_owners: HashMap<String, String>,
    views: Vec<ParsedView>,
    last_edited_at: Option<String>,
}

#[derive(Debug, Clone)]
struct CrawlTask {
    id: String,
    section: String,
    parent_rel_dir: Vec<String>,
    expected_title: String,
    depth: usize,
    data_source_url: Option<String>,
    expected_edited_at: Option<String>,
}

#[derive(Debug, Clone)]
struct FetchedDoc {
    id: String,
    section: String,
    parent_rel_dir: Vec<String>,
    title: String,
    url: String,
    markdown: String,
    csv: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct McpCache {
    fetches: HashMap<String, String>,
    data_sources: HashMap<String, String>,
    #[serde(default)]
    row_edited_at: HashMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EndpointKind {
    General,
    QueryDataSource,
    Search,
}

struct PacerState {
    max_rpm: u32,
    active_rpm: u32,
    next_slot: Instant,
    next_query_slot: Instant,
    next_search_slot: Instant,
    window: VecDeque<Instant>,
    cooldown_until: Option<Instant>,
    clean_streak: u32,
}

struct RatePacer {
    state: Mutex<PacerState>,
}

impl RatePacer {
    fn new(req_per_min: u32) -> Self {
        let now = Instant::now();
        Self {
            state: Mutex::new(PacerState {
                max_rpm: req_per_min,
                active_rpm: req_per_min,
                next_slot: now,
                next_query_slot: now,
                next_search_slot: now,
                window: VecDeque::new(),
                cooldown_until: None,
                clean_streak: 0,
            }),
        }
    }

    async fn acquire(&self, kind: EndpointKind) {
        loop {
            let sleep_dur = {
                let mut st = self.state.lock().await;
                let now = Instant::now();

                if let Some(until) = st.cooldown_until {
                    if until > now {
                        Some(until - now)
                    } else {
                        st.cooldown_until = None;
                        None
                    }
                } else {
                    None
                }
            };
            if let Some(d) = sleep_dur {
                tokio::time::sleep(d).await;
                continue;
            }

            let wait = {
                let mut st = self.state.lock().await;
                let now = Instant::now();
                if let Some(until) = st.cooldown_until {
                    if until > now {
                        Some(until - now)
                    } else {
                        st.cooldown_until = None;
                        Some(Duration::ZERO)
                    }
                } else if st.max_rpm == 0 {
                    return;
                } else {
                    let cutoff = now.checked_sub(Duration::from_secs(60)).unwrap_or(now);
                    while st.window.front().is_some_and(|&t| t <= cutoff) {
                        st.window.pop_front();
                    }

                    if st.window.len() >= st.active_rpm as usize {
                        let ready =
                            st.window[0] + Duration::from_secs(60) + Duration::from_millis(50);
                        Some(
                            ready
                                .saturating_duration_since(now)
                                .max(Duration::from_millis(50)),
                        )
                    } else {
                        let min_gap =
                            Duration::from_secs_f64(60.0 / f64::from(st.active_rpm.max(1)));
                        let mut ready = st.next_slot.max(now);
                        match kind {
                            EndpointKind::General => {}
                            EndpointKind::QueryDataSource => {
                                ready = ready.max(st.next_query_slot);
                            }
                            EndpointKind::Search => {
                                ready = ready.max(st.next_search_slot);
                            }
                        }

                        if ready > now {
                            Some(ready - now)
                        } else {
                            // Zero-burst dispatch: advance slots from `now` so pauses never accumulate burst credit.
                            st.next_slot = now + min_gap;
                            match kind {
                                EndpointKind::General => {}
                                EndpointKind::QueryDataSource => {
                                    st.next_query_slot = now + Duration::from_millis(500);
                                }
                                EndpointKind::Search => {
                                    st.next_search_slot = now + Duration::from_millis(2_500);
                                }
                            }
                            st.window.push_back(now);
                            None
                        }
                    }
                }
            };

            match wait {
                Some(d) if !d.is_zero() => tokio::time::sleep(d).await,
                Some(_) => continue,
                None => return,
            }
        }
    }

    async fn on_rate_limit(&self, duration: Duration) -> (bool, u32) {
        let until = Instant::now() + duration;
        let mut st = self.state.lock().await;
        st.clean_streak = 0;
        let extended = match st.cooldown_until {
            Some(existing) if existing >= until => false,
            _ => {
                st.cooldown_until = Some(until);
                st.next_slot = until;
                st.next_query_slot = until;
                st.next_search_slot = until;
                if st.max_rpm > 0 {
                    st.active_rpm = ((st.active_rpm * 3) / 4).max(30).min(st.active_rpm);
                }
                true
            }
        };
        (extended, st.active_rpm)
    }

    async fn on_success(&self) {
        let mut st = self.state.lock().await;
        if st.max_rpm == 0 || st.active_rpm >= st.max_rpm {
            return;
        }
        st.clean_streak += 1;
        if st.clean_streak >= 60 {
            st.active_rpm = (st.active_rpm + 5).min(st.max_rpm);
            st.clean_streak = 0;
        }
    }

    fn status_snapshot(&self) -> (u32, Option<Duration>) {
        let Ok(st) = self.state.try_lock() else {
            return (0, None);
        };
        let now = Instant::now();
        let cooldown = st
            .cooldown_until
            .and_then(|until| until.checked_duration_since(now));
        (st.active_rpm, cooldown)
    }

    #[cfg(test)]
    async fn active_rpm(&self) -> u32 {
        self.state.lock().await.active_rpm
    }
}

struct SyncProgress {
    start: Instant,
    discovered: AtomicUsize,
    completed: AtomicUsize,
    cache_hits: AtomicUsize,
    csvs: AtomicUsize,
    errors: AtomicUsize,
    max_pages: Option<usize>,
    last_item: std::sync::Mutex<String>,
    tty_bar: bool,
    render_lock: std::sync::Mutex<()>,
}

impl SyncProgress {
    fn new(start: Instant, initial_total: usize, max_pages: Option<usize>, verbose: bool) -> Self {
        let initial = max_pages.map_or(initial_total, |cap| initial_total.min(cap));
        Self {
            start,
            discovered: AtomicUsize::new(initial),
            completed: AtomicUsize::new(0),
            cache_hits: AtomicUsize::new(0),
            csvs: AtomicUsize::new(0),
            errors: AtomicUsize::new(0),
            max_pages,
            last_item: std::sync::Mutex::new(String::new()),
            tty_bar: !verbose && io::stderr().is_terminal(),
            render_lock: std::sync::Mutex::new(()),
        }
    }

    fn add_discovered(&self, count: usize) {
        if count == 0 {
            return;
        }
        if let Some(cap) = self.max_pages {
            let mut cur = self.discovered.load(Ordering::Relaxed);
            loop {
                let next = cur.saturating_add(count).min(cap);
                match self.discovered.compare_exchange_weak(
                    cur,
                    next,
                    Ordering::Relaxed,
                    Ordering::Relaxed,
                ) {
                    Ok(_) => break,
                    Err(actual) => cur = actual,
                }
            }
        } else {
            self.discovered.fetch_add(count, Ordering::Relaxed);
        }
    }

    fn record_cache_hit(&self) {
        self.cache_hits.fetch_add(1, Ordering::Relaxed);
    }

    fn record_done(&self, section: &str, title: &str, added: usize, has_csv: bool) {
        self.add_discovered(added);
        if has_csv {
            self.csvs.fetch_add(1, Ordering::Relaxed);
        }
        self.completed.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut guard) = self.last_item.lock() {
            *guard = format!("{section}/{title}");
        }
    }

    fn record_error(&self, title: &str) {
        self.errors.fetch_add(1, Ordering::Relaxed);
        self.completed.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut guard) = self.last_item.lock() {
            *guard = format!("failed: {title}");
        }
    }

    fn format_status(
        &self,
        http_requests: usize,
        active_rpm: u32,
        cooldown: Option<Duration>,
    ) -> String {
        let done = self.completed.load(Ordering::Relaxed);
        let total = self.discovered.load(Ordering::Relaxed).max(done);
        let cached = self.cache_hits.load(Ordering::Relaxed);
        let csvs = self.csvs.load(Ordering::Relaxed);
        let errs = self.errors.load(Ordering::Relaxed);
        let elapsed = self.start.elapsed();
        let elapsed_secs = elapsed.as_secs_f64();

        let pct = done
            .saturating_mul(100)
            .checked_div(total)
            .unwrap_or(100)
            .min(100);
        let req_per_min = if elapsed_secs >= 0.5 {
            (http_requests as f64 * 60.0 / elapsed_secs).round() as usize
        } else {
            0
        };

        let remaining = total.saturating_sub(done);
        let eta = estimate_eta(remaining, done, cached, elapsed_secs, active_rpm);
        let label = self
            .last_item
            .lock()
            .map(|s| truncate_display(&s, 36))
            .unwrap_or_default();

        let bar = render_bar(done, total, 20);
        let mut line =
            format!("[{bar}] {done}/{total} ({pct:>3}%) | {req_per_min} req/m | cache {cached}");
        if csvs > 0 {
            line.push_str(&format!(" | {csvs} DBs"));
        }
        if errs > 0 {
            line.push_str(&format!(" | {errs} err"));
        }
        if let Some(cd) = cooldown {
            line.push_str(&format!(" | paused {}s", cd.as_secs().max(1)));
        } else {
            line.push_str(&format!(
                " | {} eta {eta}",
                format_duration_compact(elapsed)
            ));
        }
        if !label.is_empty() {
            line.push_str(&format!(" | {label}"));
        }
        line
    }

    fn render_tty(&self, client: &McpClient) {
        if !self.tty_bar {
            return;
        }
        let (active_rpm, cooldown) = client.pacer.status_snapshot();
        let line = self.format_status(client.http_request_count(), active_rpm, cooldown);
        let _guard = self.render_lock.lock();
        let mut err = io::stderr().lock();
        let _ = write!(err, "\r\x1b[2K{line}");
        let _ = err.flush();
    }

    fn print_item_line(&self, client: &McpClient, section: &str, title: &str, added: usize) {
        if self.tty_bar {
            self.render_tty(client);
            return;
        }
        let done = self.completed.load(Ordering::Relaxed);
        let total = self.discovered.load(Ordering::Relaxed).max(done);
        let cached = self.cache_hits.load(Ordering::Relaxed);
        let pct = done
            .saturating_mul(100)
            .checked_div(total)
            .unwrap_or(100)
            .min(100);
        let elapsed_secs = self.start.elapsed().as_secs_f64();
        let req_per_min = if elapsed_secs >= 0.5 {
            (client.http_request_count() as f64 * 60.0 / elapsed_secs).round() as usize
        } else {
            0
        };
        let (active_rpm, _) = client.pacer.status_snapshot();
        let eta = estimate_eta(
            total.saturating_sub(done),
            done,
            cached,
            elapsed_secs,
            active_rpm,
        );
        println!(
            "[{done}/{total} {pct:>3}% | {req_per_min} req/m | cache {cached} | eta {eta}] {section}/{title} (+{added} children)"
        );
    }

    fn print_warning(&self, msg: &str) {
        let _guard = self.render_lock.lock();
        if self.tty_bar {
            let mut err = io::stderr().lock();
            let _ = writeln!(err, "\r\x1b[2K{msg}");
            let _ = err.flush();
        } else {
            eprintln!("{msg}");
        }
    }

    fn finish(&self, client: &McpClient) {
        if !self.tty_bar {
            return;
        }
        let (active_rpm, _) = client.pacer.status_snapshot();
        let line = self.format_status(client.http_request_count(), active_rpm, None);
        let _guard = self.render_lock.lock();
        let mut err = io::stderr().lock();
        let _ = writeln!(err, "\r\x1b[2K{line}");
        let _ = err.flush();
    }
}

fn render_bar(done: usize, total: usize, width: usize) -> String {
    let filled = done
        .min(total)
        .saturating_mul(width)
        .checked_div(total)
        .unwrap_or(width);
    let mut bar = String::with_capacity(width * 3);
    for _ in 0..filled {
        bar.push('█');
    }
    for _ in filled..width {
        bar.push('░');
    }
    bar
}

fn estimate_eta(
    remaining: usize,
    done: usize,
    cached: usize,
    elapsed_secs: f64,
    active_rpm: u32,
) -> String {
    if remaining == 0 {
        return "00:00".to_owned();
    }
    let live_done = done.saturating_sub(cached);
    let secs = if live_done >= 3 && elapsed_secs >= 1.0 {
        Some((remaining as f64 / (live_done as f64 / elapsed_secs)).round() as u64)
    } else if active_rpm > 0 {
        Some(((remaining as f64 * 60.0) / f64::from(active_rpm)).round() as u64)
    } else {
        None
    };
    match secs {
        Some(s) => format_duration_compact(Duration::from_secs(s)),
        None => "--:--".to_owned(),
    }
}

fn format_duration_compact(d: Duration) -> String {
    let secs = d.as_secs();
    let hours = secs / 3600;
    let mins = (secs % 3600) / 60;
    let rem = secs % 60;
    if hours > 0 {
        format!("{hours}h{mins:02}m")
    } else {
        format!("{mins:02}:{rem:02}")
    }
}

fn truncate_display(text: &str, max_chars: usize) -> String {
    let clean: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let count = clean.chars().count();
    if count <= max_chars {
        return clean;
    }
    let keep = max_chars.saturating_sub(1);
    let mut out: String = clean.chars().take(keep).collect();
    out.push('…');
    out
}

fn eprint_notice(msg: &str) {
    let mut err = io::stderr().lock();
    if io::stderr().is_terminal() {
        let _ = writeln!(err, "\r\x1b[2K{msg}");
    } else {
        let _ = writeln!(err, "{msg}");
    }
    let _ = err.flush();
}

fn render_write_progress(label: &str, done: usize, total: usize) {
    if !io::stderr().is_terminal() || total == 0 {
        return;
    }
    let pct = (done.saturating_mul(100) / total).min(100);
    let bar = render_bar(done, total, 20);
    let mut err = io::stderr().lock();
    let _ = write!(err, "\r\x1b[2K{label} [{bar}] {done}/{total} ({pct:>3}%)");
    if done >= total {
        let _ = writeln!(err);
    }
    let _ = err.flush();
}

struct McpClient {
    http: reqwest::Client,
    endpoint: String,
    token: RwLock<String>,
    session_id: RwLock<Option<String>>,
    next_id: AtomicU64,
    oauth_store: Option<(PathBuf, Mutex<StoredOAuth>)>,
    pacer: RatePacer,
    http_requests: AtomicUsize,
    rate_limit_hits: AtomicUsize,
    rows_mode_exhausted: AtomicBool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Auth(args) => run_auth(args).await,
        Commands::Tools(args) => run_tools(args).await,
        Commands::Sync(args) => run_sync(args).await,
        Commands::Ingest(args) => run_ingest(args),
    }
}

fn default_token_file() -> Result<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return Ok(PathBuf::from(xdg).join("notionextract").join("oauth.json"));
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return Ok(PathBuf::from(home)
                .join(".config")
                .join("notionextract")
                .join("oauth.json"));
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.trim().is_empty() {
            return Ok(PathBuf::from(appdata)
                .join("notionextract")
                .join("oauth.json"));
        }
    }
    let home =
        std::env::var("USERPROFILE").context("neither HOME, APPDATA, nor USERPROFILE is set")?;
    Ok(PathBuf::from(home)
        .join(".config")
        .join("notionextract")
        .join("oauth.json"))
}

fn default_cache_file() -> Result<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME") {
        if !xdg.trim().is_empty() {
            return Ok(PathBuf::from(xdg)
                .join("notionextract")
                .join("mcp_cache.json"));
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return Ok(PathBuf::from(home)
                .join(".cache")
                .join("notionextract")
                .join("mcp_cache.json"));
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.trim().is_empty() {
            return Ok(PathBuf::from(local)
                .join("notionextract")
                .join("mcp_cache.json"));
        }
    }
    let home = std::env::var("USERPROFILE")
        .context("neither HOME, LOCALAPPDATA, nor USERPROFILE is set")?;
    Ok(PathBuf::from(home)
        .join(".cache")
        .join("notionextract")
        .join("mcp_cache.json"))
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn mcp_origin(mcp_url: &str) -> Result<String> {
    let trimmed = mcp_url.trim_end_matches('/');
    let Some(scheme_end) = trimmed.find("://") else {
        bail!("invalid --mcp-url (missing scheme): {mcp_url}");
    };
    let rest = &trimmed[scheme_end + 3..];
    let host_end = rest.find('/').unwrap_or(rest.len());
    Ok(trimmed[..scheme_end + 3 + host_end].to_owned())
}

fn pkce_challenge(verifier: &str) -> String {
    let hash = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(hash)
}

fn generate_random_b64url(num_bytes: usize) -> String {
    let mut bytes = vec![0u8; num_bytes];
    rand::thread_rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(&bytes)
}

fn encode_query_component(val: &str) -> String {
    utf8_percent_encode(val, QUERY_ENCODE_SET).to_string()
}

fn save_oauth_token(path: &Path, token: &StoredOAuth) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create token directory {}", parent.display()))?;
    }
    let json = serde_json::to_string_pretty(token)?;
    fs::write(path, json).with_context(|| format!("failed to write {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))
            .with_context(|| format!("failed to chmod 600 {}", path.display()))?;
    }
    Ok(())
}

fn load_oauth_token(path: &Path) -> Result<Option<StoredOAuth>> {
    if !path.is_file() {
        return Ok(None);
    }
    let raw = fs::read_to_string(path)
        .with_context(|| format!("failed to read token file {}", path.display()))?;
    let parsed: StoredOAuth = serde_json::from_str(&raw)
        .with_context(|| format!("invalid JSON in token file {}", path.display()))?;
    Ok(Some(parsed))
}

fn build_http_client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(format!("notionextract/{}", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(90))
        .pool_max_idle_per_host(16)
        .build()
        .context("failed to build HTTP client")
}

async fn discover_oauth_metadata(
    http: &reqwest::Client,
    mcp_url: &str,
) -> Result<(OAuthServerMetadata, String)> {
    let origin = mcp_origin(mcp_url)?;
    let prm_url = format!("{origin}/.well-known/oauth-protected-resource");
    let mut resource = origin.clone();
    let mut auth_server = origin.clone();

    if let Ok(resp) = http.get(&prm_url).send().await {
        if resp.status().is_success() {
            if let Ok(val) = resp.json::<Value>().await {
                if let Some(res) = val.get("resource").and_then(Value::as_str) {
                    resource = res.to_owned();
                }
                if let Some(first_as) = val
                    .get("authorization_servers")
                    .and_then(Value::as_array)
                    .and_then(|arr| arr.first())
                    .and_then(Value::as_str)
                {
                    auth_server = first_as.trim_end_matches('/').to_owned();
                }
            }
        }
    }

    let as_url = format!("{auth_server}/.well-known/oauth-authorization-server");
    let resp = http
        .get(&as_url)
        .send()
        .await
        .with_context(|| format!("failed to query OAuth metadata at {as_url}"))?;
    if !resp.status().is_success() {
        bail!(
            "OAuth metadata discovery at {as_url} returned HTTP {}",
            resp.status()
        );
    }
    let meta: OAuthServerMetadata = resp
        .json()
        .await
        .context("failed to parse OAuth authorization server metadata")?;
    Ok((meta, resource))
}

async fn interactive_oauth_login(
    http: &reqwest::Client,
    mcp_url: &str,
    token_path: &Path,
    no_browser: bool,
) -> Result<StoredOAuth> {
    let (meta, resource) = discover_oauth_metadata(http, mcp_url).await?;
    let registration_endpoint = meta.registration_endpoint.ok_or_else(|| {
        anyhow!("MCP OAuth server does not advertise a registration_endpoint for DCR")
    })?;

    let (callback_listener, port) = start_callback_listener().await?;
    let redirect_uri = format!("http://127.0.0.1:{port}/callback");

    let reg_body = json!({
        "client_name": "notionextract",
        "redirect_uris": [redirect_uri],
        "grant_types": ["authorization_code", "refresh_token"],
        "response_types": ["code"],
        "token_endpoint_auth_method": "none"
    });
    let reg_resp = http
        .post(&registration_endpoint)
        .json(&reg_body)
        .send()
        .await
        .with_context(|| {
            format!("dynamic client registration failed at {registration_endpoint}")
        })?;
    if !reg_resp.status().is_success() {
        let status = reg_resp.status();
        let text = reg_resp.text().await.unwrap_or_default();
        bail!("OAuth client registration failed (HTTP {status}): {text}");
    }
    let client: DynamicClientResponse = reg_resp
        .json()
        .await
        .context("failed to parse dynamic client registration response")?;

    let code_verifier = generate_random_b64url(32);
    let code_challenge = pkce_challenge(&code_verifier);
    let state = generate_random_b64url(24);
    let scope = if meta.scopes_supported.iter().any(|s| s == "default") {
        "default"
    } else {
        meta.scopes_supported
            .first()
            .map(String::as_str)
            .unwrap_or("default")
    };

    let auth_url = format!(
        "{}?response_type=code&client_id={}&redirect_uri={}&code_challenge={}&code_challenge_method=S256&state={}&scope={}&resource={}",
        meta.authorization_endpoint,
        encode_query_component(&client.client_id),
        encode_query_component(&redirect_uri),
        encode_query_component(&code_challenge),
        encode_query_component(&state),
        encode_query_component(scope),
        encode_query_component(&resource),
    );

    println!("Authorize Notion MCP access in your browser:");
    println!("  {auth_url}\n");
    if !no_browser {
        if let Err(err) = open_url_in_browser(&auth_url) {
            eprintln!("note: could not auto-open browser ({err}); open the URL above manually.");
        }
    }
    println!("Waiting for OAuth callback on http://127.0.0.1:{port}/callback ...");
    println!("(If the browser cannot reach localhost, paste the full redirected callback URL here and press Enter.)");

    let code = wait_for_oauth_callback(callback_listener, &state).await?;

    let mut form: Vec<(&str, String)> = vec![
        ("grant_type", "authorization_code".to_owned()),
        ("code", code),
        ("redirect_uri", redirect_uri),
        ("client_id", client.client_id.clone()),
        ("code_verifier", code_verifier),
        ("resource", resource.clone()),
    ];
    if let Some(ref secret) = client.client_secret {
        form.push(("client_secret", secret.clone()));
    }

    let tok_resp = http
        .post(&meta.token_endpoint)
        .form(&form)
        .send()
        .await
        .with_context(|| format!("token exchange failed at {}", meta.token_endpoint))?;
    if !tok_resp.status().is_success() {
        let status = tok_resp.status();
        let text = tok_resp.text().await.unwrap_or_default();
        bail!("OAuth token exchange failed (HTTP {status}): {text}");
    }
    let tok: TokenResponse = tok_resp
        .json()
        .await
        .context("failed to parse OAuth token response")?;

    let stored = StoredOAuth {
        client_id: client.client_id,
        client_secret: client.client_secret,
        access_token: tok.access_token,
        refresh_token: tok.refresh_token,
        expires_at_unix: tok.expires_in.map(|secs| unix_now().saturating_add(secs)),
        token_endpoint: meta.token_endpoint,
        resource,
    };
    save_oauth_token(token_path, &stored)?;
    println!(
        "Saved Notion MCP OAuth credentials to {}",
        token_path.display()
    );
    Ok(stored)
}

async fn refresh_oauth_token(
    http: &reqwest::Client,
    token_path: &Path,
    stored: &mut StoredOAuth,
) -> Result<String> {
    let Some(refresh_tok) = stored.refresh_token.clone() else {
        bail!("OAuth access token expired and no refresh_token is stored; run `notionextract auth --force`");
    };
    let mut form: Vec<(&str, String)> = vec![
        ("grant_type", "refresh_token".to_owned()),
        ("refresh_token", refresh_tok),
        ("client_id", stored.client_id.clone()),
        ("resource", stored.resource.clone()),
    ];
    if let Some(ref secret) = stored.client_secret {
        form.push(("client_secret", secret.clone()));
    }
    let resp = http
        .post(&stored.token_endpoint)
        .form(&form)
        .send()
        .await
        .with_context(|| format!("token refresh failed at {}", stored.token_endpoint))?;
    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        bail!(
            "OAuth token refresh failed (HTTP {status}): {text}. Run `notionextract auth --force`."
        );
    }
    let tok: TokenResponse = resp
        .json()
        .await
        .context("failed to parse refreshed OAuth token response")?;
    stored.access_token = tok.access_token.clone();
    if let Some(rt) = tok.refresh_token {
        stored.refresh_token = Some(rt);
    }
    stored.expires_at_unix = tok.expires_in.map(|secs| unix_now().saturating_add(secs));
    save_oauth_token(token_path, stored)?;
    Ok(tok.access_token)
}

enum CallbackListener {
    Local(TcpListener),
    WslWindows(Box<WslCallbackHelper>),
}

struct WslCallbackHelper {
    child: Child,
    stdout: BufReader<ChildStdout>,
}

const WSL_CALLBACK_PS: &str = r#"
$l = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, 0)
$l.Start()
$p = ([System.Net.IPEndPoint]$l.LocalEndpoint).Port
[Console]::Out.WriteLine("PORT=$p")
[Console]::Out.Flush()
$deadline = (Get-Date).AddMinutes(5)
while ($true) {
  while (-not $l.Pending()) {
    if ((Get-Date) -gt $deadline) { $l.Stop(); exit 1 }
    Start-Sleep -Milliseconds 100
  }
  $c = $l.AcceptTcpClient()
  $s = $c.GetStream()
  $buf = New-Object byte[] 8192
  $n = $s.Read($buf, 0, $buf.Length)
  if ($n -le 0) { $c.Close(); continue }
  $req = [System.Text.Encoding]::UTF8.GetString($buf, 0, $n)
  $line = ($req -split "`r?`n")[0]
  $parts = $line -split " "
  $target = if ($parts.Length -ge 2) { $parts[1] } else { "" }
  if ($target -like "/callback*") {
    $body = "<html><body style='font-family:sans-serif;padding:2rem'><h2>Notion MCP authenticated</h2><p>You can close this tab and return to your terminal.</p></body></html>"
    $bodyBytes = [System.Text.Encoding]::UTF8.GetBytes($body)
    $hdr = "HTTP/1.1 200 OK`r`nContent-Type: text/html; charset=utf-8`r`nContent-Length: $($bodyBytes.Length)`r`nConnection: close`r`n`r`n"
    $hdrBytes = [System.Text.Encoding]::UTF8.GetBytes($hdr)
    $s.Write($hdrBytes, 0, $hdrBytes.Length)
    $s.Write($bodyBytes, 0, $bodyBytes.Length)
    $s.Flush()
    $c.Close()
    $l.Stop()
    [Console]::Out.WriteLine("TARGET=$target")
    [Console]::Out.Flush()
    break
  } else {
    $resp = [System.Text.Encoding]::UTF8.GetBytes("HTTP/1.1 404 Not Found`r`nContent-Length: 0`r`nConnection: close`r`n`r`n")
    $s.Write($resp, 0, $resp.Length)
    $c.Close()
  }
}
"#;

async fn start_callback_listener() -> Result<(CallbackListener, u16)> {
    // On WSL2, Windows browsers often cannot reach inbound WSL2 loopback sockets due to Hyper-V/firewall rules.
    // Binding a one-shot loopback TcpListener on Windows via powershell.exe keeps the callback local to Windows.
    if is_wsl() {
        if let Ok(started) = start_wsl_windows_callback().await {
            return Ok(started);
        }
    }
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .context("failed to bind local OAuth callback listener on 127.0.0.1")?;
    let port = listener.local_addr()?.port();
    Ok((CallbackListener::Local(listener), port))
}

async fn start_wsl_windows_callback() -> Result<(CallbackListener, u16)> {
    // Detach stdin/stderr, run from temp_dir (so Windows never holds an NTFS lock on the repo dir),
    // and pass -NonInteractive so Windows ConPTY never alters WSL TTY flags.
    let mut child = TokioCommand::new("powershell.exe")
        .current_dir(std::env::temp_dir())
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            WSL_CALLBACK_PS,
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .context("failed to spawn Windows OAuth callback helper")?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| anyhow!("missing stdout pipe on Windows callback helper"))?;
    let mut reader = BufReader::new(stdout);
    let mut port_line = String::new();
    tokio::time::timeout(Duration::from_secs(10), reader.read_line(&mut port_line))
        .await
        .context("timed out waiting for Windows callback port")??;
    let port_str = port_line
        .trim()
        .strip_prefix("PORT=")
        .ok_or_else(|| anyhow!("unexpected Windows callback output: {}", port_line.trim()))?;
    let port: u16 = port_str.parse().context("invalid Windows callback port")?;
    Ok((
        CallbackListener::WslWindows(Box::new(WslCallbackHelper {
            child,
            stdout: reader,
        })),
        port,
    ))
}

async fn wait_for_oauth_callback(
    listener: CallbackListener,
    expected_state: &str,
) -> Result<String> {
    let deadline = Duration::from_secs(300);
    let mut stdin_reader = BufReader::new(tokio::io::stdin());
    let mut pasted = String::new();

    tokio::select! {
        res = tokio::time::timeout(deadline, wait_listener_target(listener, expected_state)) => {
            res.context("timed out after 5 minutes waiting for OAuth callback")?
        }
        line_res = read_pasted_callback(&mut stdin_reader, &mut pasted, expected_state) => {
            line_res
        }
    }
}

async fn read_pasted_callback(
    reader: &mut BufReader<tokio::io::Stdin>,
    buf: &mut String,
    expected_state: &str,
) -> Result<String> {
    loop {
        buf.clear();
        let n = reader.read_line(buf).await?;
        if n == 0 {
            // Stdin closed (non-interactive run); wait indefinitely so the socket branch decides.
            std::future::pending::<()>().await;
        }
        let trimmed = buf.trim();
        if trimmed.is_empty() {
            continue;
        }
        match extract_code_from_callback_target(trimmed, expected_state) {
            Ok(code) => return Ok(code),
            Err(err) => {
                eprintln!(
                    "Invalid callback input ({err}); waiting for browser callback or pasted URL..."
                );
            }
        }
    }
}

async fn wait_listener_target(listener: CallbackListener, expected_state: &str) -> Result<String> {
    match listener {
        CallbackListener::WslWindows(mut helper) => {
            let mut line = String::new();
            let n = helper
                .stdout
                .read_line(&mut line)
                .await
                .context("failed reading OAuth callback from Windows helper")?;
            let _ = helper.child.wait().await;
            if n == 0 {
                bail!("Windows OAuth callback helper exited before receiving callback");
            }
            let target = line
                .trim()
                .strip_prefix("TARGET=")
                .ok_or_else(|| anyhow!("unexpected Windows callback line: {}", line.trim()))?;
            extract_code_from_callback_target(target, expected_state)
        }
        CallbackListener::Local(tcp) => wait_local_tcp_callback(&tcp, expected_state).await,
    }
}

async fn wait_local_tcp_callback(listener: &TcpListener, expected_state: &str) -> Result<String> {
    loop {
        let (mut stream, _) = listener
            .accept()
            .await
            .context("failed to accept callback connection")?;

        let mut buf = vec![0u8; 8192];
        let n = stream.read(&mut buf).await.unwrap_or(0);
        if n == 0 {
            continue;
        }
        let req = String::from_utf8_lossy(&buf[..n]);
        let request_line = req.lines().next().unwrap_or("");
        let target = request_line.split_whitespace().nth(1).unwrap_or("");

        // Browsers routinely request /favicon.ico alongside /callback; ignore non-callback hits.
        if !target.starts_with("/callback") {
            let _ = stream
                .write_all(
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                )
                .await;
            continue;
        }

        match extract_code_from_callback_target(target, expected_state) {
            Ok(code) => {
                let body = "<html><body style=\"font-family:sans-serif;padding:2rem\"><h2>Notion MCP authenticated</h2><p>You can close this tab and return to your terminal.</p></body></html>";
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(resp.as_bytes()).await;
                return Ok(code);
            }
            Err(err) => {
                let body = format!(
                    "<html><body><h2>Notion authorization failed</h2><p>{err}</p></body></html>"
                );
                let resp = format!(
                    "HTTP/1.1 400 Bad Request\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(resp.as_bytes()).await;
                return Err(err);
            }
        }
    }
}

fn extract_code_from_callback_target(target: &str, expected_state: &str) -> Result<String> {
    let query = target.split_once('?').map_or(target, |(_, q)| q);
    let params = parse_query_params(query);

    if let Some(err) = params.get("error") {
        let desc = params
            .get("error_description")
            .map(String::as_str)
            .unwrap_or("authorization denied");
        bail!("Notion OAuth authorization failed: {err} ({desc})");
    }

    let got_state = params.get("state").map(String::as_str).unwrap_or("");
    if got_state != expected_state {
        bail!("OAuth callback state mismatch");
    }

    params
        .get("code")
        .cloned()
        .ok_or_else(|| anyhow!("OAuth callback did not contain a `code` parameter"))
}

fn parse_query_params(query: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let key = percent_decode_str(&k.replace('+', " "))
            .decode_utf8_lossy()
            .into_owned();
        let val = percent_decode_str(&v.replace('+', " "))
            .decode_utf8_lossy()
            .into_owned();
        map.insert(key, val);
    }
    map
}

fn is_wsl() -> bool {
    fs::read_to_string("/proc/version")
        .map(|s| {
            let low = s.to_ascii_lowercase();
            low.contains("microsoft") || low.contains("wsl")
        })
        .unwrap_or(false)
}

fn open_url_in_browser(url: &str) -> Result<()> {
    if cfg!(target_os = "windows") || is_wsl() {
        // PowerShell single-quoted strings pass `&` in OAuth URLs literally without cmd.exe escaping issues.
        // Detaching all stdio prevents Windows ConPTY from corrupting the WSL terminal's ONLCR/TTY state.
        let escaped = url.replace('\'', "''");
        std::process::Command::new("powershell.exe")
            .current_dir(std::env::temp_dir())
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &format!("Start-Process '{escaped}'"),
            ])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .context("failed to launch powershell.exe")?;
    } else {
        std::process::Command::new("xdg-open")
            .arg(url)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .context("failed to launch xdg-open")?;
    }
    Ok(())
}

struct McpErrorDetail {
    code: Option<String>,
    retry_after_seconds: Option<u64>,
    reason: Option<String>,
    message: String,
}

fn inspect_mcp_error(result: &Value) -> McpErrorDetail {
    let text = extract_tool_text(result);
    let err_obj = result
        .get("structuredContent")
        .and_then(|sc| sc.get("error"))
        .cloned()
        .or_else(|| extract_embedded_error_json(&text));

    let code = err_obj
        .as_ref()
        .and_then(|e| e.get("code"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    let retry_after_seconds = err_obj
        .as_ref()
        .and_then(|e| e.get("retry_after_seconds"))
        .and_then(Value::as_u64);
    let reason = err_obj
        .as_ref()
        .and_then(|e| {
            e.get("rate_limit_reason")
                .or_else(|| e.get("classification"))
        })
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    let message = err_obj
        .as_ref()
        .and_then(|e| e.get("message"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .unwrap_or(text);

    McpErrorDetail {
        code,
        retry_after_seconds,
        reason,
        message,
    }
}

fn extract_embedded_error_json(text: &str) -> Option<Value> {
    if let Ok(val) = serde_json::from_str::<Value>(text) {
        return val.get("error").cloned().or(Some(val));
    }
    let idx = text.rfind("{\"error\"")?;
    let val = serde_json::from_str::<Value>(&text[idx..]).ok()?;
    val.get("error").cloned().or(Some(val))
}

fn tool_endpoint_kind(name: &str) -> EndpointKind {
    match name {
        "notion-query-data-sources" => EndpointKind::QueryDataSource,
        "notion-search" | "search" => EndpointKind::Search,
        _ => EndpointKind::General,
    }
}

impl McpClient {
    async fn connect(
        mcp_url: String,
        explicit_token: Option<String>,
        token_file: Option<PathBuf>,
        no_browser: bool,
        rate_limit_rpm: u32,
    ) -> Result<Self> {
        let http = build_http_client()?;
        let (access_token, oauth_store) = if let Some(tok) = explicit_token {
            (tok, None)
        } else {
            let path = match token_file {
                Some(p) => p,
                None => default_token_file()?,
            };
            let mut stored = match load_oauth_token(&path)? {
                Some(s) => s,
                None => interactive_oauth_login(&http, &mcp_url, &path, no_browser).await?,
            };
            if let Some(exp) = stored.expires_at_unix {
                if unix_now().saturating_add(60) >= exp {
                    let _ = refresh_oauth_token(&http, &path, &mut stored).await?;
                }
            }
            let tok = stored.access_token.clone();
            (tok, Some((path, Mutex::new(stored))))
        };

        Ok(Self {
            http,
            endpoint: mcp_url,
            token: RwLock::new(access_token),
            session_id: RwLock::new(None),
            next_id: AtomicU64::new(1),
            oauth_store,
            pacer: RatePacer::new(rate_limit_rpm),
            http_requests: AtomicUsize::new(0),
            rate_limit_hits: AtomicUsize::new(0),
            rows_mode_exhausted: AtomicBool::new(false),
        })
    }

    fn http_request_count(&self) -> usize {
        self.http_requests.load(Ordering::Relaxed)
    }

    fn rate_limit_hit_count(&self) -> usize {
        self.rate_limit_hits.load(Ordering::Relaxed)
    }

    fn rows_mode_exhausted(&self) -> bool {
        self.rows_mode_exhausted.load(Ordering::Relaxed)
    }

    async fn initialize(&self) -> Result<Vec<McpTool>> {
        let _init = self
            .rpc_request(
                "initialize",
                json!({
                    "protocolVersion": MCP_PROTOCOL_VERSION,
                    "capabilities": {},
                    "clientInfo": {
                        "name": "notionextract",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }),
                EndpointKind::General,
            )
            .await
            .context("MCP initialize handshake failed")?;

        self.rpc_notification("notifications/initialized", json!({}))
            .await?;

        let tools_val = self
            .rpc_request("tools/list", json!({}), EndpointKind::General)
            .await
            .context("MCP tools/list failed")?;
        let tools_arr = tools_val
            .get("tools")
            .cloned()
            .unwrap_or_else(|| Value::Array(Vec::new()));
        let tools: Vec<McpTool> =
            serde_json::from_value(tools_arr).context("failed to parse MCP tools/list response")?;
        Ok(tools)
    }

    async fn call_tool(&self, name: &str, arguments: Value) -> Result<Value> {
        let kind = tool_endpoint_kind(name);
        let mut rate_wait_secs = 15u64;
        for attempt in 0..=MAX_HTTP_RETRIES {
            let result = self
                .rpc_request(
                    "tools/call",
                    json!({
                        "name": name,
                        "arguments": arguments
                    }),
                    kind,
                )
                .await
                .with_context(|| format!("MCP tool call `{name}` failed"))?;

            if result
                .get("isError")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                let info = inspect_mcp_error(&result);
                if info.code.as_deref() == Some("usage_limit_reached")
                    || info.reason.as_deref() == Some("entitlement")
                {
                    if name == "notion-query-data-sources" {
                        self.rows_mode_exhausted.store(true, Ordering::Relaxed);
                    }
                    bail!("MCP tool `{name}` entitlement limit: {}", info.message);
                }

                let is_rl = info.code.as_deref() == Some("rate_limited")
                    || is_rate_limit_message(&info.message);
                if is_rl && attempt < MAX_HTTP_RETRIES {
                    self.rate_limit_hits.fetch_add(1, Ordering::Relaxed);
                    let wait_secs = info
                        .retry_after_seconds
                        .map(|s| s.saturating_add(2))
                        .unwrap_or(rate_wait_secs);
                    let wait = Duration::from_secs(wait_secs);
                    let (extended, new_rpm) = self.pacer.on_rate_limit(wait).await;
                    if extended {
                        let reason_str = info.reason.as_deref().unwrap_or("rate_limited");
                        eprint_notice(&format!(
                            "rate limited by Notion MCP (`{name}`, {reason_str}) — pausing all workers for {wait_secs}s (adjusted pace: {new_rpm} req/min)..."
                        ));
                    }
                    rate_wait_secs = (rate_wait_secs * 2).min(60);
                    continue;
                }
                bail!("MCP tool `{name}` returned error: {}", info.message);
            }
            self.pacer.on_success().await;
            return Ok(result);
        }
        bail!("MCP tool `{name}` exhausted {MAX_HTTP_RETRIES} rate-limit retries")
    }

    async fn rpc_notification(&self, method: &str, params: Value) -> Result<()> {
        self.pacer.acquire(EndpointKind::General).await;
        self.http_requests.fetch_add(1, Ordering::Relaxed);
        let payload = json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params
        });
        let tok = self.token.read().await.clone();
        let sid = self.session_id.read().await.clone();
        let mut req = self
            .http
            .post(&self.endpoint)
            .header(AUTHORIZATION, format!("Bearer {tok}"))
            .header(ACCEPT, "application/json, text/event-stream")
            .header(CONTENT_TYPE, "application/json")
            .header("MCP-Protocol-Version", MCP_PROTOCOL_VERSION);
        if let Some(s) = sid {
            req = req.header("Mcp-Session-Id", s);
        }
        let resp = req
            .json(&payload)
            .send()
            .await
            .with_context(|| format!("MCP notification `{method}` failed"))?;
        if !resp.status().is_success() && resp.status().as_u16() != 202 {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            bail!("MCP notification `{method}` rejected (HTTP {status}): {text}");
        }
        Ok(())
    }

    async fn rpc_request(&self, method: &str, params: Value, kind: EndpointKind) -> Result<Value> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let payload = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params
        });

        let mut refreshed_once = false;
        let mut backoff_ms = 1_000u64;
        let mut rate_wait_secs = 15u64;

        for attempt in 0..=MAX_HTTP_RETRIES {
            self.pacer.acquire(kind).await;
            self.http_requests.fetch_add(1, Ordering::Relaxed);
            let tok = self.token.read().await.clone();
            let sid = self.session_id.read().await.clone();
            let mut req = self
                .http
                .post(&self.endpoint)
                .header(AUTHORIZATION, format!("Bearer {tok}"))
                .header(ACCEPT, "application/json, text/event-stream")
                .header(CONTENT_TYPE, "application/json")
                .header("MCP-Protocol-Version", MCP_PROTOCOL_VERSION);
            if let Some(s) = sid {
                req = req.header("Mcp-Session-Id", s);
            }

            let resp = match req.json(&payload).send().await {
                Ok(r) => r,
                Err(_err) if attempt < MAX_HTTP_RETRIES => {
                    tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
                    backoff_ms = (backoff_ms * 2).min(15_000);
                    continue;
                }
                Err(err) => {
                    return Err(err).with_context(|| format!("HTTP error calling `{method}`"));
                }
            };

            if let Some(new_sid) = resp
                .headers()
                .get("mcp-session-id")
                .and_then(|v| v.to_str().ok())
            {
                let mut guard = self.session_id.write().await;
                if guard.is_none() {
                    *guard = Some(new_sid.to_owned());
                }
            }

            let status = resp.status();
            if status.as_u16() == 401 && !refreshed_once {
                if let Some((ref path, ref lock)) = self.oauth_store {
                    let mut stored = lock.lock().await;
                    let new_tok = refresh_oauth_token(&self.http, path, &mut stored).await?;
                    *self.token.write().await = new_tok;
                    refreshed_once = true;
                    continue;
                }
            }

            if status.as_u16() == 429 && attempt < MAX_HTTP_RETRIES {
                self.rate_limit_hits.fetch_add(1, Ordering::Relaxed);
                let wait_secs = resp
                    .headers()
                    .get(RETRY_AFTER)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.trim().parse::<u64>().ok())
                    .map(|secs| secs.saturating_add(2))
                    .unwrap_or(rate_wait_secs);
                let wait = Duration::from_secs(wait_secs);
                let (extended, new_rpm) = self.pacer.on_rate_limit(wait).await;
                if extended {
                    eprint_notice(&format!(
                        "rate limited (HTTP 429) — pausing all workers for {wait_secs}s (adjusted pace: {new_rpm} req/min)..."
                    ));
                }
                rate_wait_secs = (rate_wait_secs * 2).min(60);
                continue;
            }

            if matches!(status.as_u16(), 502..=504) && attempt < MAX_HTTP_RETRIES {
                tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
                backoff_ms = (backoff_ms * 2).min(15_000);
                continue;
            }

            let content_type = resp
                .headers()
                .get(CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_owned();
            let body = resp.text().await.unwrap_or_default();

            if !status.is_success() {
                bail!("MCP `{method}` failed with HTTP {status}: {body}");
            }

            match parse_mcp_response(&content_type, &body, id) {
                Ok(val) => return Ok(val),
                Err(err)
                    if is_rate_limit_message(&err.to_string()) && attempt < MAX_HTTP_RETRIES =>
                {
                    self.rate_limit_hits.fetch_add(1, Ordering::Relaxed);
                    let wait = Duration::from_secs(rate_wait_secs);
                    let (extended, new_rpm) = self.pacer.on_rate_limit(wait).await;
                    if extended {
                        eprint_notice(&format!(
                            "rate limited (JSON-RPC) — pausing all workers for {rate_wait_secs}s (adjusted pace: {new_rpm} req/min)..."
                        ));
                    }
                    rate_wait_secs = (rate_wait_secs * 2).min(60);
                    continue;
                }
                Err(err) => return Err(err),
            }
        }

        bail!("MCP `{method}` exhausted {MAX_HTTP_RETRIES} retries")
    }
}

fn is_rate_limit_message(msg: &str) -> bool {
    let low = msg.to_ascii_lowercase();
    low.contains("rate limit")
        || low.contains("rate_limit")
        || low.contains("too many requests")
        || low.contains("http 429")
        || low.contains("status 429")
        || low.contains("throttl")
}

fn parse_mcp_response(content_type: &str, body: &str, expected_id: u64) -> Result<Value> {
    let message = if content_type
        .to_ascii_lowercase()
        .contains("text/event-stream")
        || body.lstrip_sse_hint()
    {
        parse_sse_jsonrpc(body, expected_id)?
    } else {
        let parsed: Value = serde_json::from_str(body)
            .with_context(|| format!("invalid JSON-RPC response from MCP server: {body}"))?;
        if let Some(arr) = parsed.as_array() {
            arr.iter()
                .find(|item| item.get("id").and_then(Value::as_u64) == Some(expected_id))
                .cloned()
                .ok_or_else(|| anyhow!("JSON-RPC batch response missing id {expected_id}"))?
        } else {
            parsed
        }
    };

    if let Some(err) = message.get("error") {
        let code = err.get("code").and_then(Value::as_i64).unwrap_or(-1);
        let msg = err
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("unknown JSON-RPC error");
        bail!("MCP JSON-RPC error ({code}): {msg}");
    }

    message
        .get("result")
        .cloned()
        .ok_or_else(|| anyhow!("MCP JSON-RPC response missing `result` field"))
}

trait SseHint {
    fn lstrip_sse_hint(&self) -> bool;
}

impl SseHint for str {
    fn lstrip_sse_hint(&self) -> bool {
        let t = self.trim_start();
        t.starts_with("event:") || t.starts_with("data:")
    }
}

fn parse_sse_jsonrpc(body: &str, expected_id: u64) -> Result<Value> {
    let mut data_buf = String::new();
    let mut fallback: Option<Value> = None;

    for raw_line in body.lines().chain(std::iter::once("")) {
        let line = raw_line.trim_end_matches('\r');
        if line.is_empty() {
            if !data_buf.is_empty() {
                if let Ok(val) = serde_json::from_str::<Value>(&data_buf) {
                    if val.get("id").and_then(Value::as_u64) == Some(expected_id) {
                        return Ok(val);
                    }
                    if val.get("result").is_some() || val.get("error").is_some() {
                        fallback = Some(val);
                    }
                }
                data_buf.clear();
            }
            continue;
        }
        if let Some(payload) = line.strip_prefix("data:") {
            if !data_buf.is_empty() {
                data_buf.push('\n');
            }
            data_buf.push_str(payload.trim_start());
        }
    }

    fallback
        .ok_or_else(|| anyhow!("SSE stream contained no JSON-RPC response for id {expected_id}"))
}

fn extract_tool_text(result: &Value) -> String {
    if let Some(arr) = result.get("content").and_then(Value::as_array) {
        let parts: Vec<&str> = arr
            .iter()
            .filter_map(|item| item.get("text").and_then(Value::as_str))
            .collect();
        if !parts.is_empty() {
            return parts.join("\n");
        }
    }
    result.to_string()
}

async fn run_auth(args: AuthArgs) -> Result<()> {
    let token_path = match args.token_file {
        Some(p) => p,
        None => default_token_file()?,
    };
    if !args.force {
        if let Some(existing) = load_oauth_token(&token_path)? {
            let valid = existing
                .expires_at_unix
                .is_none_or(|exp| unix_now().saturating_add(60) < exp);
            if valid {
                println!(
                    "Already authenticated (token at {}). Use --force to re-authenticate.",
                    token_path.display()
                );
                return Ok(());
            }
        }
    }
    let http = build_http_client()?;
    let _ = interactive_oauth_login(&http, &args.mcp_url, &token_path, args.no_browser).await?;
    Ok(())
}

async fn run_tools(args: ToolsArgs) -> Result<()> {
    let client = McpClient::connect(args.mcp_url, args.token, args.token_file, false, 0).await?;
    let tools = client.initialize().await?;
    println!(
        "Connected to Notion MCP — {} tool(s) available:\n",
        tools.len()
    );
    for tool in tools {
        let desc = tool.description.as_deref().unwrap_or("");
        let first_line = desc.lines().next().unwrap_or("");
        println!("- {}: {}", tool.name, first_line);
        if args.schemas {
            println!("{}\n", serde_json::to_string_pretty(&tool.input_schema)?);
        }
    }
    Ok(())
}

async fn run_sync(args: SyncArgs) -> Result<()> {
    let start = Instant::now();
    if args.concurrency == 0 {
        bail!("--concurrency must be at least 1");
    }

    let sidebar = load_sidebar_map(args.sidebar_map.as_deref())?.ok_or_else(|| {
        anyhow!("sidebar_map.json not found; pass --sidebar-map <path> or run from the repo root")
    })?;

    let section_filter: Option<HashSet<String>> = args.sections.as_ref().map(|csv| {
        csv.split(',')
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect()
    });

    let client = Arc::new(
        McpClient::connect(
            args.mcp_url.clone(),
            args.token.clone(),
            args.token_file.clone(),
            args.no_browser,
            args.rate_limit,
        )
        .await?,
    );
    let tools = client.initialize().await?;

    let fetch_tool = pick_tool(&tools, &["notion-fetch", "fetch"])
        .ok_or_else(|| anyhow!("Notion MCP server does not expose `notion-fetch`"))?
        .name
        .clone();
    let query_ds_tool = pick_tool(&tools, &["notion-query-data-sources"]).cloned();
    let search_tool = pick_tool(&tools, &["notion-search", "search"]).cloned();

    let cache_path = match args.cache_file {
        Some(p) => p,
        None => default_cache_file()?,
    };
    let initial_cache = if args.fresh {
        McpCache::default()
    } else {
        load_mcp_cache(&cache_path)
    };
    let cache = Arc::new(Mutex::new(initial_cache));

    let mut initial_queue = VecDeque::new();
    let mut initial_visited = HashSet::new();
    for sec in &sidebar.sections {
        if let Some(ref allow) = section_filter {
            if !allow.contains(&sec.name.to_ascii_lowercase()) {
                continue;
            }
        }
        for root in &sec.roots {
            let norm_id = normalize_notion_id(&root.id).unwrap_or_else(|| root.id.clone());
            if initial_visited.insert(norm_id.clone()) {
                initial_queue.push_back(CrawlTask {
                    id: norm_id,
                    section: sec.name.clone(),
                    parent_rel_dir: Vec::new(),
                    expected_title: root.title.clone(),
                    depth: 0,
                    data_source_url: None,
                    expected_edited_at: None,
                });
            }
        }
    }

    if initial_queue.is_empty() {
        bail!("no sidebar roots matched (check sidebar_map.json and --sections)");
    }

    println!(
        "Starting Notion MCP sync with {} worker(s) (rate limit: {} req/min{}{}) from {} root(s)...",
        args.concurrency,
        if args.rate_limit == 0 {
            "unlimited".to_owned()
        } else {
            args.rate_limit.to_string()
        },
        if args.skip_db_rows {
            ", skipping DB row bodies"
        } else {
            ""
        },
        if args.refresh_dbs {
            ", refreshing DB views"
        } else {
            ""
        },
        initial_queue.len()
    );

    let initial_root_count = initial_queue.len();
    let queue = Arc::new(Mutex::new(initial_queue));
    let visited = Arc::new(Mutex::new(initial_visited));
    let queried_ds = Arc::new(Mutex::new(HashSet::<String>::new()));
    let docs = Arc::new(Mutex::new(Vec::<FetchedDoc>::new()));
    let errors = Arc::new(Mutex::new(Vec::<String>::new()));
    let in_flight = Arc::new(AtomicUsize::new(0));
    let fetched_count = Arc::new(AtomicUsize::new(0));
    let cache_writes = Arc::new(AtomicUsize::new(0));
    let notify = Arc::new(Notify::new());
    let cache_path_arc = Arc::new(cache_path.clone());
    let progress = Arc::new(SyncProgress::new(
        start,
        initial_root_count,
        args.max_pages,
        args.verbose,
    ));

    let ticker_stop = Arc::new(AtomicBool::new(false));
    let ticker_handle = if progress.tty_bar {
        let p = Arc::clone(&progress);
        let c = Arc::clone(&client);
        let stop = Arc::clone(&ticker_stop);
        Some(tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(250));
            while !stop.load(Ordering::Relaxed) {
                interval.tick().await;
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                p.render_tty(&c);
            }
        }))
    } else {
        None
    };

    let worker_count = args.concurrency;
    let mut handles = Vec::with_capacity(worker_count);

    for _ in 0..worker_count {
        let client = Arc::clone(&client);
        let queue = Arc::clone(&queue);
        let visited = Arc::clone(&visited);
        let queried_ds = Arc::clone(&queried_ds);
        let docs = Arc::clone(&docs);
        let errors = Arc::clone(&errors);
        let in_flight = Arc::clone(&in_flight);
        let fetched_count = Arc::clone(&fetched_count);
        let cache_writes = Arc::clone(&cache_writes);
        let notify = Arc::clone(&notify);
        let cache = Arc::clone(&cache);
        let cache_path_arc = Arc::clone(&cache_path_arc);
        let progress = Arc::clone(&progress);
        let fetch_tool = fetch_tool.clone();
        let query_ds_tool = query_ds_tool.clone();
        let search_tool = search_tool.clone();
        let base_url = sidebar.base_url.clone();
        let max_depth = args.max_depth;
        let max_pages = args.max_pages;
        let skip_db_rows = args.skip_db_rows;
        let refresh_dbs = args.refresh_dbs;

        handles.push(tokio::spawn(async move {
            loop {
                let maybe_task = {
                    let mut q = queue.lock().await;
                    if let Some(cap) = max_pages {
                        if fetched_count.load(Ordering::Relaxed) >= cap {
                            q.clear();
                            None
                        } else {
                            let t = q.pop_front();
                            if t.is_some() {
                                in_flight.fetch_add(1, Ordering::SeqCst);
                            }
                            t
                        }
                    } else {
                        let t = q.pop_front();
                        if t.is_some() {
                            in_flight.fetch_add(1, Ordering::SeqCst);
                        }
                        t
                    }
                };

                let Some(task) = maybe_task else {
                    if in_flight.load(Ordering::SeqCst) == 0 {
                        notify.notify_waiters();
                        break;
                    }
                    notify.notified().await;
                    continue;
                };

                let count_now = fetched_count.fetch_add(1, Ordering::SeqCst) + 1;
                if let Some(cap) = max_pages {
                    if count_now > cap {
                        in_flight.fetch_sub(1, Ordering::SeqCst);
                        notify.notify_waiters();
                        break;
                    }
                }

                let fetch_res = fetch_node_with_children(
                    &client,
                    &cache,
                    &visited,
                    &queried_ds,
                    &fetch_tool,
                    query_ds_tool.as_ref(),
                    search_tool.as_ref(),
                    &task,
                    &base_url,
                    skip_db_rows,
                    refresh_dbs,
                    &progress,
                )
                .await;

                match fetch_res {
                    Ok((doc, child_refs)) => {
                        let mut child_dir = task.parent_rel_dir.clone();
                        child_dir.push(sanitize_ntfs_segment(&doc.title));

                        let mut added = 0usize;
                        if task.depth < max_depth && !child_refs.is_empty() {
                            let mut vis = visited.lock().await;
                            let mut q = queue.lock().await;
                            for child in child_refs {
                                if vis.insert(child.id.clone()) {
                                    q.push_back(CrawlTask {
                                        id: child.id,
                                        section: task.section.clone(),
                                        parent_rel_dir: child_dir.clone(),
                                        expected_title: child.title,
                                        depth: task.depth + 1,
                                        data_source_url: child.data_source_url,
                                        expected_edited_at: child.last_edited_at,
                                    });
                                    added += 1;
                                }
                            }
                        }

                        progress.record_done(&doc.section, &doc.title, added, doc.csv.is_some());
                        progress.print_item_line(&client, &doc.section, &doc.title, added);
                        docs.lock().await.push(doc);

                        // Checkpoint cache every 15 pages so interrupted syncs resume without re-fetching.
                        if cache_writes.fetch_add(1, Ordering::Relaxed) % 15 == 14 {
                            let c = cache.lock().await;
                            let _ = save_mcp_cache(&cache_path_arc, &c);
                        }
                    }
                    Err(err) => {
                        progress.record_error(&task.expected_title);
                        progress.print_warning(&format!(
                            "warning: failed to fetch {} ({}): {err}",
                            task.expected_title, task.id
                        ));
                        errors
                            .lock()
                            .await
                            .push(format!("{} ({}): {err}", task.expected_title, task.id));
                    }
                }

                in_flight.fetch_sub(1, Ordering::SeqCst);
                notify.notify_waiters();
            }
        }));
    }

    for h in handles {
        let _ = h.await;
    }

    ticker_stop.store(true, Ordering::Relaxed);
    if let Some(th) = ticker_handle {
        let _ = th.await;
    }
    progress.finish(&client);

    {
        let c = cache.lock().await;
        if let Err(err) = save_mcp_cache(&cache_path, &c) {
            eprintln!("warning: could not save MCP cache: {err}");
        }
    }

    let fetched_docs = Arc::try_unwrap(docs)
        .map_err(|_| anyhow!("internal sync error: docs lock still held"))?
        .into_inner();
    let sync_errors = Arc::try_unwrap(errors)
        .map_err(|_| anyhow!("internal sync error: errors lock still held"))?
        .into_inner();

    write_synced_docs(
        fetched_docs,
        &sidebar,
        &args.out,
        !args.no_frontmatter,
        !args.no_clean,
        start,
        &sync_errors,
        client.http_request_count(),
        client.rate_limit_hit_count(),
    )
}

#[allow(clippy::too_many_arguments)]
async fn fetch_node_with_children(
    client: &McpClient,
    cache: &Mutex<McpCache>,
    visited: &Mutex<HashSet<String>>,
    queried_ds: &Mutex<HashSet<String>>,
    fetch_tool: &str,
    query_ds_tool: Option<&McpTool>,
    search_tool: Option<&McpTool>,
    task: &CrawlTask,
    base_url: &str,
    skip_db_rows: bool,
    refresh_dbs: bool,
    progress: &SyncProgress,
) -> Result<(FetchedDoc, Vec<ChildRef>)> {
    let force_refetch = if refresh_dbs {
        if let Some(ref edited) = task.expected_edited_at {
            cache.lock().await.row_edited_at.get(&task.id) != Some(edited)
        } else {
            false
        }
    } else {
        false
    };

    let (raw_text, was_cached) =
        fetch_cached_text(client, cache, fetch_tool, &task.id, force_refetch).await?;
    if was_cached {
        progress.record_cache_hit();
    }
    let mut parsed = parse_notion_fetch_output(&raw_text, &task.id);

    if let Some(edited) = task
        .expected_edited_at
        .as_ref()
        .or(parsed.last_edited_at.as_ref())
    {
        cache
            .lock()
            .await
            .row_edited_at
            .insert(task.id.clone(), edited.clone());
    }

    let mut all_ds = parsed.data_sources.clone();
    if let Some(ref ds) = task.data_source_url {
        if !all_ds.contains(ds) {
            all_ds.push(ds.clone());
        }
    }

    let mut csv_output: Option<String> = None;
    for ds_url in all_ds {
        // Skip linked views pointing to an owning database that is already queued or visited.
        if let Some(owner_id) = parsed.data_source_owners.get(&ds_url) {
            if owner_id != &task.id && visited.lock().await.contains(owner_id) {
                continue;
            }
        }

        let should_query = {
            let mut set = queried_ds.lock().await;
            set.insert(ds_url.clone())
        };
        if !should_query {
            continue;
        }

        let selected_views = select_views_for_data_source(&parsed.views, &ds_url);
        let mut got_rows = false;
        if let Ok((row_refs, maybe_csv)) = query_data_source_rows(
            client,
            cache,
            query_ds_tool,
            search_tool,
            &task.id,
            &ds_url,
            &selected_views,
            refresh_dbs,
        )
        .await
        {
            if !row_refs.is_empty() || maybe_csv.is_some() {
                got_rows = true;
            }
            if csv_output.is_none() {
                csv_output = maybe_csv;
            }
            if !skip_db_rows {
                for ch in row_refs {
                    if !parsed.children.iter().any(|existing| existing.id == ch.id) {
                        parsed.children.push(ch);
                    }
                }
            }
        }

        // Only fetch the `collection://` entity itself if the DB page had no `<view>` blocks and querying returned nothing.
        if !got_rows && selected_views.is_empty() {
            if let Ok((ds_text, _)) =
                fetch_cached_text(client, cache, fetch_tool, &ds_url, false).await
            {
                let ds_parsed = parse_notion_fetch_output(&ds_text, &task.id);
                if !skip_db_rows {
                    for ch in ds_parsed.children {
                        if !parsed.children.iter().any(|existing| existing.id == ch.id) {
                            parsed.children.push(ch);
                        }
                    }
                }
            }
        }
    }

    let title = parsed
        .title
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| task.expected_title.clone());
    let url = parsed
        .url
        .unwrap_or_else(|| format!("{}/{}", base_url.trim_end_matches('/'), task.id));

    let doc = FetchedDoc {
        id: task.id.clone(),
        section: task.section.clone(),
        parent_rel_dir: task.parent_rel_dir.clone(),
        title,
        url,
        markdown: parsed.markdown,
        csv: csv_output,
    };
    Ok((doc, parsed.children))
}

async fn fetch_cached_text(
    client: &McpClient,
    cache: &Mutex<McpCache>,
    fetch_tool: &str,
    target_id: &str,
    force_refresh: bool,
) -> Result<(String, bool)> {
    if !force_refresh {
        if let Some(hit) = cache.lock().await.fetches.get(target_id).cloned() {
            return Ok((hit, true));
        }
    }
    let fetch_arg = if target_id.contains("://") {
        target_id.to_owned()
    } else {
        format_hyphenated_uuid(target_id)
    };
    let result = match client
        .call_tool(fetch_tool, json!({ "id": fetch_arg }))
        .await
    {
        Ok(res) => res,
        Err(err) => {
            // Notion's live `notion-fetch` can return a validation error pointing to a `collection://` URL for database blocks.
            let msg = err.to_string();
            if let Some(coll_url) = extract_collection_urls(&msg).into_iter().next() {
                client
                    .call_tool(fetch_tool, json!({ "id": coll_url }))
                    .await?
            } else {
                return Err(err);
            }
        }
    };
    let text = extract_tool_text(&result);
    cache
        .lock()
        .await
        .fetches
        .insert(target_id.to_owned(), text.clone());
    Ok((text, false))
}

fn extract_tool_json(result: &Value) -> Option<Value> {
    if let Some(sc) = result.get("structuredContent").filter(|v| v.is_object()) {
        return Some(sc.clone());
    }
    serde_json::from_str::<Value>(&extract_tool_text(result)).ok()
}

fn view_type_rank(view_type: &str) -> u8 {
    match view_type {
        "table" => 0,
        "list" => 1,
        "board" => 2,
        "calendar" => 3,
        "gallery" => 4,
        "timeline" => 5,
        _ => 6,
    }
}

fn select_views_for_data_source(views: &[ParsedView], ds_url: &str) -> Vec<String> {
    let mut matching: Vec<&ParsedView> = views
        .iter()
        .filter(|v| v.data_source_url.as_deref() == Some(ds_url))
        .collect();
    if matching.is_empty() {
        matching = views.iter().collect();
    }
    if matching.is_empty() {
        return Vec::new();
    }

    let non_chart: Vec<&ParsedView> = matching
        .iter()
        .copied()
        .filter(|v| v.view_type != "chart")
        .collect();
    let pool = if non_chart.is_empty() {
        matching
    } else {
        non_chart
    };

    if let Some(best_unfiltered) = pool
        .iter()
        .copied()
        .filter(|v| !v.has_filter)
        .min_by_key(|v| view_type_rank(&v.view_type))
    {
        return vec![best_unfiltered.view_id.clone()];
    }

    // Every saved view is filtered (e.g., Progress + Completed); union distinct filter sets to avoid missing rows.
    let mut seen_sigs = HashSet::new();
    let mut picked = Vec::new();
    for v in pool {
        if seen_sigs.insert(v.filter_signature.clone()) {
            picked.push(v.view_id.clone());
        }
    }
    picked
}

#[allow(clippy::too_many_arguments)]
async fn query_data_source_rows(
    client: &McpClient,
    cache: &Mutex<McpCache>,
    query_ds_tool: Option<&McpTool>,
    search_tool: Option<&McpTool>,
    db_id: &str,
    ds_url: &str,
    selected_view_ids: &[String],
    refresh_dbs: bool,
) -> Result<(Vec<ChildRef>, Option<String>)> {
    if !refresh_dbs {
        if let Some(hit) = cache.lock().await.data_sources.get(ds_url).cloned() {
            return Ok(parse_data_source_query_output(&hit));
        }
    }

    if let Some(tool) = query_ds_tool {
        let props = tool
            .input_schema
            .get("properties")
            .and_then(Value::as_object);
        let uses_data_wrapper = props.is_some_and(|p| p.contains_key("data"));

        // Prefer `mode: "view"` using saved database views: Notion Free/Plus plans enforce an hourly
        // workspace entitlement cap (`usage_limit_reached`) on `rows`/SQL mode, whereas `view` mode
        // is unrestricted and returns `next_cursor` for complete pagination past 100 rows.
        if !selected_view_ids.is_empty() {
            if let Some(combined) = query_via_saved_views(
                client,
                &tool.name,
                uses_data_wrapper,
                db_id,
                selected_view_ids,
            )
            .await
            {
                cache
                    .lock()
                    .await
                    .data_sources
                    .insert(ds_url.to_owned(), combined.clone());
                return Ok(parse_data_source_query_output(&combined));
            }
        }

        // Fall back to `mode: "rows"` only when no saved view is available and the entitlement quota is open.
        if !client.rows_mode_exhausted() {
            let mut all_rows: Vec<Value> = Vec::new();
            let mut raw_chunks: Vec<String> = Vec::new();
            let mut cursor: Option<String> = None;
            let mut succeeded = false;
            let mut complete = true;

            for _ in 0..100 {
                let mut inner = serde_json::Map::new();
                inner.insert("mode".to_owned(), json!("rows"));
                inner.insert("data_source_url".to_owned(), json!(ds_url));
                inner.insert("limit".to_owned(), json!(100));
                if let Some(ref c) = cursor {
                    inner.insert("start_cursor".to_owned(), json!(c));
                }
                let args = if uses_data_wrapper {
                    json!({ "data": Value::Object(inner) })
                } else {
                    Value::Object(inner)
                };

                let res = match client.call_tool(&tool.name, args).await {
                    Ok(r) => r,
                    Err(_) => {
                        complete = false;
                        break;
                    }
                };
                succeeded = true;
                if let Some(val) = extract_tool_json(&res) {
                    if let Some(arr) = val
                        .get("results")
                        .or_else(|| val.get("rows"))
                        .and_then(Value::as_array)
                    {
                        all_rows.extend(arr.iter().cloned());
                    } else {
                        raw_chunks.push(extract_tool_text(&res));
                    }
                    let next = val
                        .get("next_cursor")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .map(ToOwned::to_owned);
                    let has_more = val
                        .get("has_more")
                        .and_then(Value::as_bool)
                        .unwrap_or(next.is_some());
                    if has_more && next.is_some() {
                        cursor = next;
                        continue;
                    }
                    if has_more && next.is_none() {
                        complete = false;
                    }
                } else {
                    raw_chunks.push(extract_tool_text(&res));
                }
                break;
            }

            if succeeded {
                let combined = if !all_rows.is_empty() {
                    json!({ "results": all_rows }).to_string()
                } else {
                    raw_chunks.join("\n")
                };
                // Only cache complete pagination results so truncated responses never stick in cache.
                if complete {
                    cache
                        .lock()
                        .await
                        .data_sources
                        .insert(ds_url.to_owned(), combined.clone());
                }
                return Ok(parse_data_source_query_output(&combined));
            }
        }
    }

    if let Some(search) = search_tool {
        let supports_ds = search
            .input_schema
            .get("properties")
            .and_then(Value::as_object)
            .is_some_and(|p| p.contains_key("data_source_url"));
        if supports_ds {
            let res = client
                .call_tool(
                    &search.name,
                    json!({
                        "query": "",
                        "query_type": "internal",
                        "data_source_url": ds_url,
                        "page_size": 50
                    }),
                )
                .await?;
            let text = extract_tool_text(&res);
            cache
                .lock()
                .await
                .data_sources
                .insert(ds_url.to_owned(), text.clone());
            return Ok(parse_data_source_query_output(&text));
        }
    }

    Ok((Vec::new(), None))
}

async fn query_via_saved_views(
    client: &McpClient,
    tool_name: &str,
    uses_data_wrapper: bool,
    db_id: &str,
    view_ids: &[String],
) -> Option<String> {
    let mut merged_rows: Vec<Value> = Vec::new();
    let mut seen_row_ids: HashSet<String> = HashSet::new();
    let mut any_succeeded = false;
    let mut all_complete = true;

    for view_id in view_ids {
        let view_url = format!("https://www.notion.so/{db_id}?v={view_id}");
        let mut cursor: Option<String> = None;

        for page_idx in 0..100 {
            let mut inner = serde_json::Map::new();
            inner.insert("mode".to_owned(), json!("view"));
            inner.insert("view_url".to_owned(), json!(view_url));
            inner.insert("page_size".to_owned(), json!(100));
            inner.insert("archive_status".to_owned(), json!("active"));
            inner.insert("filter_properties".to_owned(), json!("all"));
            if let Some(ref c) = cursor {
                inner.insert("start_cursor".to_owned(), json!(c));
            }
            let args = if uses_data_wrapper {
                json!({ "data": Value::Object(inner) })
            } else {
                Value::Object(inner)
            };

            let res = match client.call_tool(tool_name, args).await {
                Ok(r) => r,
                Err(_) => {
                    all_complete = false;
                    break;
                }
            };
            let Some(val) = extract_tool_json(&res) else {
                all_complete = false;
                break;
            };
            any_succeeded = true;

            if let Some(arr) = val
                .get("results")
                .or_else(|| val.get("rows"))
                .and_then(Value::as_array)
            {
                for row in arr {
                    let row_key = row
                        .get("url")
                        .or_else(|| row.get("id"))
                        .and_then(Value::as_str)
                        .and_then(extract_notion_id_from_url_or_str);
                    match row_key {
                        Some(id) => {
                            if seen_row_ids.insert(id) {
                                merged_rows.push(row.clone());
                            }
                        }
                        None => merged_rows.push(row.clone()),
                    }
                }
            }

            let next = val
                .get("next_cursor")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned);
            let has_more = val
                .get("has_more")
                .and_then(Value::as_bool)
                .unwrap_or(next.is_some());
            if has_more && next.is_some() {
                if page_idx == 99 {
                    all_complete = false;
                    break;
                }
                cursor = next;
                continue;
            }
            if has_more && next.is_none() {
                all_complete = false;
            }
            break;
        }
    }

    if any_succeeded && all_complete {
        Some(json!({ "results": merged_rows }).to_string())
    } else {
        None
    }
}

fn pick_tool<'a>(tools: &'a [McpTool], preferred: &[&str]) -> Option<&'a McpTool> {
    for name in preferred {
        if let Some(t) = tools.iter().find(|t| t.name == *name) {
            return Some(t);
        }
    }
    None
}

fn parse_notion_fetch_output(raw_text: &str, self_id: &str) -> ParsedFetch {
    let mut title: Option<String> = None;
    let mut url: Option<String> = None;
    let mut last_edited_at: Option<String> = None;
    let body_text: String;

    if let Ok(val) = serde_json::from_str::<Value>(raw_text) {
        title = val
            .get("title")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);
        url = val
            .get("url")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
        last_edited_at = val
            .get("page_last_edited_at")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);
        body_text = val
            .get("text")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| raw_text.to_owned());
    } else {
        body_text = raw_text.to_owned();
    }

    let self_norm = normalize_notion_id(self_id).unwrap_or_else(|| self_id.to_owned());
    let children = extract_notion_child_tags(&body_text, &self_norm);
    // Data sources attached to child `<database>` nodes are queried when that child task runs
    // so rows and CSVs nest under the child database rather than the parent page.
    let child_ds_urls: HashSet<&str> = children
        .iter()
        .filter_map(|ch| ch.data_source_url.as_deref())
        .collect();
    let data_sources: Vec<String> = extract_collection_urls(&body_text)
        .into_iter()
        .filter(|ds| !child_ds_urls.contains(ds.as_str()))
        .collect();
    let data_source_owners = extract_data_source_owners(&body_text);
    let views = extract_notion_views(&body_text);

    let cleaned_md = extract_clean_markdown(&body_text);
    if title.is_none() {
        title = extract_markdown_heading(&cleaned_md);
    }

    ParsedFetch {
        title,
        url,
        markdown: cleaned_md,
        children,
        data_sources,
        data_source_owners,
        views,
        last_edited_at,
    }
}

fn extract_data_source_owners(text: &str) -> HashMap<String, String> {
    let mut owners = HashMap::new();
    let mut rest = text;
    while let Some(idx) = rest.find("<data-source ") {
        let after = &rest[idx..];
        let Some(end) = after.find('>') else {
            break;
        };
        let tag = &after[..end + 1];
        if let (Some(ds_url), Some(db_url)) = (
            extract_xml_attr(tag, "url"),
            extract_xml_attr(tag, "database-url"),
        ) {
            if let Some(owner_id) = extract_notion_id_from_url_or_str(&db_url) {
                owners.insert(ds_url, owner_id);
            }
        }
        rest = &after[end + 1..];
    }
    owners
}

fn extract_notion_views(text: &str) -> Vec<ParsedView> {
    let mut views = Vec::new();
    let mut seen = HashSet::new();
    let mut rest = text;

    while let Some(idx) = rest.find("<view ") {
        let after = &rest[idx..];
        let Some(open_end) = after.find('>') else {
            break;
        };
        let open_tag = &after[..open_end + 1];
        let after_open = &after[open_end + 1..];
        let (body, advance) = if open_tag.ends_with("/>") {
            ("", open_end + 1)
        } else if let Some(close_rel) = after_open.find("</view>") {
            (
                after_open[..close_rel].trim(),
                open_end + 1 + close_rel + "</view>".len(),
            )
        } else {
            ("", open_end + 1)
        };

        if let Some(raw_url) = extract_xml_attr(open_tag, "url") {
            let id_source = raw_url.strip_prefix("view://").unwrap_or(&raw_url);
            if let Some(view_id) = normalize_notion_id(id_source) {
                if seen.insert(view_id.clone()) {
                    let parsed_body = serde_json::from_str::<Value>(body).ok();
                    let data_source_url = parsed_body
                        .as_ref()
                        .and_then(|v| v.get("dataSourceUrl"))
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned);
                    let view_type = parsed_body
                        .as_ref()
                        .and_then(|v| v.get("type"))
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    let filter_parts = parsed_body.as_ref().map(|v| {
                        let f = v.get("filter").filter(|x| !x.is_null());
                        let af = v.get("advancedFilter").filter(|x| !x.is_null());
                        let sf = v
                            .get("simpleFilters")
                            .filter(|x| x.as_array().is_some_and(|a| !a.is_empty()));
                        let has_f = f.is_some() || af.is_some() || sf.is_some();
                        let sig = json!({ "f": f, "af": af, "sf": sf }).to_string();
                        (has_f, sig)
                    });
                    let (has_filter, filter_signature) =
                        filter_parts.unwrap_or((false, String::new()));

                    views.push(ParsedView {
                        view_id,
                        data_source_url,
                        view_type,
                        has_filter,
                        filter_signature,
                    });
                }
            }
        }

        rest = &after[advance..];
    }

    views
}

fn extract_row_title(obj: &serde_json::Map<String, Value>) -> String {
    for key in [
        "title",
        "Name",
        "name",
        "Doc name",
        "Task",
        "Part Name",
        "Project name",
        "Item",
        "Title",
        "Meeting",
    ] {
        if let Some(s) = obj
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return s.to_owned();
        }
    }
    "Untitled".to_owned()
}

fn extract_row_edited_at(obj: &serde_json::Map<String, Value>) -> Option<String> {
    for key in [
        "Last edited time",
        "Last Edited Time",
        "Last updated time",
        "Last Edited",
        "last_edited_time",
        "Updated",
    ] {
        if let Some(s) = obj
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return Some(s.to_owned());
        }
    }
    None
}

fn parse_data_source_query_output(raw_text: &str) -> (Vec<ChildRef>, Option<String>) {
    let mut refs: Vec<ChildRef> = Vec::new();
    let mut seen = HashSet::new();
    let mut csv_rows: Vec<BTreeMap<String, String>> = Vec::new();

    if let Ok(val) = serde_json::from_str::<Value>(raw_text) {
        let rows_arr = val
            .get("results")
            .or_else(|| val.get("rows"))
            .and_then(Value::as_array)
            .or_else(|| val.as_array());
        if let Some(rows) = rows_arr {
            for row in rows {
                if let Some(obj) = row.as_object() {
                    let mut flat = BTreeMap::new();
                    for (k, v) in obj {
                        let s = match v {
                            Value::String(s) => s.clone(),
                            Value::Null => String::new(),
                            other => other.to_string(),
                        };
                        flat.insert(k.clone(), s);
                    }
                    if !flat.is_empty() {
                        csv_rows.push(flat);
                    }

                    let candidate_url = obj
                        .get("url")
                        .and_then(Value::as_str)
                        .or_else(|| obj.get("id").and_then(Value::as_str));
                    if let Some(u) = candidate_url {
                        if let Some(id) = extract_notion_id_from_url_or_str(u) {
                            if seen.insert(id.clone()) {
                                refs.push(ChildRef {
                                    id,
                                    title: extract_row_title(obj),
                                    data_source_url: None,
                                    last_edited_at: extract_row_edited_at(obj),
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    for tag_ref in extract_notion_child_tags(raw_text, "") {
        if seen.insert(tag_ref.id.clone()) {
            refs.push(tag_ref);
        }
    }

    let csv = if csv_rows.is_empty() {
        None
    } else {
        Some(render_csv(&csv_rows))
    };
    (refs, csv)
}

fn render_csv(rows: &[BTreeMap<String, String>]) -> String {
    let mut headers: Vec<String> = Vec::new();
    let mut header_set = HashSet::new();
    for row in rows {
        for key in row.keys() {
            if header_set.insert(key.clone()) {
                headers.push(key.clone());
            }
        }
    }
    headers.sort();

    let mut out = String::new();
    out.push_str(
        &headers
            .iter()
            .map(|h| csv_escape(h))
            .collect::<Vec<_>>()
            .join(","),
    );
    out.push('\n');
    for row in rows {
        let line = headers
            .iter()
            .map(|h| csv_escape(row.get(h).map(String::as_str).unwrap_or("")))
            .collect::<Vec<_>>()
            .join(",");
        out.push_str(&line);
        out.push('\n');
    }
    out
}

fn csv_escape(val: &str) -> String {
    if val.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", val.replace('"', "\"\""))
    } else {
        val.to_owned()
    }
}

fn extract_notion_child_tags(text: &str, self_id: &str) -> Vec<ChildRef> {
    let mut children = Vec::new();
    let mut seen = HashSet::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        let rest = &text[i..];
        let tag_name = if rest.starts_with("<page ") || rest.starts_with("<page>") {
            "page"
        } else if rest.starts_with("<database ") || rest.starts_with("<database>") {
            "database"
        } else {
            i += 1;
            continue;
        };

        let Some(open_end_rel) = rest.find('>') else {
            break;
        };
        let open_tag = &rest[..open_end_rel + 1];
        let self_closing = open_tag.ends_with("/>");

        let url_attr = extract_xml_attr(open_tag, "url");
        let ds_attr = extract_xml_attr(open_tag, "data-source-url");

        let mut inner_text = String::new();
        let next_pos = if self_closing {
            i + open_end_rel + 1
        } else {
            let close_tag = format!("</{tag_name}>");
            let after_open = &rest[open_end_rel + 1..];
            // Only extract short direct child tags (`<page url="...">Title</page>`);
            // skip huge outer document `<page url="...">...<content>...</content></page>` wrappers.
            if let Some(close_rel) = after_open.find(&close_tag) {
                let inner = &after_open[..close_rel];
                if !inner.contains("<content>") && !inner.contains("<properties>") {
                    inner_text = inner.trim().to_owned();
                    i + open_end_rel + 1 + close_rel + close_tag.len()
                } else {
                    i + open_end_rel + 1
                }
            } else {
                i + open_end_rel + 1
            }
        };

        if let Some(ref u) = url_attr {
            if let Some(id) = extract_notion_id_from_url_or_str(u) {
                if id != self_id && seen.insert(id.clone()) {
                    let cleaned_inner = strip_inline_html_tags(&inner_text);
                    let title = if cleaned_inner.is_empty() {
                        extract_xml_attr(open_tag, "title").unwrap_or_else(|| "Untitled".to_owned())
                    } else {
                        cleaned_inner
                    };
                    children.push(ChildRef {
                        id,
                        title,
                        data_source_url: ds_attr,
                        last_edited_at: None,
                    });
                }
            }
        }

        i = next_pos;
    }

    children
}

fn strip_inline_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            if let Some(close_rel) = input[i..].find('>') {
                let inner = input[i + 1..i + close_rel].trim();
                let name = inner
                    .trim_start_matches('/')
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .trim_end_matches('/');
                if matches!(
                    name.to_ascii_lowercase().as_str(),
                    "b" | "i" | "u" | "s" | "em" | "strong" | "code" | "span" | "a" | "mark"
                ) {
                    i += close_rel + 1;
                    continue;
                }
            }
        }
        let ch_len = input[i..].chars().next().map_or(1, char::len_utf8);
        out.push_str(&input[i..i + ch_len]);
        i += ch_len;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn extract_collection_urls(text: &str) -> Vec<String> {
    let mut urls = Vec::new();
    let mut rest = text;
    while let Some(idx) = rest.find("collection://") {
        let after = &rest[idx..];
        let end = after
            .find(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, ':' | '/' | '-'))
            .unwrap_or(after.len());
        let candidate = &after[..end];
        if candidate.len() > "collection://".len() && !urls.iter().any(|u| u == candidate) {
            urls.push(candidate.to_owned());
        }
        rest = &after[end..];
    }
    urls
}

fn extract_xml_attr(tag: &str, attr_name: &str) -> Option<String> {
    let needle = format!("{attr_name}=\"");
    let start = tag.find(&needle)? + needle.len();
    let end = tag[start..].find('"')?;
    Some(tag[start..start + end].to_owned())
}

fn extract_clean_markdown(body: &str) -> String {
    if let Some(start) = body.find("<content>") {
        let after = &body[start + "<content>".len()..];
        if let Some(end) = after.rfind("</content>") {
            return after[..end].trim().to_owned();
        }
    }
    body.trim().to_owned()
}

fn extract_markdown_heading(md: &str) -> Option<String> {
    for line in md.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("# ") {
            let clean = rest.trim();
            if !clean.is_empty() {
                return Some(clean.to_owned());
            }
        }
    }
    None
}

fn normalize_notion_id(raw: &str) -> Option<String> {
    let compact: String = raw
        .trim()
        .chars()
        .filter(|c| *c != '-')
        .map(|c| c.to_ascii_lowercase())
        .collect();
    if is_hex32(&compact) {
        Some(compact)
    } else {
        None
    }
}

fn format_hyphenated_uuid(id: &str) -> String {
    let Some(hex) = normalize_notion_id(id) else {
        return id.to_owned();
    };
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

fn extract_notion_id_from_url_or_str(input: &str) -> Option<String> {
    if let Some(id) = normalize_notion_id(input) {
        return Some(id);
    }
    let without_query = input
        .split(['?', '#'])
        .next()
        .unwrap_or(input)
        .trim_end_matches('/');
    let last_seg = without_query.rsplit('/').next().unwrap_or(without_query);
    if let Some(id) = normalize_notion_id(last_seg) {
        return Some(id);
    }
    if last_seg.len() >= 32 {
        let tail32 = &last_seg[last_seg.len() - 32..];
        if is_hex32(tail32) {
            return Some(tail32.to_ascii_lowercase());
        }
    }
    if last_seg.len() >= 36 {
        let tail36 = &last_seg[last_seg.len() - 36..];
        if let Some(id) = normalize_notion_id(tail36) {
            return Some(id);
        }
    }
    None
}

fn load_mcp_cache(path: &Path) -> McpCache {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<McpCache>(&s).ok())
        .unwrap_or_default()
}

fn save_mcp_cache(path: &Path, cache: &McpCache) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, serde_json::to_string(cache)?)?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn write_synced_docs(
    mut docs: Vec<FetchedDoc>,
    sidebar: &SidebarMap,
    out_dir: &Path,
    add_frontmatter: bool,
    clean: bool,
    start: Instant,
    errors: &[String],
    http_requests: usize,
    rate_limit_hits: usize,
) -> Result<()> {
    docs.sort_by(|a, b| {
        (&a.section, &a.parent_rel_dir, &a.title, &a.id).cmp(&(
            &b.section,
            &b.parent_rel_dir,
            &b.title,
            &b.id,
        ))
    });

    let mut stem_cache: HashMap<(String, EntityKey), String> = HashMap::new();
    let mut used_ci: HashMap<String, HashMap<String, EntityKey>> = HashMap::new();
    let mut id_to_path: HashMap<String, String> = HashMap::new();

    struct ResolvedDoc {
        doc: FetchedDoc,
        md_path: String,
        csv_path: Option<String>,
    }

    let mut resolved = Vec::with_capacity(docs.len());
    for doc in docs {
        let mut parent = sanitize_ntfs_segment(&doc.section);
        for seg in &doc.parent_rel_dir {
            parent = join_rel(&parent, &sanitize_ntfs_segment(seg));
        }
        let clean_title = sanitize_ntfs_segment(&doc.title);
        let entity = EntityKey::NotionId(doc.id.clone());
        let stem = resolve_unique_stem(
            &parent,
            &clean_title,
            &entity,
            &[".md", ".csv", ""],
            &mut stem_cache,
            &mut used_ci,
        );
        let md_path = join_rel(&parent, &format!("{stem}.md"));
        let csv_path = doc
            .csv
            .as_ref()
            .map(|_| join_rel(&parent, &format!("{stem}.csv")));
        id_to_path.insert(doc.id.clone(), md_path.clone());
        resolved.push(ResolvedDoc {
            doc,
            md_path,
            csv_path,
        });
    }

    if clean {
        clean_output_dir(out_dir)?;
    }
    fs::create_dir_all(out_dir)
        .with_context(|| format!("failed to create output directory {}", out_dir.display()))?;

    let mut created_dirs: HashSet<PathBuf> = HashSet::new();
    let mut records: Vec<ManifestRecord> = Vec::with_capacity(resolved.len());
    let mut pages = 0usize;
    let mut csvs = 0usize;
    let mut total_links_rewritten = 0usize;

    let rendered: Vec<(ResolvedDoc, String, usize)> = resolved
        .into_par_iter()
        .map(|item| {
            let (rewritten, count) =
                rewrite_mcp_markdown(&item.doc.markdown, &item.md_path, &id_to_path);
            let final_md = if add_frontmatter {
                prepend_frontmatter(
                    &rewritten,
                    &item.doc.title,
                    Some(&item.doc.id),
                    &sidebar.base_url,
                    &item.doc.section,
                    &item.md_path,
                )
            } else {
                rewritten
            };
            (item, final_md, count)
        })
        .collect();

    let total_docs = rendered.len();
    for (idx, (item, final_md, link_count)) in rendered.into_iter().enumerate() {
        let md_dest = out_dir.join(&item.md_path);
        if let Some(parent) = md_dest.parent() {
            if created_dirs.insert(parent.to_path_buf()) {
                fs::create_dir_all(parent)?;
            }
        }
        fs::write(&md_dest, final_md.as_bytes())
            .with_context(|| format!("failed to write {}", md_dest.display()))?;
        pages += 1;
        total_links_rewritten += link_count;

        records.push(ManifestRecord {
            notion_id: Some(item.doc.id.clone()),
            title: item.doc.title.clone(),
            section: item.doc.section.clone(),
            path: item.md_path,
            notion_url: Some(item.doc.url.clone()),
            kind: "page",
        });

        if let (Some(csv_rel), Some(csv_body)) = (item.csv_path, item.doc.csv) {
            let csv_dest = out_dir.join(&csv_rel);
            fs::write(&csv_dest, csv_body.as_bytes())
                .with_context(|| format!("failed to write {}", csv_dest.display()))?;
            csvs += 1;
            records.push(ManifestRecord {
                notion_id: Some(item.doc.id),
                title: item.doc.title,
                section: item.doc.section,
                path: csv_rel,
                notion_url: Some(item.doc.url),
                kind: "database",
            });
        }

        if total_docs >= 20 && ((idx + 1) % 10 == 0 || idx + 1 == total_docs) {
            render_write_progress("Writing synced files", idx + 1, total_docs);
        }
    }

    let section_order: Vec<String> = sidebar.sections.iter().map(|s| s.name.clone()).collect();
    let index_md = build_index_md(&records, &section_order, &sidebar.workspace);
    fs::write(out_dir.join("INDEX.md"), index_md).context("failed to write INDEX.md")?;

    let manifest_json = build_manifest_json(&records)?;
    fs::write(out_dir.join("manifest.json"), manifest_json)
        .context("failed to write manifest.json")?;

    let elapsed_ms = start.elapsed().as_millis();
    println!(
        "Synced into {} via Notion MCP in {elapsed_ms} ms: {pages} pages, {csvs} CSVs, {total_links_rewritten} links rewritten ({http_requests} HTTP calls, {rate_limit_hits} rate-limit events)",
        out_dir.display()
    );
    if !errors.is_empty() {
        eprintln!("warning: {} page(s) failed to fetch", errors.len());
    }
    Ok(())
}

/// Converts Notion MCP XML tags (`<page url="...">Title</page>`, `<database ...>`, `<mention-page ...>`)
/// and Notion HTTPS URLs targeting locally synced pages into relative Markdown links.
fn rewrite_mcp_markdown(
    content: &str,
    current_out_path: &str,
    id_to_path: &HashMap<String, String>,
) -> (String, usize) {
    let out_dir = parent_dir(current_out_path);
    let mut out = String::with_capacity(content.len());
    let mut rewrites = 0usize;

    let mut pos = 0usize;
    let mut in_fence: Option<(u8, usize)> = None;
    let mut prose_start = 0usize;

    while pos < content.len() {
        let line_end = match content[pos..].find('\n') {
            Some(rel) => pos + rel + 1,
            None => content.len(),
        };
        let line = &content[pos..line_end];

        if let Some((fence_ch, fence_len)) = in_fence {
            out.push_str(line);
            if is_closing_fence(line, fence_ch, fence_len) {
                in_fence = None;
                prose_start = line_end;
            }
        } else if let Some((fence_ch, fence_len)) = parse_opening_fence(line) {
            if prose_start < pos {
                rewrites +=
                    rewrite_mcp_prose(&content[prose_start..pos], out_dir, id_to_path, &mut out);
            }
            out.push_str(line);
            in_fence = Some((fence_ch, fence_len));
            prose_start = line_end;
        }
        pos = line_end;
    }

    if in_fence.is_none() && prose_start < content.len() {
        rewrites += rewrite_mcp_prose(&content[prose_start..], out_dir, id_to_path, &mut out);
    }

    (out, rewrites)
}

fn rewrite_mcp_prose(
    prose: &str,
    out_dir: &str,
    id_to_path: &HashMap<String, String>,
    out: &mut String,
) -> usize {
    let bytes = prose.as_bytes();
    let mut i = 0usize;
    let mut rewrites = 0usize;

    'outer: while i < bytes.len() {
        if bytes[i] == b'`' {
            let end = find_inline_code_end(prose, i);
            out.push_str(&prose[i..end]);
            i = end;
            continue;
        }

        if bytes[i] == b'<' {
            let rest = &prose[i..];
            for tag in ["page", "database", "mention-page", "mention"] {
                let prefix = format!("<{tag} ");
                if rest.starts_with(&prefix) {
                    if let Some(open_end) = rest.find('>') {
                        let open_tag = &rest[..open_end + 1];
                        let self_closing = open_tag.ends_with("/>");
                        let close_tag = format!("</{tag}>");
                        let span_and_label = if self_closing {
                            let lbl = extract_xml_attr(open_tag, "title")
                                .unwrap_or_else(|| "Notion page".to_owned());
                            Some((open_end + 1, lbl))
                        } else {
                            let after = &rest[open_end + 1..];
                            after.find(&close_tag).map(|c_rel| {
                                let lbl = strip_inline_html_tags(after[..c_rel].trim());
                                (open_end + 1 + c_rel + close_tag.len(), lbl)
                            })
                        };

                        if let Some((consumed, label)) = span_and_label {
                            if let Some(u) = extract_xml_attr(open_tag, "url") {
                                if let Some(id) = extract_notion_id_from_url_or_str(&u) {
                                    if let Some(target_out) = id_to_path.get(&id) {
                                        let rel = compute_relative_path(out_dir, target_out);
                                        let enc = encode_rel_path(&rel);
                                        let link_label = if label.is_empty() {
                                            "Untitled".to_owned()
                                        } else {
                                            label
                                        };
                                        out.push_str(&format!("[{link_label}]({enc})"));
                                        rewrites += 1;
                                        i += consumed;
                                        continue 'outer;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        if bytes[i] == b'[' {
            if let Some(close_bracket) = find_matching_bracket(prose, i) {
                let after_bracket = close_bracket + 1;
                if after_bracket < bytes.len() && bytes[after_bracket] == b'(' {
                    if let Some(close_paren) = find_matching_paren(prose, after_bracket) {
                        let inner_dest = &prose[after_bracket + 1..close_paren];
                        let (dest_part, title_suffix, wrapped) =
                            split_dest_and_title(inner_dest.trim());
                        if is_notion_http_url(dest_part) {
                            let (path_part, fragment) = match dest_part.find('#') {
                                Some(idx) => (&dest_part[..idx], &dest_part[idx..]),
                                None => (dest_part, ""),
                            };
                            if let Some(id) = extract_notion_id_from_url_or_str(path_part) {
                                if let Some(target_out) = id_to_path.get(&id) {
                                    let rel = compute_relative_path(out_dir, target_out);
                                    let enc = encode_rel_path(&rel);
                                    out.push('[');
                                    out.push_str(&prose[i + 1..close_bracket]);
                                    out.push_str("](");
                                    if wrapped {
                                        out.push_str(&format!("<{enc}{fragment}>{title_suffix}"));
                                    } else {
                                        out.push_str(&format!("{enc}{fragment}{title_suffix}"));
                                    }
                                    out.push(')');
                                    rewrites += 1;
                                    i = close_paren + 1;
                                    continue;
                                }
                            }
                        }
                    }
                }
            }
        }

        let ch_len = prose[i..].chars().next().map_or(1, char::len_utf8);
        out.push_str(&prose[i..i + ch_len]);
        i += ch_len;
    }

    rewrites
}

fn is_notion_http_url(dest: &str) -> bool {
    dest.starts_with("https://www.notion.so/")
        || dest.starts_with("https://notion.so/")
        || dest.starts_with("https://app.notion.com/")
}

fn run_ingest(cli: IngestArgs) -> Result<()> {
    let start = Instant::now();

    if cli.max_asset_mb <= 0.0 || !cli.max_asset_mb.is_finite() {
        bail!("--max-asset-mb must be a positive finite number");
    }

    let sidebar = load_sidebar_map(cli.sidebar_map.as_deref())?;
    let raw_entries = load_inputs(&cli.inputs)?;
    let plan = plan_layout(raw_entries, sidebar.as_ref());

    let max_asset_bytes = (cli.max_asset_mb * 1024.0 * 1024.0) as usize;
    let base_url = sidebar.as_ref().map_or("", |s| s.base_url.as_str());
    let workspace = sidebar.as_ref().map_or("Notion", |s| s.workspace.as_str());
    let section_order: Vec<String> = sidebar
        .as_ref()
        .map(|s| s.sections.iter().map(|sec| sec.name.clone()).collect())
        .unwrap_or_default();

    let mut oversized_warnings: Vec<(String, usize)> = Vec::new();
    let mut skipped_oversized = 0usize;
    let mut skipped_media = 0usize;

    let mut active_entries: Vec<PlannedEntry> = Vec::with_capacity(plan.entries.len());
    for entry in plan.entries {
        if entry.kind == EntryKind::Asset {
            if cli.skip_media {
                skipped_media += 1;
                continue;
            }
            if entry.bytes.len() > max_asset_bytes {
                oversized_warnings.push((entry.out_path.clone(), entry.bytes.len()));
                if cli.skip_oversized {
                    skipped_oversized += 1;
                    continue;
                }
            }
        }
        active_entries.push(entry);
    }

    let prepared: Vec<PreparedWrite> = active_entries
        .into_par_iter()
        .map(|entry| {
            prepare_entry(
                entry,
                !cli.no_frontmatter,
                base_url,
                &plan.raw_path_map,
                &plan.id_to_path,
            )
        })
        .collect();

    if !cli.no_clean {
        clean_output_dir(&cli.out)?;
    }
    fs::create_dir_all(&cli.out)
        .with_context(|| format!("failed to create output directory {}", cli.out.display()))?;

    let mut created_dirs: HashSet<PathBuf> = HashSet::new();
    let mut pages = 0usize;
    let mut csvs = 0usize;
    let mut assets = 0usize;
    let mut total_links_rewritten = 0usize;
    let mut records = Vec::with_capacity(prepared.len());

    let total_prepared = prepared.len();
    for (idx, item) in prepared.into_iter().enumerate() {
        let dest = cli.out.join(&item.rel_path);
        if let Some(parent) = dest.parent() {
            if created_dirs.insert(parent.to_path_buf()) {
                fs::create_dir_all(parent)
                    .with_context(|| format!("failed to create directory {}", parent.display()))?;
            }
        }
        fs::write(&dest, &item.bytes)
            .with_context(|| format!("failed to write {}", dest.display()))?;

        total_links_rewritten += item.rewritten_links;
        match item.record.kind {
            "page" => pages += 1,
            "database" => csvs += 1,
            _ => assets += 1,
        }
        records.push(item.record);

        if total_prepared >= 20 && ((idx + 1) % 10 == 0 || idx + 1 == total_prepared) {
            render_write_progress("Writing ingested files", idx + 1, total_prepared);
        }
    }

    let index_md = build_index_md(&records, &section_order, workspace);
    fs::write(cli.out.join("INDEX.md"), index_md).context("failed to write INDEX.md")?;

    let manifest_json = build_manifest_json(&records)?;
    fs::write(cli.out.join("manifest.json"), manifest_json)
        .context("failed to write manifest.json")?;

    let elapsed_ms = start.elapsed().as_millis();
    println!(
        "Ingested into {} in {elapsed_ms} ms: {pages} pages, {csvs} CSVs, {assets} assets, {total_links_rewritten} links rewritten",
        cli.out.display()
    );
    if skipped_media > 0 {
        println!("Skipped media assets (--skip-media): {skipped_media}");
    }
    if skipped_oversized > 0 {
        println!("Skipped oversized assets (--skip-oversized): {skipped_oversized}");
    }
    for (path, size) in oversized_warnings {
        let mb = size as f64 / (1024.0 * 1024.0);
        eprintln!(
            "warning: asset exceeds {:.1} MB ({mb:.1} MB): {path}",
            cli.max_asset_mb
        );
    }
    if !plan.unmapped_roots.is_empty() {
        eprintln!(
            "note: {} unmapped root item(s) placed under Other/: {}",
            plan.unmapped_roots.len(),
            plan.unmapped_roots.join(", ")
        );
    }

    Ok(())
}

fn prepare_entry(
    entry: PlannedEntry,
    add_frontmatter: bool,
    base_url: &str,
    raw_path_map: &HashMap<String, String>,
    id_to_path: &HashMap<String, String>,
) -> PreparedWrite {
    let notion_url = entry.notion_id.as_ref().and_then(|id| {
        if base_url.is_empty() {
            None
        } else {
            Some(format!("{}/{id}", base_url.trim_end_matches('/')))
        }
    });

    let record = ManifestRecord {
        notion_id: entry.notion_id.clone(),
        title: entry.title.clone(),
        section: entry.section.clone(),
        path: entry.out_path.clone(),
        notion_url,
        kind: ManifestRecord::kind_str(entry.kind),
    };

    if entry.kind == EntryKind::Markdown {
        let text = String::from_utf8_lossy(&entry.bytes);
        let (rewritten, count) = rewrite_markdown(
            &text,
            &entry.raw_path,
            &entry.out_path,
            raw_path_map,
            id_to_path,
        );
        let final_text = if add_frontmatter {
            prepend_frontmatter(
                &rewritten,
                &entry.title,
                entry.notion_id.as_deref(),
                base_url,
                &entry.section,
                &entry.out_path,
            )
        } else {
            rewritten
        };
        PreparedWrite {
            rel_path: entry.out_path,
            bytes: final_text.into_bytes(),
            rewritten_links: count,
            record,
        }
    } else {
        PreparedWrite {
            rel_path: entry.out_path,
            bytes: entry.bytes,
            rewritten_links: 0,
            record,
        }
    }
}

fn load_sidebar_map(explicit: Option<&Path>) -> Result<Option<SidebarMap>> {
    if let Some(path) = explicit {
        let raw = fs::read_to_string(path)
            .with_context(|| format!("failed to read sidebar map {}", path.display()))?;
        let parsed: SidebarMap = serde_json::from_str(&raw)
            .with_context(|| format!("invalid JSON in sidebar map {}", path.display()))?;
        return Ok(Some(parsed));
    }

    let mut candidates = vec![
        PathBuf::from("tools/notionpull/sidebar_map.json"),
        PathBuf::from("sidebar_map.json"),
    ];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("sidebar_map.json"));
        }
    }

    for candidate in candidates {
        if candidate.is_file() {
            let raw = fs::read_to_string(&candidate)
                .with_context(|| format!("failed to read sidebar map {}", candidate.display()))?;
            let parsed: SidebarMap = serde_json::from_str(&raw)
                .with_context(|| format!("invalid JSON in sidebar map {}", candidate.display()))?;
            return Ok(Some(parsed));
        }
    }

    Ok(None)
}

fn clean_output_dir(out: &Path) -> Result<()> {
    let abs = if out.is_absolute() {
        out.to_path_buf()
    } else {
        std::env::current_dir()?.join(out)
    };
    let last_name = abs.components().next_back().and_then(|c| match c {
        Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
        _ => None,
    });
    match last_name.as_deref() {
        None | Some("") | Some(".git") | Some(".") | Some("..") => {
            bail!(
                "refusing to clean unsafe output directory path {}",
                out.display()
            );
        }
        _ => {}
    }
    if abs.parent().is_none() || abs == Path::new("/") {
        bail!("refusing to clean root directory {}", abs.display());
    }
    if abs.exists() {
        fs::remove_dir_all(&abs)
            .with_context(|| format!("failed to clean output directory {}", abs.display()))?;
    }
    Ok(())
}

fn load_inputs(inputs: &[PathBuf]) -> Result<Vec<RawEntry>> {
    if inputs.is_empty() {
        bail!("at least one input zip archive or directory is required");
    }

    let mut all_entries = Vec::new();
    for input in inputs {
        let meta = fs::metadata(input)
            .with_context(|| format!("cannot access input path {}", input.display()))?;
        let mut batch = Vec::new();
        if meta.is_dir() {
            read_dir_recursive(input, input, &mut batch)?;
        } else {
            let file_bytes = fs::read(input)
                .with_context(|| format!("failed to read archive {}", input.display()))?;
            read_zip_bytes(&file_bytes, &input.display().to_string(), 0, &mut batch)?;
        }
        unwrap_notion_wrappers(&mut batch);
        all_entries.extend(batch);
    }

    dedup_raw_entries(&mut all_entries);
    Ok(all_entries)
}

fn read_dir_recursive(root: &Path, current: &Path, out: &mut Vec<RawEntry>) -> Result<()> {
    let mut entries: Vec<fs::DirEntry> = fs::read_dir(current)
        .with_context(|| format!("failed to read directory {}", current.display()))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let path = entry.path();
        let file_type = entry
            .file_type()
            .with_context(|| format!("failed to inspect entry {}", path.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if is_ignored_name(&name) {
            continue;
        }
        if file_type.is_dir() {
            read_dir_recursive(root, &path, out)?;
        } else if file_type.is_file() {
            let rel = path.strip_prefix(root).with_context(|| {
                format!("path {} escapes root {}", path.display(), root.display())
            })?;
            let segments: Vec<String> = rel
                .components()
                .filter_map(|c| match c {
                    Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
                    _ => None,
                })
                .collect();
            if segments.is_empty() {
                continue;
            }
            let bytes = fs::read(&path)
                .with_context(|| format!("failed to read file {}", path.display()))?;
            if should_unpack_nested_zip(&segments, 0) {
                read_zip_bytes(&bytes, &path.display().to_string(), 1, out)?;
            } else {
                out.push(RawEntry {
                    raw_segments: segments,
                    bytes,
                });
            }
        }
    }
    Ok(())
}

fn read_zip_bytes(bytes: &[u8], label: &str, depth: usize, out: &mut Vec<RawEntry>) -> Result<()> {
    if depth > MAX_ZIP_DEPTH {
        bail!("nested zip depth exceeded {MAX_ZIP_DEPTH} while reading {label}");
    }

    let cursor = Cursor::new(bytes);
    let mut archive =
        ZipArchive::new(cursor).with_context(|| format!("invalid zip archive {label}"))?;

    for idx in 0..archive.len() {
        let mut file = archive
            .by_index(idx)
            .with_context(|| format!("failed to read zip entry #{idx} in {label}"))?;
        let raw_name = file.name().to_owned();
        if file.is_dir() {
            let _ = validate_entry_path(&raw_name)?;
            continue;
        }

        let segments = validate_entry_path(&raw_name)?;
        if segments.is_empty() || segments.iter().any(|s| is_ignored_name(s)) {
            continue;
        }

        let mut buf = Vec::new();
        file.read_to_end(&mut buf)
            .with_context(|| format!("failed to decompress entry '{raw_name}' in {label}"))?;

        if should_unpack_nested_zip(&segments, depth) {
            let nested_label = format!("{label}::{raw_name}");
            read_zip_bytes(&buf, &nested_label, depth + 1, out)?;
        } else {
            out.push(RawEntry {
                raw_segments: segments,
                bytes: buf,
            });
        }
    }
    Ok(())
}

fn validate_entry_path(raw: &str) -> Result<Vec<String>> {
    if raw.contains('\0') {
        bail!("unsafe zip entry path contains null byte");
    }
    if raw.starts_with('/') || raw.starts_with('\\') {
        bail!("unsafe absolute zip entry path: {raw}");
    }
    let bytes = raw.as_bytes();
    if bytes.len() >= 2
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes.len() == 2 || bytes[2] == b'/' || bytes[2] == b'\\')
    {
        bail!("unsafe drive-prefixed zip entry path: {raw}");
    }

    let trimmed = raw.trim_end_matches(['/', '\\']);
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let mut segments = Vec::new();
    for part in trimmed.split(['/', '\\']) {
        if part.is_empty() || part == "." || part == ".." {
            bail!("unsafe zip entry path segment '{part}' in: {raw}");
        }
        segments.push(part.to_owned());
    }
    Ok(segments)
}

fn should_unpack_nested_zip(segments: &[String], depth: usize) -> bool {
    if depth >= MAX_ZIP_DEPTH {
        return false;
    }
    let Some(filename) = segments.last() else {
        return false;
    };
    if !filename.to_ascii_lowercase().ends_with(".zip") {
        return false;
    }
    segments.len() == 1
        || filename.starts_with("ExportBlock-")
        || (segments.len() == 2 && is_archive_wrapper(&segments[0]))
}

fn is_ignored_name(name: &str) -> bool {
    matches!(name, "__MACOSX" | ".DS_Store" | "Thumbs.db")
}

fn is_archive_wrapper(segment: &str) -> bool {
    segment.starts_with("Export-") || segment.starts_with("ExportBlock-")
}

/// Strips Notion's outer archive wrapper folder (`Export-<uuid>` or `ExportBlock-...`)
/// while preserving `Private & Shared` / `Teamspaces` inside `raw_segments` for relative link lookup.
fn unwrap_notion_wrappers(entries: &mut [RawEntry]) {
    loop {
        if entries.is_empty() {
            break;
        }
        let first = entries[0].raw_segments[0].clone();
        if !is_archive_wrapper(&first) {
            break;
        }
        let all_wrapped = entries
            .iter()
            .all(|e| e.raw_segments.len() >= 2 && e.raw_segments[0] == first);
        if !all_wrapped {
            break;
        }
        for entry in entries.iter_mut() {
            entry.raw_segments.remove(0);
        }
    }
}

fn dedup_raw_entries(entries: &mut Vec<RawEntry>) {
    let mut seen = HashSet::new();
    entries.retain(|e| seen.insert(e.raw_segments.join("/")));
}

fn strip_notion_id(stem: &str) -> (String, Option<String>, bool) {
    if let Some(before_all) = stem.strip_suffix("_all") {
        if let Some((title, id)) = split_trailing_hex_id(before_all) {
            return (title, Some(id), true);
        }
    }
    if let Some((title, id)) = split_trailing_hex_id(stem) {
        return (title, Some(id), false);
    }
    let clean = stem.trim();
    let title = if clean.is_empty() {
        "Untitled".to_owned()
    } else {
        clean.to_owned()
    };
    (title, None, false)
}

fn split_trailing_hex_id(s: &str) -> Option<(String, String)> {
    if s.len() == 32 && is_hex32(s) {
        return Some(("Untitled".to_owned(), s.to_ascii_lowercase()));
    }
    if s.len() > 33 {
        let split_at = s.len() - 32;
        if s.is_char_boundary(split_at)
            && s.as_bytes()[split_at - 1] == b' '
            && is_hex32(&s[split_at..])
        {
            let title_part = s[..split_at - 1].trim();
            let title = if title_part.is_empty() {
                "Untitled".to_owned()
            } else {
                title_part.to_owned()
            };
            return Some((title, s[split_at..].to_ascii_lowercase()));
        }
    }
    None
}

fn extract_notion_id_from_name(name: &str) -> Option<String> {
    let stem = split_extension(name).0;
    strip_notion_id(stem).1.or_else(|| {
        if stem.len() > 33 {
            let split_at = stem.len() - 32;
            if stem.is_char_boundary(split_at)
                && stem.as_bytes()[split_at - 1] == b'-'
                && is_hex32(&stem[split_at..])
            {
                return Some(stem[split_at..].to_ascii_lowercase());
            }
        }
        None
    })
}

fn is_hex32(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn sanitize_ntfs_segment(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for ch in name.chars() {
        if matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || ch.is_control() {
            out.push('-');
        } else {
            out.push(ch);
        }
    }

    let collapsed = out.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed
        .trim_end_matches(['.', ' '])
        .trim_start_matches(' ');
    let candidate = if trimmed.is_empty() {
        "Untitled".to_owned()
    } else {
        trimmed.to_owned()
    };

    let stem_upper = candidate
        .split('.')
        .next()
        .unwrap_or("")
        .to_ascii_uppercase();
    if matches!(
        stem_upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    ) {
        format!("_{candidate}")
    } else {
        candidate
    }
}

fn split_extension(filename: &str) -> (&str, Option<&str>) {
    match filename.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && !ext.is_empty() && !ext.contains(' ') => {
            (stem, Some(ext))
        }
        _ => (filename, None),
    }
}

struct SidebarLookup<'a> {
    id_to_section: HashMap<String, &'a str>,
    title_to_section: HashMap<String, &'a str>,
    section_names: HashMap<String, &'a str>,
}

impl<'a> SidebarLookup<'a> {
    fn new(sidebar: &'a SidebarMap) -> Self {
        let mut id_to_section = HashMap::new();
        let mut title_to_section = HashMap::new();
        let mut section_names = HashMap::new();

        for sec in &sidebar.sections {
            section_names.insert(
                sanitize_ntfs_segment(&sec.name).to_ascii_lowercase(),
                sec.name.as_str(),
            );
            for root in &sec.roots {
                id_to_section.insert(root.id.to_ascii_lowercase(), sec.name.as_str());
                for alias in &root.aliases {
                    id_to_section.insert(alias.to_ascii_lowercase(), sec.name.as_str());
                }
                title_to_section.insert(
                    sanitize_ntfs_segment(&root.title).to_ascii_lowercase(),
                    sec.name.as_str(),
                );
            }
        }

        Self {
            id_to_section,
            title_to_section,
            section_names,
        }
    }
}

fn plan_layout(mut raw_entries: Vec<RawEntry>, sidebar: Option<&SidebarMap>) -> LayoutPlan {
    raw_entries.sort_by(|a, b| a.raw_segments.cmp(&b.raw_segments));

    let lookup = sidebar.map(SidebarLookup::new);
    let mut unmapped_set: HashSet<String> = HashSet::new();

    struct Prepared<'a> {
        raw_path: String,
        section: String,
        raw_dir_keys: Vec<(String, String, Option<String>)>,
        file_title: String,
        file_id: Option<String>,
        had_all: bool,
        ext_lower: Option<String>,
        orig_ext: Option<String>,
        kind: EntryKind,
        bytes: &'a [u8],
    }

    let mut prepared = Vec::with_capacity(raw_entries.len());
    for entry in &raw_entries {
        let seg_count = entry.raw_segments.len();
        let raw_path = entry.raw_segments.join("/");

        let mut dir_start_idx = 0usize;
        while dir_start_idx + 1 < seg_count
            && is_notion_container(&entry.raw_segments[dir_start_idx])
        {
            dir_start_idx += 1;
        }

        let first = &entry.raw_segments[dir_start_idx];
        let (first_stem, _) = if dir_start_idx + 1 == seg_count {
            split_extension(first)
        } else {
            (first.as_str(), None)
        };
        let (first_title, first_id, _) = strip_notion_id(first_stem);
        let first_clean = sanitize_ntfs_segment(&first_title);

        let section = if let Some(ref lk) = lookup {
            if dir_start_idx + 1 < seg_count && first_id.is_none() {
                if let Some(&sec_name) = lk.section_names.get(&first_clean.to_ascii_lowercase()) {
                    dir_start_idx += 1;
                    sec_name.to_owned()
                } else {
                    resolve_root_section(lk, &first_clean, first_id.as_deref(), &mut unmapped_set)
                }
            } else {
                resolve_root_section(lk, &first_clean, first_id.as_deref(), &mut unmapped_set)
            }
        } else {
            "Root".to_owned()
        };

        let mut raw_dir_keys = Vec::new();
        if lookup.is_some() {
            raw_dir_keys.push((section.clone(), sanitize_ntfs_segment(&section), None));
        }
        for seg in &entry.raw_segments[dir_start_idx..seg_count - 1] {
            let (title, id, _) = strip_notion_id(seg);
            raw_dir_keys.push((seg.clone(), sanitize_ntfs_segment(&title), id));
        }

        let file_seg = &entry.raw_segments[seg_count - 1];
        let (file_stem, orig_ext_opt) = split_extension(file_seg);
        let orig_ext = orig_ext_opt.map(ToOwned::to_owned);
        let ext_lower = orig_ext.as_deref().map(str::to_ascii_lowercase);
        let kind = match ext_lower.as_deref() {
            Some("md") => EntryKind::Markdown,
            Some("csv") => EntryKind::Csv,
            _ => EntryKind::Asset,
        };

        let (file_title, file_id, had_all) = if kind == EntryKind::Asset {
            (sanitize_ntfs_segment(file_stem), None, false)
        } else {
            let (t, id, all) = strip_notion_id(file_stem);
            (sanitize_ntfs_segment(&t), id, all)
        };

        prepared.push(Prepared {
            raw_path,
            section,
            raw_dir_keys,
            file_title,
            file_id,
            had_all,
            ext_lower,
            orig_ext,
            kind,
            bytes: &entry.bytes,
        });
    }

    let mut dir_name_map: HashMap<(String, EntityKey), String> = HashMap::new();
    let mut entity_stem_map: HashMap<(String, EntityKey), String> = HashMap::new();
    let mut used_ci: HashMap<String, HashMap<String, EntityKey>> = HashMap::new();

    let mut resolved_dirs: Vec<String> = Vec::with_capacity(prepared.len());
    for item in &prepared {
        let mut out_parent = String::new();
        for (raw_seg, clean_seg, id_opt) in &item.raw_dir_keys {
            let ekey = match id_opt {
                Some(id) => EntityKey::NotionId(id.clone()),
                None => EntityKey::Plain(raw_seg.clone()),
            };
            let assigned = resolve_unique_stem(
                &out_parent,
                clean_seg,
                &ekey,
                &[""],
                &mut dir_name_map,
                &mut used_ci,
            );
            if let Some(id) = id_opt {
                entity_stem_map
                    .entry((out_parent.clone(), EntityKey::NotionId(id.clone())))
                    .or_insert_with(|| assigned.clone());
            }
            out_parent = join_rel(&out_parent, &assigned);
        }
        resolved_dirs.push(out_parent);
    }

    let mut entries = Vec::with_capacity(prepared.len());
    let mut raw_path_map = HashMap::new();
    let mut id_to_path: HashMap<String, String> = HashMap::new();

    for (idx, item) in prepared.into_iter().enumerate() {
        let out_dir = &resolved_dirs[idx];
        let ext_suffix = item
            .orig_ext
            .as_deref()
            .map(|e| format!(".{e}"))
            .unwrap_or_default();

        let ekey = match &item.file_id {
            Some(id) => EntityKey::NotionId(id.clone()),
            None => EntityKey::Plain(format!("{}{ext_suffix}", item.file_title)),
        };

        let suffixes: Vec<String> = match (&item.file_id, item.ext_lower.as_deref()) {
            (Some(_), Some("md")) => vec![".md".to_owned(), "".to_owned()],
            (Some(_), Some("csv")) => vec![".csv".to_owned(), "_all.csv".to_owned(), "".to_owned()],
            _ => vec![ext_suffix.clone()],
        };
        let suffix_refs: Vec<&str> = suffixes.iter().map(String::as_str).collect();

        let stem = resolve_unique_stem(
            out_dir,
            &item.file_title,
            &ekey,
            &suffix_refs,
            &mut entity_stem_map,
            &mut used_ci,
        );

        let filename = if item.had_all {
            format!("{stem}_all{ext_suffix}")
        } else {
            format!("{stem}{ext_suffix}")
        };
        let out_path = join_rel(out_dir, &filename);

        raw_path_map.insert(item.raw_path.clone(), out_path.clone());
        if let Some(ref id) = item.file_id {
            let should_insert = match id_to_path.get(id) {
                None => true,
                Some(existing) => {
                    item.kind == EntryKind::Markdown && !existing.ends_with(".md")
                        || (item.kind == EntryKind::Csv
                            && existing.ends_with("_all.csv")
                            && !item.had_all)
                }
            };
            if should_insert {
                id_to_path.insert(id.clone(), out_path.clone());
            }
        }

        entries.push(PlannedEntry {
            raw_path: item.raw_path,
            out_path,
            title: item.file_title,
            notion_id: item.file_id,
            section: item.section,
            kind: item.kind,
            bytes: item.bytes.to_vec(),
        });
    }

    let mut unmapped_roots: Vec<String> = unmapped_set.into_iter().collect();
    unmapped_roots.sort();

    LayoutPlan {
        entries,
        raw_path_map,
        id_to_path,
        unmapped_roots,
    }
}

fn is_notion_container(seg: &str) -> bool {
    let lower = seg.trim().to_ascii_lowercase();
    matches!(lower.as_str(), "private & shared" | "teamspaces")
}

fn resolve_root_section(
    lk: &SidebarLookup<'_>,
    clean_title: &str,
    id: Option<&str>,
    unmapped: &mut HashSet<String>,
) -> String {
    if let Some(id_val) = id {
        if let Some(&sec) = lk.id_to_section.get(&id_val.to_ascii_lowercase()) {
            return sec.to_owned();
        }
    }
    if let Some(&sec) = lk.title_to_section.get(&clean_title.to_ascii_lowercase()) {
        return sec.to_owned();
    }
    let label = match id {
        Some(id_val) => format!("{clean_title} ({id_val})"),
        None => clean_title.to_owned(),
    };
    unmapped.insert(label);
    "Other".to_owned()
}

fn resolve_unique_stem(
    parent_dir: &str,
    base_stem: &str,
    entity: &EntityKey,
    collision_suffixes: &[&str],
    stem_cache: &mut HashMap<(String, EntityKey), String>,
    used_ci: &mut HashMap<String, HashMap<String, EntityKey>>,
) -> String {
    let dir_used = used_ci.entry(parent_dir.to_owned()).or_default();
    let cache_key = (parent_dir.to_owned(), entity.clone());
    if let Some(existing) = stem_cache.get(&cache_key) {
        for suf in collision_suffixes {
            let full_ci = format!("{existing}{suf}").to_ascii_lowercase();
            dir_used.entry(full_ci).or_insert_with(|| entity.clone());
        }
        return existing.clone();
    }

    let candidate = pick_non_colliding_stem(base_stem, entity, collision_suffixes, dir_used);
    for suf in collision_suffixes {
        let full_ci = format!("{candidate}{suf}").to_ascii_lowercase();
        dir_used.entry(full_ci).or_insert_with(|| entity.clone());
    }
    stem_cache.insert(cache_key, candidate.clone());
    candidate
}

fn pick_non_colliding_stem(
    base: &str,
    entity: &EntityKey,
    suffixes: &[&str],
    dir_used: &HashMap<String, EntityKey>,
) -> String {
    let collides = |stem: &str| -> bool {
        suffixes.iter().any(|suf| {
            let key = format!("{stem}{suf}").to_ascii_lowercase();
            matches!(dir_used.get(&key), Some(owner) if owner != entity)
        })
    };

    if !collides(base) {
        return base.to_owned();
    }
    if let EntityKey::NotionId(id) = entity {
        let with_id = format!("{base} ({})", &id[..6]);
        if !collides(&with_id) {
            return with_id;
        }
    }
    for n in 2.. {
        let numbered = format!("{base} ({n})");
        if !collides(&numbered) {
            return numbered;
        }
    }
    unreachable!()
}

fn join_rel(dir: &str, seg: &str) -> String {
    if dir.is_empty() {
        seg.to_owned()
    } else {
        format!("{dir}/{seg}")
    }
}

fn rewrite_markdown(
    content: &str,
    current_raw_path: &str,
    current_out_path: &str,
    raw_path_map: &HashMap<String, String>,
    id_to_path: &HashMap<String, String>,
) -> (String, usize) {
    let raw_dir = parent_dir(current_raw_path);
    let out_dir = parent_dir(current_out_path);

    let mut out = String::with_capacity(content.len());
    let mut rewrites = 0usize;

    let mut pos = 0usize;
    let mut in_fence: Option<(u8, usize)> = None;
    let mut prose_start = 0usize;

    while pos < content.len() {
        let line_end = match content[pos..].find('\n') {
            Some(rel) => pos + rel + 1,
            None => content.len(),
        };
        let line = &content[pos..line_end];

        if let Some((fence_ch, fence_len)) = in_fence {
            out.push_str(line);
            if is_closing_fence(line, fence_ch, fence_len) {
                in_fence = None;
                prose_start = line_end;
            }
        } else if let Some((fence_ch, fence_len)) = parse_opening_fence(line) {
            if prose_start < pos {
                rewrites += rewrite_prose(
                    &content[prose_start..pos],
                    raw_dir,
                    out_dir,
                    raw_path_map,
                    id_to_path,
                    &mut out,
                );
            }
            out.push_str(line);
            in_fence = Some((fence_ch, fence_len));
            prose_start = line_end;
        }

        pos = line_end;
    }

    if in_fence.is_none() && prose_start < content.len() {
        rewrites += rewrite_prose(
            &content[prose_start..],
            raw_dir,
            out_dir,
            raw_path_map,
            id_to_path,
            &mut out,
        );
    }

    (out, rewrites)
}

fn prepend_frontmatter(
    content: &str,
    title: &str,
    notion_id: Option<&str>,
    base_url: &str,
    section: &str,
    rel_path: &str,
) -> String {
    if content.starts_with("---\n") || content.starts_with("---\r\n") {
        return content.to_owned();
    }

    let mut fm = String::with_capacity(256 + content.len());
    fm.push_str("---\n");
    fm.push_str("title: ");
    fm.push_str(&yaml_quote(title));
    fm.push('\n');
    if let Some(id) = notion_id {
        fm.push_str("notion_id: ");
        fm.push_str(&yaml_quote(id));
        fm.push('\n');
        if !base_url.is_empty() {
            let trimmed_base = base_url.trim_end_matches('/');
            fm.push_str("notion_url: ");
            fm.push_str(&yaml_quote(&format!("{trimmed_base}/{id}")));
            fm.push('\n');
        }
    }
    fm.push_str("section: ");
    fm.push_str(&yaml_quote(section));
    fm.push('\n');
    fm.push_str("path: ");
    fm.push_str(&yaml_quote(rel_path));
    fm.push('\n');
    fm.push_str("---\n\n");
    fm.push_str(content.trim_start_matches(['\r', '\n']));
    fm
}

fn yaml_quote(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn parse_opening_fence(line: &str) -> Option<(u8, usize)> {
    let trimmed_line = line.trim_end_matches(['\r', '\n']);
    let bytes = trimmed_line.as_bytes();
    let mut idx = 0usize;
    while idx < bytes.len() && idx < 3 && bytes[idx] == b' ' {
        idx += 1;
    }
    if idx >= bytes.len() {
        return None;
    }
    let ch = bytes[idx];
    if ch != b'`' && ch != b'~' {
        return None;
    }
    let mut len = 0usize;
    while idx + len < bytes.len() && bytes[idx + len] == ch {
        len += 1;
    }
    if len < 3 {
        return None;
    }
    if ch == b'`' && bytes[idx + len..].contains(&b'`') {
        return None;
    }
    Some((ch, len))
}

fn is_closing_fence(line: &str, fence_ch: u8, min_len: usize) -> bool {
    let trimmed_line = line.trim_end_matches(['\r', '\n']);
    let bytes = trimmed_line.as_bytes();
    let mut idx = 0usize;
    while idx < bytes.len() && idx < 3 && bytes[idx] == b' ' {
        idx += 1;
    }
    let mut len = 0usize;
    while idx + len < bytes.len() && bytes[idx + len] == fence_ch {
        len += 1;
    }
    if len < min_len {
        return false;
    }
    bytes[idx + len..].iter().all(|b| *b == b' ' || *b == b'\t')
}

fn rewrite_prose(
    prose: &str,
    raw_dir: &str,
    out_dir: &str,
    raw_path_map: &HashMap<String, String>,
    id_to_path: &HashMap<String, String>,
    out: &mut String,
) -> usize {
    let bytes = prose.as_bytes();
    let mut i = 0usize;
    let mut rewrites = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            let next_len = prose[i + 1..].chars().next().map_or(1, char::len_utf8);
            out.push_str(&prose[i..i + 1 + next_len]);
            i += 1 + next_len;
            continue;
        }

        if bytes[i] == b'`' {
            let end = find_inline_code_end(prose, i);
            out.push_str(&prose[i..end]);
            i = end;
            continue;
        }

        if bytes[i] == b'[' {
            if let Some(close_bracket) = find_matching_bracket(prose, i) {
                let after_bracket = close_bracket + 1;
                if after_bracket < bytes.len() && bytes[after_bracket] == b'(' {
                    if let Some(close_paren) = find_matching_paren(prose, after_bracket) {
                        out.push('[');
                        rewrites += rewrite_prose(
                            &prose[i + 1..close_bracket],
                            raw_dir,
                            out_dir,
                            raw_path_map,
                            id_to_path,
                            out,
                        );
                        out.push_str("](");
                        let inner_dest = &prose[after_bracket + 1..close_paren];
                        let (new_dest, changed) = rewrite_link_payload(
                            inner_dest,
                            raw_dir,
                            out_dir,
                            raw_path_map,
                            id_to_path,
                        );
                        out.push_str(&new_dest);
                        out.push(')');
                        if changed {
                            rewrites += 1;
                        }
                        i = close_paren + 1;
                        continue;
                    }
                }
            }
        }

        let ch_len = prose[i..].chars().next().map_or(1, char::len_utf8);
        out.push_str(&prose[i..i + ch_len]);
        i += ch_len;
    }

    rewrites
}

fn find_inline_code_end(text: &str, start: usize) -> usize {
    let bytes = text.as_bytes();
    let mut tick_len = 0usize;
    while start + tick_len < bytes.len() && bytes[start + tick_len] == b'`' {
        tick_len += 1;
    }
    let mut idx = start + tick_len;
    while idx < bytes.len() {
        if bytes[idx] == b'\n' && bytes.get(idx + 1) == Some(&b'\n') {
            break;
        }
        if bytes[idx] == b'`' {
            let mut run = 0usize;
            while idx + run < bytes.len() && bytes[idx + run] == b'`' {
                run += 1;
            }
            if run == tick_len {
                return idx + run;
            }
            idx += run;
            continue;
        }
        idx += 1;
    }
    start + tick_len
}

fn find_matching_bracket(text: &str, open_idx: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 1usize;
    let mut i = open_idx + 1;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            i += 2;
            continue;
        }
        if bytes[i] == b'`' {
            i = find_inline_code_end(text, i);
            continue;
        }
        if bytes[i] == b'\n' && bytes.get(i + 1) == Some(&b'\n') {
            return None;
        }
        match bytes[i] {
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn find_matching_paren(text: &str, open_idx: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 1usize;
    let mut in_quote: Option<u8> = None;
    let mut i = open_idx + 1;

    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            i += 2;
            continue;
        }
        if bytes[i] == b'\n' && bytes.get(i + 1) == Some(&b'\n') {
            return None;
        }
        if let Some(q) = in_quote {
            if bytes[i] == q {
                in_quote = None;
            }
            i += 1;
            continue;
        }
        match bytes[i] {
            b'"' | b'\'' if i > open_idx + 1 && bytes[i - 1].is_ascii_whitespace() => {
                in_quote = Some(bytes[i]);
            }
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn rewrite_link_payload(
    payload: &str,
    raw_dir: &str,
    out_dir: &str,
    raw_path_map: &HashMap<String, String>,
    id_to_path: &HashMap<String, String>,
) -> (String, bool) {
    let trimmed = payload.trim();
    if trimmed.is_empty() {
        return (payload.to_owned(), false);
    }

    let (dest_part, title_suffix, wrapped_angles) = split_dest_and_title(trimmed);
    if dest_part.is_empty() || dest_part.starts_with('#') || has_uri_scheme(dest_part) {
        return (payload.to_owned(), false);
    }

    let (path_part, fragment) = match dest_part.find('#') {
        Some(idx) => (&dest_part[..idx], &dest_part[idx..]),
        None => (dest_part, ""),
    };
    if path_part.is_empty() {
        return (payload.to_owned(), false);
    }

    let decoded = percent_decode_str(path_part).decode_utf8_lossy();
    let Some(resolved_raw) = resolve_relative_raw(raw_dir, decoded.as_ref()) else {
        return (payload.to_owned(), false);
    };

    let target_out = raw_path_map
        .get(&resolved_raw)
        .or_else(|| extract_notion_id_from_name(&resolved_raw).and_then(|id| id_to_path.get(&id)));

    let Some(out_target) = target_out else {
        return (payload.to_owned(), false);
    };

    let rel_out = compute_relative_path(out_dir, out_target);
    let encoded_rel = encode_rel_path(&rel_out);
    let new_dest = if wrapped_angles {
        format!("<{encoded_rel}{fragment}>{title_suffix}")
    } else {
        format!("{encoded_rel}{fragment}{title_suffix}")
    };

    let changed = new_dest != payload;
    (new_dest, changed)
}

fn split_dest_and_title(trimmed: &str) -> (&str, &str, bool) {
    if let Some(after_lt) = trimmed.strip_prefix('<') {
        let bytes = after_lt.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() {
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if bytes[i] == b'>' {
                return (&after_lt[..i], &after_lt[i + 1..], true);
            }
            i += 1;
        }
    }

    if let Some(quote_char) = trimmed.chars().last().filter(|c| *c == '"' || *c == '\'') {
        let bytes = trimmed.as_bytes();
        let mut i = bytes.len() - 1;
        while i > 0 {
            i -= 1;
            if bytes[i] == quote_char as u8 && (i == 0 || bytes[i - 1] != b'\\') {
                let before_quote = &trimmed[..i];
                let dest = before_quote.trim_end();
                if dest.len() < before_quote.len() && !dest.is_empty() {
                    return (dest, &trimmed[dest.len()..], false);
                }
                break;
            }
        }
    }

    (trimmed, "", false)
}

fn has_uri_scheme(dest: &str) -> bool {
    let Some(colon) = dest.find(':') else {
        return false;
    };
    if colon == 0 {
        return false;
    }
    let scheme = &dest[..colon];
    scheme
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
}

fn resolve_relative_raw(base_dir: &str, rel: &str) -> Option<String> {
    let normalized = rel.replace('\\', "/");
    if normalized.starts_with('/') {
        return None;
    }

    let mut stack: Vec<&str> = if base_dir.is_empty() {
        Vec::new()
    } else {
        base_dir.split('/').collect()
    };

    for seg in normalized.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                stack.pop()?;
            }
            other => stack.push(other),
        }
    }

    Some(stack.join("/"))
}

fn compute_relative_path(from_dir: &str, to_path: &str) -> String {
    let from_parts: Vec<&str> = if from_dir.is_empty() {
        Vec::new()
    } else {
        from_dir.split('/').collect()
    };
    let to_parts: Vec<&str> = to_path.split('/').collect();

    let mut common = 0usize;
    while common < from_parts.len()
        && common < to_parts.len().saturating_sub(1)
        && from_parts[common] == to_parts[common]
    {
        common += 1;
    }

    let mut rel_parts: Vec<&str> = vec![".."; from_parts.len() - common];
    rel_parts.extend_from_slice(&to_parts[common..]);
    rel_parts.join("/")
}

fn encode_rel_path(path: &str) -> String {
    path.split('/')
        .map(|seg| utf8_percent_encode(seg, LINK_ENCODE_SET).to_string())
        .collect::<Vec<_>>()
        .join("/")
}

fn parent_dir(path: &str) -> &str {
    match path.rsplit_once('/') {
        Some((dir, _)) => dir,
        None => "",
    }
}

fn build_index_md(records: &[ManifestRecord], section_order: &[String], workspace: &str) -> String {
    let mut by_section: HashMap<&str, Vec<&ManifestRecord>> = HashMap::new();
    let mut pages = 0usize;
    let mut databases = 0usize;
    let mut assets = 0usize;

    for rec in records {
        match rec.kind {
            "page" => pages += 1,
            "database" => databases += 1,
            _ => assets += 1,
        }
        if rec.kind != "asset" {
            by_section
                .entry(rec.section.as_str())
                .or_default()
                .push(rec);
        }
    }

    let mut ordered_sections: Vec<String> = Vec::new();
    for sec in section_order {
        if by_section.contains_key(sec.as_str()) {
            ordered_sections.push(sec.clone());
        }
    }
    let mut extras: Vec<String> = by_section
        .keys()
        .filter(|k| !ordered_sections.iter().any(|s| s == *k))
        .map(|s| (*s).to_owned())
        .collect();
    extras.sort();
    ordered_sections.extend(extras);

    let mut out = String::new();
    out.push_str(&format!("# {workspace} Notion Index\n\n"));
    out.push_str(&format!(
        "Total: **{pages}** pages, **{databases}** database CSVs, **{assets}** media/assets.\n\n"
    ));

    for sec in ordered_sections {
        let Some(items) = by_section.get(sec.as_str()) else {
            continue;
        };
        let mut tree = TreeNode::default();
        for rec in items {
            let rel_within_section = rec
                .path
                .strip_prefix(&format!("{sec}/"))
                .unwrap_or(&rec.path);
            let segments: Vec<&str> = rel_within_section.split('/').collect();
            insert_tree(&mut tree, &segments, rec);
        }

        out.push_str(&format!("## {sec} ({})\n\n", items.len()));
        render_tree(&tree, 0, &mut out);
        out.push('\n');
    }

    out
}

#[derive(Default)]
struct TreeNode<'a> {
    files: Vec<&'a ManifestRecord>,
    children: BTreeMap<String, TreeNode<'a>>,
}

fn insert_tree<'a>(node: &mut TreeNode<'a>, segments: &[&str], rec: &'a ManifestRecord) {
    if segments.len() <= 1 {
        node.files.push(rec);
        return;
    }
    let child = node.children.entry(segments[0].to_owned()).or_default();
    insert_tree(child, &segments[1..], rec);
}

fn render_tree(node: &TreeNode<'_>, depth: usize, out: &mut String) {
    let indent = "  ".repeat(depth);
    let mut files: Vec<&ManifestRecord> = node.files.clone();
    files.sort_by(|a, b| a.path.cmp(&b.path));

    let mut rendered_dirs = HashSet::new();
    for rec in &files {
        let encoded = encode_rel_path(&rec.path);
        let suffix = if rec.kind == "database" {
            " *(csv)*"
        } else {
            ""
        };
        out.push_str(&format!("{indent}- [{}]({encoded}){suffix}\n", rec.title));

        let stem = rec
            .path
            .rsplit('/')
            .next()
            .unwrap_or("")
            .rsplit_once('.')
            .map_or("", |(s, _)| s);
        if !stem.is_empty() && !rendered_dirs.contains(stem) {
            if let Some(child) = node.children.get(stem) {
                rendered_dirs.insert(stem.to_owned());
                render_tree(child, depth + 1, out);
            }
        }
    }

    for (dir_name, child) in &node.children {
        if rendered_dirs.contains(dir_name) {
            continue;
        }
        out.push_str(&format!("{indent}- **{dir_name}/**\n"));
        render_tree(child, depth + 1, out);
    }
}

fn build_manifest_json(records: &[ManifestRecord]) -> Result<String> {
    let mut sorted = records.to_vec();
    sorted.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(serde_json::to_string_pretty(&sorted)?)
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    use super::*;

    fn make_zip_bytes(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut buf = Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut buf);
            let opts = SimpleFileOptions::default();
            for (name, data) in files {
                writer.start_file(*name, opts).unwrap();
                writer.write_all(data).unwrap();
            }
            writer.finish().unwrap();
        }
        buf.into_inner()
    }

    fn test_sidebar() -> SidebarMap {
        SidebarMap {
            workspace: "uworbital".to_owned(),
            base_url: "https://app.notion.com/p/uworbital".to_owned(),
            sections: vec![
                SidebarSection {
                    name: "Mechanical".to_owned(),
                    kind: "teamspace".to_owned(),
                    roots: vec![SidebarRoot {
                        title: "Mechanical Home".to_owned(),
                        id: "3d68a26d767780928ff3d78d51e237a1".to_owned(),
                        aliases: vec![],
                    }],
                },
                SidebarSection {
                    name: "Shared".to_owned(),
                    kind: "shared".to_owned(),
                    roots: vec![SidebarRoot {
                        title: "Firmware & Software".to_owned(),
                        id: "a613c4aaa36449969010cabba2fc329d".to_owned(),
                        aliases: vec![],
                    }],
                },
                SidebarSection {
                    name: "Private".to_owned(),
                    kind: "private".to_owned(),
                    roots: vec![SidebarRoot {
                        title: "1:1 notes".to_owned(),
                        id: "26b8a26d7677809ab172f809271b233d".to_owned(),
                        aliases: vec![],
                    }],
                },
            ],
        }
    }

    #[test]
    fn pkce_s256_matches_rfc7636_test_vector() {
        assert_eq!(
            pkce_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn extracts_oauth_code_from_full_url_or_path_and_rejects_bad_state() {
        assert_eq!(
            extract_code_from_callback_target(
                "http://127.0.0.1:58370/callback?code=abc123&state=s1",
                "s1"
            )
            .unwrap(),
            "abc123"
        );
        assert_eq!(
            extract_code_from_callback_target("/callback?state=s1&code=xyz", "s1").unwrap(),
            "xyz"
        );
        assert!(extract_code_from_callback_target("/callback?code=abc&state=wrong", "s1").is_err());
    }

    #[tokio::test]
    async fn detects_rate_limit_errors_and_adapts_pacer_without_bursts() {
        assert!(is_rate_limit_message("Rate limited: too many requests"));
        assert!(is_rate_limit_message("HTTP 429 received"));
        assert!(!is_rate_limit_message("Page not found"));

        let pacer = RatePacer::new(120);
        let (extended, stepped) = pacer.on_rate_limit(Duration::from_millis(60)).await;
        assert!(extended);
        assert_eq!(stepped, 90);
        assert_eq!(pacer.active_rpm().await, 90);

        let (extended2, _) = pacer.on_rate_limit(Duration::from_millis(10)).await;
        assert!(!extended2);
        let t0 = Instant::now();
        pacer.acquire(EndpointKind::General).await;
        assert!(t0.elapsed() >= Duration::from_millis(45));

        // Verify zero-burst spacing: waiting longer than min_interval must not grant burst credit.
        let smooth = RatePacer::new(1_200); // 50ms min gap
        tokio::time::sleep(Duration::from_millis(70)).await;
        smooth.acquire(EndpointKind::General).await;
        let t1 = Instant::now();
        smooth.acquire(EndpointKind::General).await;
        assert!(t1.elapsed() >= Duration::from_millis(35));
    }

    #[test]
    fn parses_structured_mcp_rate_and_entitlement_errors() {
        let entitlement = json!({
            "isError": true,
            "content": [{ "type": "text", "text": "Your workspace reached its limit" }],
            "structuredContent": {
                "error": {
                    "code": "usage_limit_reached",
                    "classification": "entitlement",
                    "message": "Query Data Source limit reached",
                    "retry_after_seconds": 2408
                }
            }
        });
        let info = inspect_mcp_error(&entitlement);
        assert_eq!(info.code.as_deref(), Some("usage_limit_reached"));
        assert_eq!(info.reason.as_deref(), Some("entitlement"));
        assert_eq!(info.retry_after_seconds, Some(2408));

        let embedded = json!({
            "isError": true,
            "content": [{
                "type": "text",
                "text": "Rate limited\n\n{\"error\":{\"code\":\"rate_limited\",\"rate_limit_reason\":\"workspace_limit\",\"retry_after_seconds\":12,\"message\":\"slow down\"}}"
            }]
        });
        let info2 = inspect_mcp_error(&embedded);
        assert_eq!(info2.code.as_deref(), Some("rate_limited"));
        assert_eq!(info2.reason.as_deref(), Some("workspace_limit"));
        assert_eq!(info2.retry_after_seconds, Some(12));
    }

    #[test]
    fn selects_unfiltered_table_view_or_unions_distinct_filtered_views() {
        let db_text = r#"
<database url="https://app.notion.com/p/f08be679a9af44e2b805209831ac97c0">
<data-source url="collection://aaaa1111-2222-3333-4444-555566667777" database-url="https://app.notion.com/p/f08be679a9af44e2b805209831ac97c0">
<views>
<view url="view://11111111-1111-1111-1111-111111111111">{"dataSourceUrl":"collection://aaaa1111-2222-3333-4444-555566667777","type":"table","simpleFilters":[{"id":"f1"}]}</view>
<view url="view://22222222-2222-2222-2222-222222222222">{"dataSourceUrl":"collection://aaaa1111-2222-3333-4444-555566667777","type":"board"}</view>
<view url="view://33333333-3333-3333-3333-333333333333">{"dataSourceUrl":"collection://aaaa1111-2222-3333-4444-555566667777","type":"table"}</view>
</views>
</database>
"#;
        let views = extract_notion_views(db_text);
        assert_eq!(views.len(), 3);
        let picked = select_views_for_data_source(
            &views,
            "collection://aaaa1111-2222-3333-4444-555566667777",
        );
        assert_eq!(picked, vec!["33333333333333333333333333333333".to_owned()]);

        let filtered_only = r#"
<view url="view://aaaa1111-1111-1111-1111-111111111111">{"dataSourceUrl":"collection://bbbb","type":"board","simpleFilters":[{"property":"Status","value":"WIP"}]}</view>
<view url="view://bbbb2222-2222-2222-2222-222222222222">{"dataSourceUrl":"collection://bbbb","type":"board","simpleFilters":[{"property":"Status","value":"WIP"}]}</view>
<view url="view://cccc3333-3333-3333-3333-333333333333">{"dataSourceUrl":"collection://bbbb","type":"table","simpleFilters":[{"property":"Status","value":"Done"}]}</view>
"#;
        let fviews = extract_notion_views(filtered_only);
        let unioned = select_views_for_data_source(&fviews, "collection://bbbb");
        assert_eq!(
            unioned,
            vec![
                "aaaa1111111111111111111111111111".to_owned(),
                "cccc3333333333333333333333333333".to_owned(),
            ]
        );
    }

    #[test]
    fn parses_streamable_http_json_and_sse_responses() {
        let json_body = r#"{"jsonrpc":"2.0","id":7,"result":{"tools":[{"name":"notion-fetch"}]}}"#;
        let res = parse_mcp_response("application/json", json_body, 7).unwrap();
        assert_eq!(res["tools"][0]["name"], "notion-fetch");

        let sse_body = "\
event: message\n\
data: {\"jsonrpc\":\"2.0\",\"method\":\"notifications/progress\",\"params\":{\"progress\":1}}\n\n\
event: message\n\
data: {\"jsonrpc\":\"2.0\",\"id\":9,\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"hello\"}]}}\n\n";
        let sse_res = parse_mcp_response("text/event-stream", sse_body, 9).unwrap();
        assert_eq!(extract_tool_text(&sse_res), "hello");
    }

    #[test]
    fn parses_notion_fetch_tags_and_rewrites_mcp_links() {
        let raw = json!({
            "title": "Software Home",
            "url": "https://www.notion.so/3d78a26d7677806da37bd1e6967daf9d",
            "text": "<page url=\"https://www.notion.so/3d78a26d7677806da37bd1e6967daf9d\"><content># Software Home\n\n<page url=\"https://www.notion.so/3d78a26d76778058a405fc0b1c1d416e\">\n<b>Software Wiki</b>\n</page>\n<database url=\"https://www.notion.so/3d78a26d767780a88ac3e760c71eefbf\" data-source-url=\"collection://aaaa1111-2222-3333-4444-555566667777\">SW Meeting Minutes</database>\n<mention url=\"https://app.notion.com/p/3d78a26d767780a88ac3e760c71eefbf\" type=\"database\">Minutes Mention</mention>\nSee [Wiki](https://app.notion.com/p/uworbital/Software-Wiki-3d78a26d76778058a405fc0b1c1d416e#setup).\n```\n<page url=\"https://www.notion.so/3d78a26d76778058a405fc0b1c1d416e\">Keep Literal</page>\n```\n</content></page>"
        })
        .to_string();

        let parsed = parse_notion_fetch_output(&raw, "3d78a26d7677806da37bd1e6967daf9d");
        assert_eq!(parsed.title.as_deref(), Some("Software Home"));
        assert_eq!(parsed.children.len(), 2);
        assert_eq!(parsed.children[0].title, "Software Wiki");
        assert!(parsed.data_sources.is_empty());
        assert_eq!(
            parsed.children[1].data_source_url.as_deref(),
            Some("collection://aaaa1111-2222-3333-4444-555566667777")
        );

        let mut id_map = HashMap::new();
        id_map.insert(
            "3d78a26d76778058a405fc0b1c1d416e".to_owned(),
            "Software/Software Home/Software Wiki.md".to_owned(),
        );
        id_map.insert(
            "3d78a26d767780a88ac3e760c71eefbf".to_owned(),
            "Software/Software Home/SW Meeting Minutes.md".to_owned(),
        );

        let (rewritten, count) =
            rewrite_mcp_markdown(&parsed.markdown, "Software/Software Home.md", &id_map);
        assert_eq!(count, 4);
        assert!(rewritten.contains("[Software Wiki](Software%20Home/Software%20Wiki.md)"));
        assert!(
            rewritten.contains("[SW Meeting Minutes](Software%20Home/SW%20Meeting%20Minutes.md)")
        );
        assert!(rewritten.contains("[Minutes Mention](Software%20Home/SW%20Meeting%20Minutes.md)"));
        assert!(rewritten.contains("[Wiki](Software%20Home/Software%20Wiki.md#setup)"));
        assert!(rewritten.contains("Keep Literal</page>"));

        let ds_raw = json!({
            "results": [{
                "url": "https://app.notion.com/p/1234567890abcdef1234567890abcdef",
                "Doc name": "Orbital Website Revamp",
                "Last edited time": "2026-09-10T18:45:19.088Z"
            }]
        })
        .to_string();
        let (rows, csv) = parse_data_source_query_output(&ds_raw);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].title, "Orbital Website Revamp");
        assert_eq!(
            rows[0].last_edited_at.as_deref(),
            Some("2026-09-10T18:45:19.088Z")
        );
        assert!(csv.unwrap().contains("Orbital Website Revamp"));
    }

    #[tokio::test]
    async fn end_to_end_sync_against_mock_streamable_http_mcp_server() {
        // Prefer `[::1]` so local unit tests stay on Linux `lo` even when WSL2 mirrored `loopback0` drops IPv4.
        let (listener, mcp_url) = match TcpListener::bind("[::1]:0").await {
            Ok(l) => {
                let port = l.local_addr().unwrap().port();
                (l, format!("http://[::1]:{port}/mcp"))
            }
            Err(_) => {
                let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
                let port = l.local_addr().unwrap().port();
                (l, format!("http://127.0.0.1:{port}/mcp"))
            }
        };

        let server = tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                tokio::spawn(async move {
                    let mut buf = vec![0u8; 32768];
                    let n = sock.read(&mut buf).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let body = req.split_once("\r\n\r\n").map_or("", |(_, b)| b);
                    let rpc: Value = serde_json::from_str(body).unwrap_or(Value::Null);
                    let method = rpc.get("method").and_then(Value::as_str).unwrap_or("");
                    let id = rpc.get("id").and_then(Value::as_u64);

                    if method == "notifications/initialized" {
                        let _ = sock
                            .write_all(b"HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                            .await;
                        return;
                    }

                    let resp_json = match method {
                        "initialize" => json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "protocolVersion": MCP_PROTOCOL_VERSION,
                                "capabilities": { "tools": {} },
                                "serverInfo": { "name": "mock-notion-mcp", "version": "1.0" }
                            }
                        }),
                        "tools/list" => json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "tools": [
                                    { "name": "notion-fetch", "inputSchema": { "type": "object", "properties": { "id": { "type": "string" } } } },
                                    { "name": "notion-query-data-sources", "inputSchema": { "type": "object", "properties": { "data_source_url": { "type": "string" }, "mode": { "type": "string" }, "limit": { "type": "integer" } } } }
                                ]
                            }
                        }),
                        "tools/call" => {
                            let tool = rpc["params"]["name"].as_str().unwrap_or("");
                            let text = if tool == "notion-fetch" {
                                let target =
                                    rpc["params"]["arguments"]["id"].as_str().unwrap_or("");
                                if target.contains("3d68a26d") {
                                    json!({
                                        "title": "Mechanical Home",
                                        "url": "https://app.notion.com/p/uworbital/3d68a26d767780928ff3d78d51e237a1",
                                        "text": "<page><content># Mechanical Home\n\n<page url=\"https://www.notion.so/11111111111111111111111111111111\">CAD Standards</page>\n<database url=\"https://www.notion.so/22222222222222222222222222222222\" data-source-url=\"collection://33333333-3333-3333-3333-333333333333\">Parts DB</database>\n</content></page>"
                                    }).to_string()
                                } else if target.contains("11111111") {
                                    json!({
                                        "title": "CAD Standards",
                                        "text": "<content># CAD Standards\n\nUse SolidWorks 2026.\n</content>"
                                    }).to_string()
                                } else if target.contains("22222222") {
                                    json!({
                                        "title": "Parts DB",
                                        "text": "<content><data-source url=\"collection://33333333-3333-3333-3333-333333333333\"/></content>"
                                    }).to_string()
                                } else if target.contains("44444444") {
                                    json!({
                                        "title": "Bracket Rev A",
                                        "text": "<content># Bracket Rev A\n\n6061-T6 aluminum.\n</content>"
                                    }).to_string()
                                } else {
                                    json!({ "title": "Collection", "text": "" }).to_string()
                                }
                            } else {
                                json!({
                                    "results": [
                                        {
                                            "id": "44444444-4444-4444-4444-444444444444",
                                            "title": "Bracket Rev A",
                                            "Material": "6061-T6"
                                        }
                                    ]
                                })
                                .to_string()
                            };
                            json!({
                                "jsonrpc": "2.0",
                                "id": id,
                                "result": {
                                    "content": [{ "type": "text", "text": text }]
                                }
                            })
                        }
                        _ => json!({ "jsonrpc": "2.0", "id": id, "result": {} }),
                    };

                    let sse = format!("event: message\ndata: {}\n\n", resp_json);
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nMcp-Session-Id: sess-1\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        sse.len(),
                        sse
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                });
            }
        });

        let tmp = tempfile::tempdir().unwrap();
        let sidebar_path = tmp.path().join("sidebar.json");
        fs::write(
            &sidebar_path,
            r#"{
              "workspace": "uworbital",
              "base_url": "https://app.notion.com/p/uworbital",
              "sections": [
                {
                  "name": "Mechanical",
                  "kind": "teamspace",
                  "roots": [
                    { "title": "Mechanical Home", "id": "3d68a26d767780928ff3d78d51e237a1", "aliases": [] }
                  ]
                }
              ]
            }"#,
        )
        .unwrap();

        let out_dir = tmp.path().join("notiondata");
        let cache_file = tmp.path().join("cache.json");

        run_sync(SyncArgs {
            out: out_dir.clone(),
            sidebar_map: Some(sidebar_path),
            mcp_url,
            token: Some("test-bearer-token".to_owned()),
            token_file: None,
            concurrency: 4,
            rate_limit: 0,
            skip_db_rows: false,
            refresh_dbs: false,
            max_depth: 6,
            max_pages: None,
            sections: None,
            no_frontmatter: false,
            no_clean: false,
            fresh: true,
            cache_file: Some(cache_file),
            no_browser: true,
            verbose: false,
        })
        .await
        .unwrap();

        server.abort();

        let home = fs::read_to_string(out_dir.join("Mechanical/Mechanical Home.md")).unwrap();
        assert!(home.contains("notion_id: \"3d68a26d767780928ff3d78d51e237a1\""));
        assert!(home.contains("[CAD Standards](Mechanical%20Home/CAD%20Standards.md)"));
        assert!(out_dir
            .join("Mechanical/Mechanical Home/CAD Standards.md")
            .is_file());
        assert!(out_dir
            .join("Mechanical/Mechanical Home/Parts DB.csv")
            .is_file());
        assert!(out_dir
            .join("Mechanical/Mechanical Home/Parts DB/Bracket Rev A.md")
            .is_file());
        let index_md = fs::read_to_string(out_dir.join("INDEX.md")).unwrap();
        assert!(index_md.contains("Bracket Rev A"));
    }

    #[tokio::test]
    async fn view_mode_sync_paginates_complete_rows_without_touching_rows_mode() {
        let (listener, mcp_url) = match TcpListener::bind("[::1]:0").await {
            Ok(l) => {
                let port = l.local_addr().unwrap().port();
                (l, format!("http://[::1]:{port}/mcp"))
            }
            Err(_) => {
                let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
                let port = l.local_addr().unwrap().port();
                (l, format!("http://127.0.0.1:{port}/mcp"))
            }
        };

        let rows_mode_calls = Arc::new(AtomicUsize::new(0));
        let coll_fetch_calls = Arc::new(AtomicUsize::new(0));
        let rows_mode_calls_srv = Arc::clone(&rows_mode_calls);
        let coll_fetch_calls_srv = Arc::clone(&coll_fetch_calls);

        let server = tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let rows_mode_calls = Arc::clone(&rows_mode_calls_srv);
                let coll_fetch_calls = Arc::clone(&coll_fetch_calls_srv);
                tokio::spawn(async move {
                    let mut buf = vec![0u8; 32768];
                    let n = sock.read(&mut buf).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let body = req.split_once("\r\n\r\n").map_or("", |(_, b)| b);
                    let rpc: Value = serde_json::from_str(body).unwrap_or(Value::Null);
                    let method = rpc.get("method").and_then(Value::as_str).unwrap_or("");
                    let id = rpc.get("id").and_then(Value::as_u64);

                    if method == "notifications/initialized" {
                        let _ = sock
                            .write_all(b"HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                            .await;
                        return;
                    }

                    let resp_json = match method {
                        "initialize" => json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "protocolVersion": MCP_PROTOCOL_VERSION,
                                "capabilities": { "tools": {} },
                                "serverInfo": { "name": "mock-view-mcp", "version": "1.0" }
                            }
                        }),
                        "tools/list" => json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "tools": [
                                    { "name": "notion-fetch", "inputSchema": { "type": "object", "properties": { "id": { "type": "string" } } } },
                                    { "name": "notion-query-data-sources", "inputSchema": { "type": "object", "properties": { "data": { "type": "object" } } } }
                                ]
                            }
                        }),
                        "tools/call" => {
                            let tool = rpc["params"]["name"].as_str().unwrap_or("");
                            if tool == "notion-fetch" {
                                let target =
                                    rpc["params"]["arguments"]["id"].as_str().unwrap_or("");
                                if target.starts_with("collection://") {
                                    coll_fetch_calls.fetch_add(1, Ordering::Relaxed);
                                }
                                let text = if target.contains("f08be679") {
                                    json!({
                                        "title": "Business Meeting Notes",
                                        "url": "https://app.notion.com/p/f08be679a9af44e2b805209831ac97c0",
                                        "text": "<database url=\"https://app.notion.com/p/f08be679a9af44e2b805209831ac97c0\"><data-source url=\"collection://de21fe2d-3c32-46f9-b556-705f49044543\" database-url=\"https://app.notion.com/p/f08be679a9af44e2b805209831ac97c0\"/><views><view url=\"view://aa790fc5-c2a2-4d9b-9488-eb011c5c8916\">{\"dataSourceUrl\":\"collection://de21fe2d-3c32-46f9-b556-705f49044543\",\"type\":\"table\"}</view></views></database>"
                                    })
                                    .to_string()
                                } else {
                                    json!({ "title": "Row Page", "text": "<content>Notes</content>" }).to_string()
                                };
                                json!({
                                    "jsonrpc": "2.0",
                                    "id": id,
                                    "result": { "content": [{ "type": "text", "text": text }] }
                                })
                            } else {
                                let data = &rpc["params"]["arguments"]["data"];
                                if data["mode"].as_str() == Some("rows") {
                                    rows_mode_calls.fetch_add(1, Ordering::Relaxed);
                                }
                                let cursor = data.get("start_cursor").and_then(Value::as_str);
                                let sc = if cursor.is_none() {
                                    json!({
                                        "results": [{
                                            "url": "https://app.notion.com/p/11111111111111111111111111111111",
                                            "Name": "Meeting 1"
                                        }],
                                        "has_more": true,
                                        "next_cursor": "cursor-page-2"
                                    })
                                } else {
                                    json!({
                                        "results": [{
                                            "url": "https://app.notion.com/p/22222222222222222222222222222222",
                                            "Name": "Meeting 2"
                                        }],
                                        "has_more": false
                                    })
                                };
                                json!({
                                    "jsonrpc": "2.0",
                                    "id": id,
                                    "result": {
                                        "content": [{ "type": "text", "text": sc.to_string() }],
                                        "structuredContent": sc
                                    }
                                })
                            }
                        }
                        _ => json!({ "jsonrpc": "2.0", "id": id, "result": {} }),
                    };

                    let sse = format!("event: message\ndata: {}\n\n", resp_json);
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nMcp-Session-Id: sess-v\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        sse.len(),
                        sse
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                });
            }
        });

        let tmp = tempfile::tempdir().unwrap();
        let sidebar_path = tmp.path().join("sidebar.json");
        fs::write(
            &sidebar_path,
            r#"{
              "workspace": "uworbital",
              "base_url": "https://app.notion.com/p/uworbital",
              "sections": [{
                "name": "Business",
                "kind": "teamspace",
                "roots": [{ "title": "Business Meeting Notes", "id": "f08be679a9af44e2b805209831ac97c0", "aliases": [] }]
              }]
            }"#,
        )
        .unwrap();

        let out_dir = tmp.path().join("notiondata");
        let cache_file = tmp.path().join("cache.json");

        run_sync(SyncArgs {
            out: out_dir.clone(),
            sidebar_map: Some(sidebar_path),
            mcp_url,
            token: Some("test-token".to_owned()),
            token_file: None,
            concurrency: 2,
            rate_limit: 0,
            skip_db_rows: true,
            refresh_dbs: false,
            max_depth: 4,
            max_pages: None,
            sections: None,
            no_frontmatter: false,
            no_clean: false,
            fresh: true,
            cache_file: Some(cache_file),
            no_browser: true,
            verbose: false,
        })
        .await
        .unwrap();

        server.abort();

        assert_eq!(rows_mode_calls.load(Ordering::Relaxed), 0);
        assert_eq!(coll_fetch_calls.load(Ordering::Relaxed), 0);
        let csv = fs::read_to_string(out_dir.join("Business/Business Meeting Notes.csv")).unwrap();
        assert!(csv.contains("Meeting 1"));
        assert!(csv.contains("Meeting 2"));
    }

    #[test]
    fn formats_progress_bar_duration_and_utf8_truncation() {
        assert_eq!(render_bar(0, 10, 10), "░░░░░░░░░░");
        assert_eq!(render_bar(5, 10, 10), "█████░░░░░");
        assert_eq!(render_bar(10, 10, 10), "██████████");
        assert_eq!(render_bar(0, 0, 4), "████");

        assert_eq!(format_duration_compact(Duration::from_secs(5)), "00:05");
        assert_eq!(format_duration_compact(Duration::from_secs(252)), "04:12");
        assert_eq!(format_duration_compact(Duration::from_secs(3720)), "1h02m");

        assert_eq!(truncate_display("😂 Memes → Jokes", 8), "😂 Memes…");
        assert_eq!(truncate_display("short", 10), "short");

        let prog = SyncProgress::new(Instant::now(), 10, None, true);
        prog.record_cache_hit();
        prog.record_done("Mechanical", "Thermals", 5, true);
        let status = prog.format_status(2, 120, None);
        assert!(status.contains("1/15"));
        assert!(status.contains("cache 1"));
        assert!(status.contains("1 DBs"));
        assert!(status.contains("Mechanical/Thermals"));

        let paused = prog.format_status(2, 90, Some(Duration::from_secs(12)));
        assert!(paused.contains("paused 12s"));
    }

    #[test]
    fn unpacks_multipart_nested_zips_and_preserves_page_zip_assets() {
        let part1 = make_zip_bytes(&[(
            "Export-999/Private & Shared/Business Home 3f28a26d767780c187ffdb38eb3aa1c9.md",
            b"# Business",
        )]);
        let part2 = make_zip_bytes(&[
            (
                "Export-999/Private & Shared/Firmware Home 3d78a26d767780cab871d9a79b216874.md",
                b"# Firmware",
            ),
            (
                "Export-999/Private & Shared/Firmware Home 3d78a26d767780cab871d9a79b216874/release.zip",
                b"PKbinary",
            ),
        ]);
        let outer = make_zip_bytes(&[
            ("ExportBlock-111-Part-1.zip", &part1),
            ("ExportBlock-111-Part-2.zip", &part2),
            ("__MACOSX/._junk", b"junk"),
        ]);

        let tmp = tempfile::NamedTempFile::new().unwrap();
        fs::write(tmp.path(), &outer).unwrap();

        let entries = load_inputs(&[tmp.path().to_path_buf()]).unwrap();
        let paths: Vec<String> = entries.iter().map(|e| e.raw_segments.join("/")).collect();
        assert_eq!(
            paths,
            vec![
                "Private & Shared/Business Home 3f28a26d767780c187ffdb38eb3aa1c9.md",
                "Private & Shared/Firmware Home 3d78a26d767780cab871d9a79b216874.md",
                "Private & Shared/Firmware Home 3d78a26d767780cab871d9a79b216874/release.zip",
            ]
        );
    }

    #[test]
    fn rejects_zip_slip_traversal_and_drive_paths_but_allows_colons_in_titles() {
        for bad_path in [
            "../../evil.txt",
            "C:/evil.txt",
            "C:\\evil.txt",
            "/abs/evil.txt",
        ] {
            let bad = make_zip_bytes(&[(bad_path, b"boom")]);
            let tmp = tempfile::NamedTempFile::new().unwrap();
            fs::write(tmp.path(), &bad).unwrap();

            let err = load_inputs(&[tmp.path().to_path_buf()]).unwrap_err();
            assert!(
                err.to_string().contains("unsafe"),
                "expected error for {bad_path}"
            );
        }

        let ok = make_zip_bytes(&[("A: Planning 3f28a26d767780c187ffdb38eb3aa1c9.md", b"ok")]);
        let tmp = tempfile::NamedTempFile::new().unwrap();
        fs::write(tmp.path(), &ok).unwrap();
        let entries = load_inputs(&[tmp.path().to_path_buf()]).unwrap();
        assert_eq!(entries.len(), 1);
    }

    #[test]
    fn strips_notion_ids_and_all_suffixes() {
        assert_eq!(
            strip_notion_id("Mechanical Home 3d68a26d767780928ff3d78d51e237a1"),
            (
                "Mechanical Home".to_owned(),
                Some("3d68a26d767780928ff3d78d51e237a1".to_owned()),
                false
            )
        );
        assert_eq!(
            strip_notion_id("SW Meeting Minutes 3d78a26d767780a88ac3e760c71eefbf_all"),
            (
                "SW Meeting Minutes".to_owned(),
                Some("3d78a26d767780a88ac3e760c71eefbf".to_owned()),
                true
            )
        );
        assert_eq!(
            strip_notion_id("3d68a26d767780928ff3d78d51e237a1"),
            (
                "Untitled".to_owned(),
                Some("3d68a26d767780928ff3d78d51e237a1".to_owned()),
                false
            )
        );
        assert_eq!(
            strip_notion_id("notes_all"),
            ("notes_all".to_owned(), None, false)
        );
    }

    #[test]
    fn sanitizes_ntfs_forbidden_chars_and_reserved_names() {
        assert_eq!(sanitize_ntfs_segment("1:1 notes"), "1-1 notes");
        assert_eq!(
            sanitize_ntfs_segment("SW/FW/GNC September 22nd"),
            "SW-FW-GNC September 22nd"
        );
        assert_eq!(
            sanitize_ntfs_segment("Sourcing: Ground Station LNA PSU"),
            "Sourcing- Ground Station LNA PSU"
        );
        assert_eq!(sanitize_ntfs_segment("CON"), "_CON");
        assert_eq!(sanitize_ntfs_segment("aux.txt"), "_aux.txt");
    }

    #[test]
    fn maps_sections_disambiguates_collisions_and_prevents_double_nesting() {
        let sidebar = test_sidebar();
        let entries = vec![
            RawEntry {
                raw_segments: vec!["Mechanical Home 3d68a26d767780928ff3d78d51e237a1.md".to_owned()],
                bytes: b"mech".to_vec(),
            },
            RawEntry {
                raw_segments: vec![
                    "Mechanical".to_owned(),
                    "CAD 11111111111111111111111111111111.md".to_owned(),
                ],
                bytes: b"cad".to_vec(),
            },
            RawEntry {
                raw_segments: vec![
                    "Firmware & Software a613c4aaa36449969010cabba2fc329d".to_owned(),
                    "SW Wiki 7616c9e52b92434591d78319b2bf8034.md".to_owned(),
                ],
                bytes: b"wiki1".to_vec(),
            },
            RawEntry {
                raw_segments: vec![
                    "Firmware & Software a613c4aaa36449969010cabba2fc329d".to_owned(),
                    "SW Wiki e5e0d560960040089c5b79b5c5dd2716.md".to_owned(),
                ],
                bytes: b"wiki2".to_vec(),
            },
            RawEntry {
                raw_segments: vec!["1-1 notes 26b8a26d7677809ab172f809271b233d.md".to_owned()],
                bytes: b"priv".to_vec(),
            },
            RawEntry {
                raw_segments: vec!["Orphan Page aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.md".to_owned()],
                bytes: b"other".to_vec(),
            },
        ];

        let plan = plan_layout(entries, Some(&sidebar));
        let out_paths: Vec<&str> = plan.entries.iter().map(|e| e.out_path.as_str()).collect();
        assert_eq!(
            out_paths,
            vec![
                "Private/1-1 notes.md",
                "Shared/Firmware & Software/SW Wiki.md",
                "Shared/Firmware & Software/SW Wiki (e5e0d5).md",
                "Mechanical/CAD.md",
                "Mechanical/Mechanical Home.md",
                "Other/Orphan Page.md",
            ]
        );
        assert_eq!(
            plan.unmapped_roots,
            vec!["Orphan Page (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa)".to_owned()]
        );
    }

    #[test]
    fn rewrites_parenthesized_links_images_and_fragments_while_skipping_code() {
        let mut raw_map = HashMap::new();
        raw_map.insert(
            "Business Home 3f28a26d767780c187ffdb38eb3aa1c9/Sponsorship (Business) 4168a26d7677807d9ec3d6226672c426.md".to_owned(),
            "Business/Business Home/Sponsorship (Business).md".to_owned(),
        );
        raw_map.insert(
            "Business Home 3f28a26d767780c187ffdb38eb3aa1c9/diagram (1).png".to_owned(),
            "Business/Business Home/diagram (1).png".to_owned(),
        );

        let id_map = HashMap::new();
        let md = "\
See [Sponsorship](Business%20Home%203f28a26d767780c187ffdb38eb3aa1c9/Sponsorship%20(Business)%204168a26d7677807d9ec3d6226672c426.md#tiers).
![Logo](Business%20Home%203f28a26d767780c187ffdb38eb3aa1c9/diagram%20(1).png)
Inline `[ignore](Business%20Home%203f28a26d767780c187ffdb38eb3aa1c9/diagram%20(1).png)` and [ext](https://example.com).

```markdown
[code](Business%20Home%203f28a26d767780c187ffdb38eb3aa1c9/Sponsorship%20(Business)%204168a26d7677807d9ec3d6226672c426.md)
```
";

        let (rewritten, count) = rewrite_markdown(
            md,
            "Business Home 3f28a26d767780c187ffdb38eb3aa1c9.md",
            "Business/Business Home.md",
            &raw_map,
            &id_map,
        );

        assert_eq!(count, 2);
        assert!(rewritten
            .contains("[Sponsorship](Business%20Home/Sponsorship%20%28Business%29.md#tiers)"));
        assert!(rewritten.contains("![Logo](Business%20Home/diagram%20%281%29.png)"));
        assert!(rewritten.contains(
            "Inline `[ignore](Business%20Home%203f28a26d767780c187ffdb38eb3aa1c9/diagram%20(1).png)`"
        ));
        assert!(rewritten.contains(
            "[code](Business%20Home%203f28a26d767780c187ffdb38eb3aa1c9/Sponsorship%20(Business)%204168a26d7677807d9ec3d6226672c426.md)"
        ));
        assert!(rewritten.contains("[ext](https://example.com)"));
    }

    #[test]
    fn handles_apostrophes_and_optional_titles_in_link_destinations() {
        let mut raw_map = HashMap::new();
        raw_map.insert(
            "Sai's Workspace (2026) 3578a26d767780f2860eefc870e6191c.md".to_owned(),
            "General/Sai's Workspace (2026).md".to_owned(),
        );
        let md =
            "[Sai](Sai's%20Workspace%20(2026)%203578a26d767780f2860eefc870e6191c.md \"Workspace\")";
        let (out, count) = rewrite_markdown(
            md,
            "UW Orbital Home f55d578556ec41c6b0fe0ab482199aea.md",
            "General/UW Orbital Home.md",
            &raw_map,
            &HashMap::new(),
        );
        assert_eq!(count, 1);
        assert_eq!(
            out,
            "[Sai](Sai%27s%20Workspace%20%282026%29.md \"Workspace\")"
        );
    }

    #[test]
    fn prepends_frontmatter_once_with_escaped_yaml() {
        let out = prepend_frontmatter(
            "\n# Title: \"Hello\"\n",
            "Title: \"Hello\"",
            Some("3f28a26d767780c187ffdb38eb3aa1c9"),
            "https://app.notion.com/p/uworbital",
            "Business",
            "Business/Title- \"Hello\".md",
        );
        assert!(out.starts_with(
            "---\ntitle: \"Title: \\\"Hello\\\"\"\nnotion_id: \"3f28a26d767780c187ffdb38eb3aa1c9\""
        ));
        let again = prepend_frontmatter(
            &out,
            "Title: \"Hello\"",
            None,
            "https://app.notion.com/p/uworbital",
            "Business",
            "Business/Title.md",
        );
        assert_eq!(out, again);
    }

    #[test]
    fn renders_section_order_and_nests_companion_folders() {
        let records = vec![
            ManifestRecord {
                notion_id: Some("111".to_owned()),
                title: "Mechanical Home".to_owned(),
                section: "Mechanical".to_owned(),
                path: "Mechanical/Mechanical Home.md".to_owned(),
                notion_url: None,
                kind: "page",
            },
            ManifestRecord {
                notion_id: Some("222".to_owned()),
                title: "Subpage".to_owned(),
                section: "Mechanical".to_owned(),
                path: "Mechanical/Mechanical Home/Subpage.md".to_owned(),
                notion_url: None,
                kind: "page",
            },
            ManifestRecord {
                notion_id: Some("333".to_owned()),
                title: "Business Home".to_owned(),
                section: "Business".to_owned(),
                path: "Business/Business Home.md".to_owned(),
                notion_url: None,
                kind: "page",
            },
        ];

        let md = build_index_md(
            &records,
            &["Business".to_owned(), "Mechanical".to_owned()],
            "uworbital",
        );
        let biz_pos = md.find("## Business (1)").unwrap();
        let mech_pos = md.find("## Mechanical (2)").unwrap();
        assert!(biz_pos < mech_pos);
        assert!(md.contains("- [Mechanical Home](Mechanical/Mechanical%20Home.md)\n  - [Subpage]"));
    }

    #[test]
    fn end_to_end_pipeline_writes_clean_tree_index_and_manifest() {
        let tmp = tempfile::tempdir().unwrap();
        let zip_path = tmp.path().join("export.zip");
        {
            let file = fs::File::create(&zip_path).unwrap();
            let mut zw = ZipWriter::new(file);
            let opts = SimpleFileOptions::default();

            zw.start_file(
                "Private & Shared/Business Home 3f28a26d767780c187ffdb38eb3aa1c9.md",
                opts,
            )
            .unwrap();
            zw.write_all(
                b"# Business Home\n\nSee [Sponsorship](Business%20Home%203f28a26d767780c187ffdb38eb3aa1c9/Sponsorship%20(Business)%204168a26d7677807d9ec3d6226672c426.md).\n",
            )
            .unwrap();

            zw.start_file(
                "Private & Shared/Business Home 3f28a26d767780c187ffdb38eb3aa1c9/Sponsorship (Business) 4168a26d7677807d9ec3d6226672c426.md",
                opts,
            )
            .unwrap();
            zw.write_all(b"# Sponsorship\n\nDetails here.\n").unwrap();

            zw.start_file(
                "Private & Shared/1:1 notes 26b8a26d7677809ab172f809271b233d.md",
                opts,
            )
            .unwrap();
            zw.write_all(b"# 1:1 Notes\n").unwrap();

            zw.start_file(
                "Private & Shared/SW Meeting Minutes 3d78a26d767780a88ac3e760c71eefbf_all.csv",
                opts,
            )
            .unwrap();
            zw.write_all(b"Name,Date\nNov 28,2026-11-28\n").unwrap();

            zw.finish().unwrap();
        }

        let sidebar_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("sidebar_map.json");
        let sidebar = load_sidebar_map(Some(&sidebar_path)).unwrap();
        let raw = load_inputs(&[zip_path]).unwrap();
        let plan = plan_layout(raw, sidebar.as_ref());
        let base_url = sidebar.as_ref().unwrap().base_url.as_str();
        let section_order: Vec<String> = sidebar
            .as_ref()
            .unwrap()
            .sections
            .iter()
            .map(|s| s.name.clone())
            .collect();

        let out_dir = tmp.path().join("notiondata");
        fs::create_dir_all(&out_dir).unwrap();

        let mut records = Vec::new();
        for entry in plan.entries {
            let prep = prepare_entry(entry, true, base_url, &plan.raw_path_map, &plan.id_to_path);
            let target = out_dir.join(&prep.rel_path);
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(&target, &prep.bytes).unwrap();
            records.push(prep.record);
        }

        let index_md = build_index_md(&records, &section_order, "uworbital");
        let manifest_json = build_manifest_json(&records).unwrap();

        assert!(out_dir.join("Business/Business Home.md").is_file());
        assert!(out_dir
            .join("Business/Business Home/Sponsorship (Business).md")
            .is_file());
        assert!(out_dir.join("Private/1-1 notes.md").is_file());
        assert!(out_dir
            .join("Software/SW Meeting Minutes_all.csv")
            .is_file());

        let home_md = fs::read_to_string(out_dir.join("Business/Business Home.md")).unwrap();
        assert!(home_md.contains("notion_id: \"3f28a26d767780c187ffdb38eb3aa1c9\""));
        assert!(home_md.contains("[Sponsorship](Business%20Home/Sponsorship%20%28Business%29.md)"));
        assert!(index_md.contains("## Business (2)"));
        assert!(manifest_json.contains("\"Business/Business Home.md\""));
    }

    #[test]
    fn handles_mixed_private_and_teamspace_containers_and_cross_section_links() {
        let tmp = tempfile::tempdir().unwrap();
        let zip_path = tmp.path().join("mixed_workspace.zip");
        {
            let file = fs::File::create(&zip_path).unwrap();
            let mut zw = ZipWriter::new(file);
            let opts = SimpleFileOptions::default();

            zw.start_file(
                "Private & Shared/1:1 notes 26b8a26d7677809ab172f809271b233d.md",
                opts,
            )
            .unwrap();
            zw.write_all(
                b"# 1:1 Notes\n\nSee [Business](../Teamspaces/Business/Business%20Home%203f28a26d767780c187ffdb38eb3aa1c9.md).\n",
            )
            .unwrap();

            zw.start_file(
                "Teamspaces/Business/Business Home 3f28a26d767780c187ffdb38eb3aa1c9.md",
                opts,
            )
            .unwrap();
            zw.write_all(b"# Business Home\n").unwrap();

            zw.finish().unwrap();
        }

        let sidebar_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("sidebar_map.json");
        let sidebar = load_sidebar_map(Some(&sidebar_path)).unwrap();
        let raw = load_inputs(&[zip_path]).unwrap();
        let plan = plan_layout(raw, sidebar.as_ref());
        assert!(
            plan.unmapped_roots.is_empty(),
            "unexpected unmapped roots: {:?}",
            plan.unmapped_roots
        );

        let base_url = sidebar.as_ref().unwrap().base_url.as_str();
        let out_dir = tmp.path().join("notiondata");
        fs::create_dir_all(&out_dir).unwrap();

        for entry in plan.entries {
            let prep = prepare_entry(entry, true, base_url, &plan.raw_path_map, &plan.id_to_path);
            let target = out_dir.join(&prep.rel_path);
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(&target, &prep.bytes).unwrap();
        }

        assert!(!out_dir.join("Other").exists());
        assert!(out_dir.join("Business/Business Home.md").is_file());
        let notes = fs::read_to_string(out_dir.join("Private/1-1 notes.md")).unwrap();
        assert!(notes.contains("[Business](../Business/Business%20Home.md)"));
    }
}
