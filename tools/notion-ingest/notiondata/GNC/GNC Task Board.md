---
title: "GNC Task Board"
notion_id: "5b0633d235b04ad39521eb8a3740bf81"
notion_url: "https://app.notion.com/p/uworbital/5b0633d235b04ad39521eb8a3740bf81"
section: "GNC"
path: "GNC/GNC Task Board.md"
---

[The title of this Database is: GNC Task Board
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://15656f8c-6c18-477f-ab91-f63621e55c81" database-url="https://app.notion.com/p/5b0633d235b04ad39521eb8a3740bf81">
The title of this Data Source is: GNC Task Board
The description of this Data Source is: Single source of truth for GNC work.

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"icon":"🤹🏽‍♂️","name":"GNC Task Board","schema":{"Area":{"name":"Area","options":[{"color":"blue","name":"Requirements"},{"color":"green","name":"Sensors"},{"color":"orange","name":"Actuators"},{"color":"purple","name":"Estimation"},{"color":"pink","name":"Control"},{"color":"red","name":"Modes & FDIR"},{"color":"brown","name":"Orbit"},{"color":"yellow","name":"Simulation"},{"color":"gray","name":"Flight Software"},{"color":"green","name":"Testing & HITL"},{"color":"orange","name":"Hardware"},{"color":"default","name":"Docs & Process"}],"type":"select"},"Assignee":{"name":"Assignee","type":"person"},"Due":{"name":"Due","querySqlColumns":{"columns":[{"name":"date:Due:start","sqlType":"TEXT"},{"name":"date:Due:end","sqlType":"TEXT"},{"name":"date:Due:is_datetime","sqlType":"INTEGER"}],"usage":"For connections.notion.querySql. Main schema name not queryable."},"type":"date"},"Last Edited":{"name":"Last Edited","type":"last_edited_time"},"Priority":{"name":"Priority","options":[{"color":"red","name":"P0 Critical"},{"color":"orange","name":"P1 High"},{"color":"yellow","name":"P2 Medium"},{"color":"gray","name":"P3 Low"}],"type":"select"},"Status":{"name":"Status","options":[{"color":"gray","name":"Backlog"},{"color":"blue","name":"To Do"},{"color":"yellow","name":"In Progress"},{"color":"purple","name":"In Review"},{"color":"red","name":"Blocked"},{"color":"green","name":"Done"}],"type":"select"},"Task":{"name":"Task","type":"title"},"Type":{"name":"Type","options":[{"color":"blue","name":"Design"},{"color":"purple","name":"Research"},{"color":"green","name":"Implementation"},{"color":"orange","name":"Test"},{"color":"gray","name":"Documentation"},{"color":"red","name":"Bug"},{"color":"brown","name":"Admin"}],"type":"select"},"userDefined:ID":{"name":"ID","type":"auto_increment_id"}},"url":"collection://15656f8c-6c18-477f-ab91-f63621e55c81"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://15656f8c-6c18-477f-ab91-f63621e55c81" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Area" TEXT, -- one of ["Requirements", "Sensors", "Actuators", "Estimation", "Control", "Modes & FDIR", "Orbit", "Simulation", "Flight Software", "Testing & HITL", "Hardware", "Docs & Process"]
	"date:Due:start" TEXT, -- ISO-8601 date or datetime string. Use the expanded property (date:<column_name>:start) to set this value.
	"date:Due:end" TEXT, -- ISO-8601 date or datetime string, can be empty. Must be NULL if the date is a single date, and must be present if the date is a range. Use the expanded property (date:<column_name>:end) to set this value.
	"date:Due:is_datetime" INTEGER, -- 1 if the date is a datetime, 0 if it is a date, NULL defaults to 0. Use the expanded property (date:<column_name>:is_datetime) to set this value.
	"Status" TEXT, -- one of ["Backlog", "To Do", "In Progress", "In Review", "Blocked", "Done"]
	"userDefined:ID" INTEGER,
	"Priority" TEXT, -- one of ["P0 Critical", "P1 High", "P2 Medium", "P3 Low"]
	"Assignee" TEXT, -- JSON array of zero or more user URLs
	"Last Edited" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was last edited.
	"Type" TEXT, -- one of ["Design", "Research", "Implementation", "Test", "Documentation", "Bug", "Admin"]
	"Task" TEXT
)
</sqlite-table>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://d3e5e113-29bc-4425-8bc1-228d2d1bdc3d">
{"columnWidths":{"Area":200,"Assignee":200,"Due":200,"Priority":200,"Status":200,"Task":364,"Type":200,"userDefined:ID":96},"dataSourceUrl":"collection://15656f8c-6c18-477f-ab91-f63621e55c81","displayProperties":["userDefined:ID","Task","Area","Type","Priority","Status","Assignee","Due"],"name":"🗂️ All Tasks","simpleFilters":[{"filter":{"operator":"enum_is","property":"Priority","propertyType":"select","type":"property","value":{"type":"exact"}},"id":"ed615577-5c1a-440c-a467-a52381525759"}],"sorts":[{"direction":"ascending","property":"Priority"}],"type":"table"}
</view>
<view url="view://3ea8a26d-7677-81b2-8f63-000c8974e441">
{"columnWidths":{"Assignee":200,"Last Edited":200,"Priority":200,"Status":200,"Task":280,"Type":200,"userDefined:ID":70},"dataSourceUrl":"collection://15656f8c-6c18-477f-ab91-f63621e55c81","displayProperties":["userDefined:ID","Task","Type","Priority","Status","Assignee","Last Edited"],"groupBy":{"hideEmptyGroups":true,"property":"Area","propertyType":"select","sort":{"type":"manual"}},"name":"🧩 By Area","sorts":[{"direction":"ascending","property":"Priority"}],"type":"table"}
</view>
<view url="view://3ea8a26d-7677-81a7-b61e-000cbafcf6db">
{"cardLayoutMode":"default","dataSourceUrl":"collection://15656f8c-6c18-477f-ab91-f63621e55c81","displayProperties":["Task","userDefined:ID","Priority","Area","Assignee","Due"],"fullWidthProperties":[],"groupBy":{"groupOrder":["Backlog","To Do","In Progress","Done"],"hideEmptyGroups":true,"property":"Status","propertyType":"select","sort":{"type":"manual"}},"name":"📋 Board","simpleFilters":[{"filter":{"operator":"person_contains","property":"Assignee","propertyType":"person","type":"property","value":{"type":"exact"}},"id":"b4be8b26-01b7-40da-af53-3446a93052d6"},{"filter":{"operator":"enum_is","property":"Area","propertyType":"select","type":"property","value":{"type":"exact"}},"id":"e2abf63c-9435-4731-b135-e6a51e3375b9"},{"filter":{"operator":"enum_is","property":"Priority","propertyType":"select","type":"property","value":{"type":"exact"}},"id":"376025a2-f568-40d8-ad00-f01949266271"}],"sorts":[{"direction":"ascending","property":"Priority"}],"type":"board"}
</view>
<view url="view://3ea8a26d-7677-81a9-aace-000cdbbbce0f">
{"chartConfig":{"dataConfig":{"aggregationConfig":{"aggregation":{"aggregator":"count"},"seriesFormat":{"displayType":"column"}},"groupBy":{"hideEmptyGroups":false,"property":"Status","propertyType":"select","sort":{"type":"manual"}},"type":"groups_reducer"},"type":"column"},"dataSourceUrl":"collection://15656f8c-6c18-477f-ab91-f63621e55c81","name":"📊 Progress","type":"chart"}
</view>
</views>](GNC%20Task%20Board.md)