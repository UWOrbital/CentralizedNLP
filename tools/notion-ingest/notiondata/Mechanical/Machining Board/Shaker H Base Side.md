---
title: "Shaker H Base Side"
notion_id: "3b08a26d767780e89829e979d454c163"
notion_url: "https://app.notion.com/p/uworbital/3b08a26d767780e89829e979d454c163"
section: "Mechanical"
path: "Mechanical/Machining Board/Shaker H Base Side.md"
---

Here is the result of "fetch" for the Page with URL https://app.notion.com/p/3b08a26d767780e89829e979d454c163 as of 2026-08-02T18:21:43.046Z:
[<ancestor-path>
<parent-data-source url="collection://0868a26d-7677-834b-8a12-07ae0d0bc4a5" name="Machining Board"/>
<ancestor-2-database url="https://app.notion.com/p/3af8a26d767780ceb769cfaccd5fa12a" title=""/>
</ancestor-path>
<properties>
{"Assembly":"Shaker Table","Author":["user://367d872b-594c-8108-9fa6-0002e669aaad"],"Machine":"CNC Mill","Material":"6061-T6","OnShape Link":"https://cad.onshape.com/documents/7a80619b8a342ca44ca9ed31/w/9ee94de1fd8801da130d60bc/e/d45405622d3cba8793c36813","Part Name":"Shaker H Base Side","Quantity":2,"Status":"Needs Review","url":"https://app.notion.com/p/3b08a26d767780e89829e979d454c163"}
</properties>
<iconMetadata>null</iconMetadata>
<blank-page>This page is blank and has no content.</blank-page>](Shaker%20H%20Base%20Side.md)

<parent-data-source-schema url="collection://0868a26d-7677-834b-8a12-07ae0d0bc4a5">
The SQLite table definition for this page's parent data source. Use these column names and option values to set this page's properties, create sibling pages, or query the data source.
Rows mode can also query it: it takes structured filters and sorts, returns up to 100 rows, and keeps mentions, links, and formatting in property values.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://0868a26d-7677-834b-8a12-07ae0d0bc4a5" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Drawing  " TEXT, -- JSON array of zero or more file IDs, Notion Folder URLs, or <folder> tags copied from fetch output. Folders are stored as native Folder references.
	"EMS Quote" TEXT, -- JSON array of zero or more file IDs, Notion Folder URLs, or <folder> tags copied from fetch output. Folders are stored as native Folder references.
	"OnShape Link" TEXT,
	"Machinist" TEXT, -- JSON array of zero or more user URLs
	"Quantity" FLOAT,
	"Material" TEXT, -- one of ["6061-T6", "AISI 1018", "AISI 4140", "303 SUS", "304 SUS", "Plastic Blend", "PLA"]
	"Assembly" TEXT, -- one of ["Reaction Wheels", "Space Hinges", "Shaker Table"]
	"STEP File" TEXT, -- JSON array of zero or more file IDs, Notion Folder URLs, or <folder> tags copied from fetch output. Folders are stored as native Folder references.
	"Machine" TEXT, -- one of ["Lathe", "Mill", "CNC Mill", "Waterjet", "3D Printer"]
	"Author" TEXT, -- JSON array of zero or more user URLs
	"Status" TEXT, -- one of ["Needs Review", "EMS Machining", "EMS Quoting", "Machining", "Ready to Machine", "Stock Ordered", "Reviewed", "Done!!"] Default: "Needs Review".
	"Part Name" TEXT
)
</sqlite-table>
</parent-data-source-schema>