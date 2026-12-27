---
title: "Machining Board"
notion_id: "3af8a26d767780ceb769cfaccd5fa12a"
notion_url: "https://app.notion.com/p/uworbital/3af8a26d767780ceb769cfaccd5fa12a"
section: "Mechanical"
path: "Mechanical/Machining Board.md"
---

[The title of this Database is: Machining Board
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://0868a26d-7677-834b-8a12-07ae0d0bc4a5" database-url="https://app.notion.com/p/3af8a26d767780ceb769cfaccd5fa12a">
The title of this Data Source is: Machining Board

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"default_page_template":"https://app.notion.com/p/3af8a26d76778023a7f6e5d905a743d1","icon":"🔩","name":"Machining Board","schema":{"Assembly":{"name":"Assembly","options":[{"color":"green","name":"Reaction Wheels"},{"color":"purple","name":"Space Hinges"},{"color":"blue","name":"Shaker Table"}],"type":"select"},"Author":{"description":"Whoever designed the part.","name":"Author","type":"person"},"Drawing  ":{"description":"Directly drag the drawing file into this box so it is accessible for the machinist. If this part was ordered through EMS, ensure this drawing is the same one sent to them.","name":"Drawing  ","type":"file"},"EMS Quote":{"description":"If quoted from EMS, drag the pdf file directly into this box.","name":"EMS Quote","type":"file"},"Machine":{"name":"Machine","options":[{"color":"yellow","name":"Lathe"},{"color":"brown","name":"Mill"},{"color":"purple","name":"CNC Mill"},{"color":"blue","name":"Waterjet"},{"color":"gray","name":"3D Printer"}],"type":"select"},"Machinist":{"description":"The machinist assigned (or self-assigned) to oversee the machining of this part.","name":"Machinist","type":"person"},"Material":{"name":"Material","options":[{"color":"green","name":"6061-T6"},{"color":"blue","name":"AISI 1018"},{"color":"purple","name":"AISI 4140"},{"color":"red","name":"303 SUS"},{"color":"orange","name":"304 SUS"},{"color":"default","name":"Plastic Blend"},{"color":"gray","name":"PLA"}],"type":"select"},"OnShape Link":{"description":"Paste the link to the OnShape file where this part lives.","name":"OnShape Link","type":"url"},"Part Name":{"description":"Input the part name exactly as seen on OnShape / Solidworks","name":"Part Name","type":"title"},"Quantity":{"name":"Quantity","type":"number"},"STEP File":{"description":"Directly drag the STEP file into this box so it is accessible for the machinist. If this part was ordered through EMS, ensure this STEP is the same one sent to them.","name":"STEP File","type":"file"},"Status":{"defaultOption":"Needs Review","groups":{"complete":[{"color":"green","name":"Done!!"}],"in_progress":[{"color":"blue","name":"EMS Machining"},{"color":"purple","name":"EMS Quoting"},{"color":"blue","name":"Machining"},{"color":"purple","name":"Ready to Machine"},{"color":"brown","name":"Stock Ordered"},{"color":"orange","name":"Reviewed"}],"to_do":[{"color":"red","name":"Needs Review"}]},"name":"Status","type":"status"}},"url":"collection://0868a26d-7677-834b-8a12-07ae0d0bc4a5"}
</data-source-state>

Here is the SQLite table definition for this data source.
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

<templates>
<template id="3af8a26d-7677-8023-a7f6-e5d905a743d1" name="New page" default="true"/>
</templates>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://c028a26d-7677-82da-935f-088e55911ed9">
{"columnWidths":{"Assembly":143,"Author":112,"Drawing  ":112,"EMS Quote":132,"Machine":100,"Machinist":121,"Material":100,"OnShape Link":151,"Part Name":219,"Quantity":100,"STEP File":204,"Status":162},"dataSourceUrl":"collection://0868a26d-7677-834b-8a12-07ae0d0bc4a5","defaultPageTemplate":"https://app.notion.com/p/3af8a26d76778023a7f6e5d905a743d1","displayProperties":["Part Name","Status","OnShape Link","Assembly","Material","Quantity","Machine","Author","STEP File","Drawing  ","Machinist","EMS Quote"],"name":"Board view","type":"table"}
</view>
</views>](Machining%20Board.md)