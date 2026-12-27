# CentralizedNLP — Engineering Handoff

**Updated:** 2026-12-26 23:44 EST  
**Repo:** `/mnt/f/CentralizedNLP` (branch `main`, HEAD `2011b0a`, all work below currently untracked/uncommitted)  
**Primary Goal:** Mirror the **UW Orbital** Notion workspace (`https://app.notion.com/p/uworbital`) into `/mnt/f/CentralizedNLP/notiondata/` preserving the exact Notion sidebar hierarchy (all Teamspaces + `Shared` + `Private`), producing clean `.md`/`.csv` files with minimal YAML frontmatter, `INDEX.md`, and `manifest.json` for downstream LLM/RAG usage.

---

## 1. Executive Summary & Current Status

A single-file Rust CLI (`tools/notion-ingest/notionextract.rs`, 5,003 lines) has been built, tested, and compiled into `/mnt/f/CentralizedNLP/tools/notion-ingest/notionextract` (8.4 MB release binary).

- **Why Notion Hosted MCP instead of export or browser scraping:**
  - The user is a workspace member (not Workspace Owner), so Notion's Workspace Export button is unavailable.
  - Rendering ~1,300 React pages in Chrome / headless emulation takes ~2–4 s/page (45–80+ min), consumes GBs of RAM, misses collapsed toggles and virtualized rows, and still hits Notion web/Cloudflare rate limits. Extracting `token_v2` cookies to hit undocumented `/api/v3` endpoints is unsanctioned and brittle.
  - Direct sync via **Notion Hosted MCP** (`https://mcp.notion.com/mcp`, OAuth 2.1 + PKCE) is fast, structured, and verified live (66 MCP tools exposed).
