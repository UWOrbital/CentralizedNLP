---
title: "Mechanical Inventory"
notion_id: "ab6a45c2bc57408a828d7c0ca03f7d5e"
notion_url: "https://app.notion.com/p/uworbital/ab6a45c2bc57408a828d7c0ca03f7d5e"
section: "Mechanical"
path: "Mechanical/Mechanical Inventory.md"
---

[The title of this Database is: Mechanical Inventory
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://f3cec69c-04f4-48cc-8c3e-f41d88990c48" database-url="https://app.notion.com/p/ab6a45c2bc57408a828d7c0ca03f7d5e">
The title of this Data Source is: Mechanical Inventory
The description of this Data Source is: This is the inventory of the items in the E5 2006 electronics room. Click on the Item page to see pictures and extra info<br /><br />Specification Standard if applicable: \<Part # or ID from vendor> \<Batch Quantity> \<Other>

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"icon":"📦","name":"Mechanical Inventory","schema":{"Data sheet":{"name":"Data sheet","type":"url"},"Item":{"name":"Item","type":"title"},"Item Type":{"name":"Item Type","options":[{"color":"green","name":"Fastener"},{"color":"yellow","name":"Tool"},{"color":"orange","name":"Raw Material"},{"color":"brown","name":"Special Hardware"},{"color":"blue","name":"PPE"}],"type":"multi_select"},"Last Edited":{"name":"Last Edited","type":"last_edited_time"},"Last Edited By":{"name":"Last Edited By","type":"last_edited_by"},"Last Verified":{"name":"Last Verified","querySqlColumns":{"columns":[{"name":"date:Last Verified:start","sqlType":"TEXT"},{"name":"date:Last Verified:end","sqlType":"TEXT"},{"name":"date:Last Verified:is_datetime","sqlType":"INTEGER"}],"usage":"For connections.notion.querySql. Main schema name not queryable."},"type":"date"},"Logged by":{"name":"Logged by","type":"created_by"},"Part Name":{"name":"Part Name","type":"text"},"Purchase Site":{"name":"Purchase Site","type":"url"},"Quantity":{"name":"Quantity","type":"text"},"Specification":{"name":"Specification","type":"text"},"Supplier":{"name":"Supplier","type":"text"}},"url":"collection://f3cec69c-04f4-48cc-8c3e-f41d88990c48"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://f3cec69c-04f4-48cc-8c3e-f41d88990c48" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Specification" TEXT,
	"Purchase Site" TEXT,
	"Logged by" TEXT,
	"Item Type" TEXT, -- JSON array with zero or more of ["Fastener", "Tool", "Raw Material", "Special Hardware", "PPE"]
	"Last Edited" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was last edited.
	"Supplier" TEXT,
	"Quantity" TEXT,
	"Part Name" TEXT,
	"Data sheet" TEXT,
	"Last Edited By" TEXT,
	"date:Last Verified:start" TEXT, -- ISO-8601 date or datetime string. Use the expanded property (date:<column_name>:start) to set this value.
	"date:Last Verified:end" TEXT, -- ISO-8601 date or datetime string, can be empty. Must be NULL if the date is a single date, and must be present if the date is a range. Use the expanded property (date:<column_name>:end) to set this value.
	"date:Last Verified:is_datetime" INTEGER, -- 1 if the date is a datetime, 0 if it is a date, NULL defaults to 0. Use the expanded property (date:<column_name>:is_datetime) to set this value.
	"Item" TEXT
)
</sqlite-table>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://18a2d5a1-3b0e-4ff0-a309-dbddc8222546">
{"columnWidths":{"Item":315,"Item Type":145,"Last Verified":155,"Part Name":200,"Quantity":100,"Supplier":171},"dataSourceUrl":"collection://f3cec69c-04f4-48cc-8c3e-f41d88990c48","displayProperties":["Quantity","Item","Part Name","Item Type","Last Verified","Supplier"],"name":"Summary View","sorts":[{"direction":"ascending","property":"Last Verified"}],"type":"table"}
</view>
<view url="view://22d7bd2f-018d-4d32-8dea-39a1c500588c">
{"columnWidths":{"Item":545,"Item Type":200,"Last Verified":200,"Logged by":200,"Part Name":200,"Purchase Site":200,"Quantity":101,"Specification":260,"Supplier":200},"dataSourceUrl":"collection://f3cec69c-04f4-48cc-8c3e-f41d88990c48","displayProperties":["Quantity","Item","Part Name","Specification","Item Type","Last Verified","Logged by","Supplier","Purchase Site"],"name":"Detailed View","type":"table"}
</view>
</views>](Mechanical%20Inventory.md)