- **Latest milestone (completed & verified):**
  - Fixed rate-limit bursts and truncated database pagination by adding a global `RatePacer` (default `170` req/min across 10 workers, under Notion Plus/Standard's 180 req/min cap), shared cooldown across all workers on HTTP `429` or MCP `isError` / JSON-RPC rate-limit errors, atomic incremental cache checkpoints every 25 pages, complete-only DB pagination caching, and a `--skip-db-rows` fast mode.
  - Verified with `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, **17/17 passing tests**, and release rebuild.
- **What has NOT been run yet:**
  - The final clean sync into `/mnt/f/CentralizedNLP/notiondata/` using the rebuilt binary.
  - An earlier unpaced run was executed from inside `tools/notion-ingest/`, leaving a partial output at `tools/notion-ingest/notiondata/` (147 pages + 21 CSVs / 1,147 rows) and populating `~/.cache/notionextract/mcp_cache.json` (169 fetches + 22 data sources, including 3 databases truncated at 100 rows before the fix).

---

## 2. Hard Constraints & User Preferences

Respect all of the following in future sessions:

1. **Single Rust source file:** Keep all Rust code inside `/mnt/f/CentralizedNLP/tools/notion-ingest/notionextract.rs` (configured via `[[bin]] path = "notionextract.rs"` in `Cargo.toml`).
2. **Local binary only — do NOT touch `~/.bashrc` or `$PATH`:** Do not add shell aliases, exports, or symlinks in `~/.local/bin`. The user runs the compiled binary directly via `./tools/notion-ingest/notionextract`.
3. **Include all sections including `Private`:** `notiondata/` must mirror every active UW Orbital Teamspace plus `Shared` and `Private`. *(Flag before any `git push` to a public/shared remote so the user decides whether `Private/` should stay local/gitignored.)*
4. **Output format:** Clean `.md` and `.csv` files preserving the exact Notion sidebar hierarchy, minimal YAML frontmatter (`title`, `notion_id`, `notion_url`, `section`, `path`), plus top-level `INDEX.md` and `manifest.json`.
5. **Fast builds on WSL2:** `/mnt/f` is NTFS (`drvfs`). Always build with `CARGO_TARGET_DIR="$HOME/.cache/notion-ingest-target"` on Linux ext4 (incremental release rebuilds take ~6s instead of churning 9P).
6. **Do not commit to git unless explicitly asked.** Keep `**/target/` and `tools/notion-ingest/notionextract` gitignored.
7. **Compliance:** Never bypass access controls/rate limits/CAPTCHAs or extract browser session cookies (`token_v2`) to hit undocumented endpoints.

---

## 3. Repository & External State Inventory

### Repo Files (`/mnt/f/CentralizedNLP`)
All files below except `README.md` are currently untracked (`git status -sb` -> `?? .gitignore`, `?? tools/`):

| Path | Purpose | Status |
| :--- | :--- | :--- |
| `.gitignore` | Ignores `**/target/`, `tools/notion-ingest/notionextract`, `*.zip`, `.DS_Store`, `Thumbs.db` | Ready |
| `README.md` | Existing 2-line repo description (committed in `2011b0a`) | Untouched |
| `tools/notion-ingest/Cargo.toml` | Rust 2021 package (`notionextract` v0.1.0), single-file binary target | Ready |
| `tools/notion-ingest/Cargo.lock` | Locked dependency graph | Ready |
| `tools/notion-ingest/notionextract.rs` | Complete 5,003-line CLI + 17 unit/integration tests | Built & verified |
| `tools/notion-ingest/sidebar_map.json` | Captured UW Orbital sidebar hierarchy (64 depth-0 root IDs across 9 active sections + 3 empty closed teamspaces) | Complete |
| `tools/notion-ingest/notionextract` | Compiled release binary (8.4 MB, gitignored) | Up to date |
| `tools/notion-ingest/notiondata/` | **Stale output** from earlier unpaced run from wrong CWD (147 pages, 21 CSVs, 1,147 rows) | **Delete before final sync** |
| `notiondata/` | Target synced Notion mirror at repo root | **Not yet created** |

### External Machine State (WSL2 `/home/ayan`)

| Path | Contents & Notes |
| :--- | :--- |
| `/home/ayan/.config/notionextract/oauth.json` (`0600`) | Active Notion Hosted MCP OAuth 2.1 token (DCR client + bearer/refresh token). Already authenticated. |
| `/home/ayan/.cache/notionextract/mcp_cache.json` (1.5 MB) | **169 cached page/DB fetches** + **22 cached data sources**. Reusable across syncs. **Caveat:** 3 `data_sources` keys were cached at exactly 100 rows after hitting 429 on page 2 during the earlier unpaced run (see Section 7 for the exact keys and one-line cleanup). |
| `/home/ayan/.cache/notion-ingest-target/` | Cargo build artifact cache on Linux ext4. |
| `/home/ayan/.gemini/config/mcp_config.json` (`0600`) | Configured `chrome-devtools` stdio MCP connected to Windows Chrome (`127.0.0.1:9222`). |

---

## 4. Architecture of `notionextract.rs`

File: `/mnt/f/CentralizedNLP/tools/notion-ingest/notionextract.rs` (5,003 lines)

### Subcommands
- `notionextract auth [--mcp-url ...] [--token-file ...] [--force] [--no-browser]`  
  Runs OAuth 2.1 + PKCE (`S256`) with Dynamic Client Registration against `https://mcp.notion.com/.well-known/oauth-authorization-server` and stores `0600` credentials at `~/.config/notionextract/oauth.json`.
- `notionextract tools [--schemas]`  
  Connects to Notion MCP and lists exposed tools (verified 66 tools live).
- `notionextract sync [OPTIONS]`  
  Crawls from `sidebar_map.json` roots via Streamable HTTP MCP into `--out` (default `notiondata`). Key flags:
  - `--concurrency <N>` (default `10`) — concurrent async workers
  - `--rate-limit <RPM>` (default `170`) — global requests/min cap across all workers (`0` = unthrottled)
  - `--skip-db-rows` — writes all Wiki/Doc/Home `.md` pages + complete `.csv` database tables (every row & column), skipping fetching individual database row `.md` bodies
  - `--max-depth <N>` (default `8`), `--max-pages <N>`, `--sections <CSV>`
  - `--fresh` — ignore local `~/.cache/notionextract/mcp_cache.json`
  - `--no-frontmatter`, `--no-clean`, `--cache-file <PATH>`, `--token <BEARER>` / `NOTION_MCP_TOKEN`
- `notionextract ingest [OPTIONS] <INPUTS>...`  
  Preserved legacy/fallback pipeline for normalizing Notion Markdown & CSV `.zip` exports (including multi-part nested ZIPs) or extracted folders into `notiondata/`.

### Key Code Landmarks (`notionextract.rs`)
- **Lines 83–239:** Clap CLI structs (`Cli`, `Commands`, `AuthArgs`, `ToolsArgs`, `SyncArgs`, `IngestArgs`).
- **Lines 414–515:** `McpCache`, `RatePacer` (token bucket + shared `cooldown_until` gate), and `McpClient`.
- **Lines 526–1130:** OAuth 2.1 + PKCE, DCR, token refresh, and callback listeners (`start_wsl_windows_callback` uses one-shot hidden `powershell.exe` `TcpListener` on WSL + parallel stdin paste fallback `read_pasted_callback`).
- **Lines 1133–1495:** Streamable HTTP MCP transport (`application/json` + `text/event-stream` SSE parsing, `Mcp-Session-Id` header tracking, `is_rate_limit_message`, adaptive backoff up to `MAX_HTTP_RETRIES = 12`).
- **Lines 1538–2054:** `run_sync` async BFS work queue, `fetch_node_with_children` (handles `collection://` fallback and filters child `<database>` `data-source-url`s out of parent pages so CSVs nest under the child DB), `fetch_cached_text`, `query_data_source_rows` (exact live schema `"data": {"mode": "rows", "data_source_url": ..., "limit": 100}` + `start_cursor`/`next_cursor` pagination; caches only complete non-truncated results), and atomic cache saves every 25 pages (`save_mcp_cache` via `.tmp` + rename).
- **Lines 2055–2718:** Notion MCP XML/Markdown tag parsing (`<page>`, `<database>`, `data-source-url`), CSV rendering, Notion URL/UUID normalization, and `write_synced_docs` + link rewriting (`rewrite_mcp_markdown` / `rewrite_mcp_prose`).
- **Lines 2719–4226:** ZIP/folder `ingest` pipeline, `sidebar_map.json` loader, NTFS filename sanitization, layout planner (handles mixed `Private & Shared/` + `Teamspaces/` containers without double-nesting), YAML frontmatter, `INDEX.md`, and `manifest.json`.
- **Lines 4227–5003:** `mod tests` — **17 tests** (PKCE RFC 7636 test vector, OAuth callback extraction/state validation, rate-limit detection + shared `RatePacer` cooldown, Streamable HTTP JSON/SSE parsing, Notion tag parsing + link rewriting, full end-to-end `sync` against a mock Streamable HTTP MCP server, plus 11 `ingest` tests covering nested ZIPs, Zip-Slip protection, NTFS sanitization, collision disambiguation, link rewriting, frontmatter, and layout).

### Sidebar Map (`tools/notion-ingest/sidebar_map.json`)
Captured directly from the user's live UW Orbital Chrome sidebar (64 depth-0 roots):
- **Teamspaces (active):** `Business` (7), `Mechanical` (16), `Electrical` (8), `Firmware` (6), `Software` (7), `GNC` (9), `General` (5)
- **Teamspaces (closed/empty placeholders):** `Archive` (0), `DDRAM` (0), `Combustion Dynamics Lab` (0)
- **Non-teamspace sections:** `Shared` (3), `Private` (3)

---

## 5. Platform & Environment Gotchas (Already Solved)

1. **WSL2 Mirrored Networking (`ERR_CONNECTION_TIMED_OUT` on `127.0.0.1`):**
   - `/mnt/c/Users/ayann/.wslconfig` has `networkingMode=mirrored` and `hostAddressLoopback=true`.
   - Outbound WSL2 -> Windows `127.0.0.1:9222` works, **but** inbound `127.0.0.1` ports bound inside WSL2 route over `dev loopback0` and time out even from WSL2 itself.
   - **Fixes in place:**
     - `notionextract auth` spawns a Windows-side one-shot `powershell.exe` `TcpListener` on `127.0.0.1:0` (with stdin paste fallback).
     - Unit test mock server binds to IPv6 `[::1]:0` (stays on Linux `lo`) with fallback to `127.0.0.1:0`.
2. **WSL Terminal Staircase (`ONLCR` Corruption) After `auth`:**
   - Caused when `powershell.exe` inherited the WSL PTY `stdin`.
   - **Fix in place:** `powershell.exe` is launched with `-NonInteractive -WindowStyle Hidden` and `.stdin(Stdio::null())` (and browser launch nulls stdin/stdout/stderr). If an old terminal is still garbled, run `stty sane`.
3. **Chrome DevTools MCP (`~/.gemini/config/mcp_config.json`):**
   - System `/usr/bin/node` is `v18.19.1` (too old for `chrome-devtools-mcp` requiring `>=20.19`). Config pins `/home/ayan/.nvm/versions/node/v22.22.3/bin/npx` and prepends nvm `bin` to `env.PATH`.
   - `puppeteer.setFollowSymlinks(false)` breaks `~/.config/google-chrome` symlinks; config passes `--autoConnect --userDataDir "/mnt/c/Users/ayann/AppData/Local/Google/Chrome/User Data"` directly.
   - Requires Windows Chrome remote debugging enabled via `chrome://inspect/#remote-debugging` (`127.0.0.1:9222`). (Currently not needed for `notionextract sync`, only if re-inspecting the Notion sidebar in Chrome.)
4. **Notion MCP Live Tool Quirks:**
   - `notion-query-data-sources` expects `"data": {"mode": "rows", "data_source_url": "collection://...", "limit": 100}` (and optional `"start_cursor"`).
   - Rate limits arrive as either HTTP `429` (with optional `Retry-After`) OR HTTP `200` with MCP `isError: true` / JSON-RPC error containing rate-limit text — both now trigger `RatePacer::trigger_cooldown`.

---

## 6. Build & Verification Runbook

Always run from `/mnt/f/CentralizedNLP/tools/notion-ingest` with `CARGO_TARGET_DIR` on ext4:

```bash
cd /mnt/f/CentralizedNLP/tools/notion-ingest && \
CARGO_TARGET_DIR="$HOME/.cache/notion-ingest-target" cargo fmt --check && \
CARGO_TARGET_DIR="$HOME/.cache/notion-ingest-target" cargo clippy --all-targets -- -D warnings && \
CARGO_TARGET_DIR="$HOME/.cache/notion-ingest-target" cargo test && \
CARGO_TARGET_DIR="$HOME/.cache/notion-ingest-target" cargo build --release && \
cp "$HOME/.cache/notion-ingest-target/release/notionextract" ./notionextract && \
chmod +x ./notionextract
```

Last verified result: `cargo fmt --check` clean, `cargo clippy` 0 warnings, **17 passed / 0 failed**, release build 6.22s.

---

## 7. Immediate Next Steps (Execute From Repo Root)

### Step 1: Remove the stale `tools/notion-ingest/notiondata/` directory
```bash
rm -rf /mnt/f/CentralizedNLP/tools/notion-ingest/notiondata
```

### Step 2: Evict the 3 truncated 100-row database entries from cache (recommended)
During the earlier unpaced run, 3 large databases hit 429 on page 2 and were cached at 100 rows:
- `collection://de21fe2d-3c32-46f9-b556-705f49044543` — `Business / Business Meeting Notes`
- `collection://fafb91d5-3c80-4add-b527-03a170659764` — `Mechanical / Meeting Minutes CSDC-6`
- `collection://51c545d9-bbf0-4848-b12d-73187a9a89f8` — `Electrical / Electrical Team Meeting Minutes`

Drop just those 3 keys while keeping the 169 cached page fetches and 19 complete data sources:
```bash
python3 - <<'EOF'
import json
p = "/home/ayan/.cache/notionextract/mcp_cache.json"
with open(p) as f:
    c = json.load(f)
for k in [
    "collection://de21fe2d-3c32-46f9-b556-705f49044543",
    "collection://fafb91d5-3c80-4add-b527-03a170659764",
    "collection://51c545d9-bbf0-4848-b12d-73187a9a89f8",
]:
    c.get("data_sources", {}).pop(k, None)
with open(p + ".tmp", "w") as f:
    json.dump(c, f)
import os
os.replace(p + ".tmp", p)
print("Remaining:", len(c["fetches"]), "fetches,", len(c["data_sources"]), "data_sources")
EOF
```
*(Alternatively, pass `--fresh` to re-fetch everything from scratch.)*

### Step 3: Run the sync into `/mnt/f/CentralizedNLP/notiondata/`
Choose one of the two modes (must run from `/mnt/f/CentralizedNLP` so `--out notiondata` writes to repo root):

- **Option A — Fast mode (~15 seconds):** All Wiki/Doc/Home `.md` pages + all 21 database `.csv` files (complete rows & columns), skipping the ~1,150+ individual database row `.md` bodies:
  ```bash
  cd /mnt/f/CentralizedNLP && ./tools/notion-ingest/notionextract sync --skip-db-rows
  ```
- **Option B — Full mode (~6–7 minutes once, resumable):** Everything in Option A **plus** every individual database row page body (~1,300+ total pages), paced at 170 req/min with shared cooldown and cache checkpoints every 25 pages:
  ```bash
  cd /mnt/f/CentralizedNLP && ./tools/notion-ingest/notionextract sync
  ```

### Step 4: Verify synced output
```bash
ls -la /mnt/f/CentralizedNLP/notiondata && \
head -n 40 /mnt/f/CentralizedNLP/notiondata/INDEX.md && \
python3 -c '
import json
d = json.load(open("/mnt/f/CentralizedNLP/notiondata/manifest.json"))
from collections import Counter
print("Total records:", len(d))
print("By kind:", dict(Counter(r["kind"] for r in d)))
print("By section:", dict(Counter(r["section"] for r in d)))
'
```

---

## 8. Open Decisions & Future Work

1. **Privacy before pushing `notiondata/` to git:** `notiondata/Private/` contains the user's personal Notion pages (`1:1 notes`, `Scratchpad`, `Getting Started on Mobile`), and other sections contain internal UW Orbital data (finances, sponsorships, meeting notes). Confirm with the user whether `notiondata/` (or `notiondata/Private/`) should be committed, kept local, or pushed to a private repo before running `git add` / `git commit` / `git push`.
2. **Refreshing `sidebar_map.json`:** If UW Orbital adds/removes top-level sidebar pages or opens new Teamspaces, update `tools/notion-ingest/sidebar_map.json` (either manually or by inspecting Notion via `chrome-devtools` MCP).
3. **Incremental / faster re-syncs:** Subsequent runs reuse `~/.cache/notionextract/mcp_cache.json`. To pick up edited Notion pages later, run `sync --fresh` (or `--sections <Section> --fresh` to refresh a single Teamspace like `Software` or `Firmware`).
4. **Downstream LLM/RAG pipeline (next project phase):** Once `notiondata/` is populated, build the indexing/retrieval layer described in `README.md` (e.g., chunking `.md` + `.csv` using `manifest.json` metadata and `notion_url` citations).
