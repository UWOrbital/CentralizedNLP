---
title: "Meetings Minutes"
notion_id: "7edd208917424525baadb90b402f52b9"
notion_url: "https://app.notion.com/p/uworbital/7edd208917424525baadb90b402f52b9"
section: "GNC"
path: "GNC/Meetings Minutes.md"
---

[The title of this Database is: Meetings Minutes
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://a4459b60-824c-48a3-82d4-ea10aae4b6a0" database-url="https://app.notion.com/p/7edd208917424525baadb90b402f52b9">
The title of this Data Source is: Meetings Minutes
The description of this Data Source is: For meetings that don’t fit into any particular task

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"icon":"📝","name":"Meetings Minutes","page_templates":[{"name":"New Standup","url":"https://app.notion.com/p/332385c89970498e84f026ceb7a2d618"},{"name":"@Today GNC Weekly","url":"https://app.notion.com/p/965d96be269f4f468747543f331b4328"},{"name":"GNC Design Review","url":"https://app.notion.com/p/e12a9200a8024a5287d3efd7720883a0"}],"schema":{"Attendees":{"name":"Attendees","type":"person"},"Created by":{"name":"Created by","type":"created_by"},"Created time":{"name":"Created time","type":"created_time"},"Event time":{"name":"Event time","querySqlColumns":{"columns":[{"name":"date:Event time:start","sqlType":"TEXT"},{"name":"date:Event time:end","sqlType":"TEXT"},{"name":"date:Event time:is_datetime","sqlType":"INTEGER"}],"usage":"For connections.notion.querySql. Main schema name not queryable."},"type":"date"},"Files & media":{"name":"Files & media","type":"file"},"Last edited by":{"name":"Last edited by","type":"last_edited_by"},"Last edited time":{"name":"Last edited time","type":"last_edited_time"},"Name":{"name":"Name","type":"title"},"Term":{"name":"Term","options":[{"color":"red","name":"F26"},{"color":"orange","name":"S26"},{"color":"yellow","name":"W26"},{"color":"green","name":"F25"},{"color":"blue","name":"S25"},{"color":"purple","name":"W25"},{"color":"pink","name":"F24"},{"color":"brown","name":"S24"},{"color":"gray","name":"W24"},{"color":"default","name":"F23"},{"color":"default","name":"S23"}],"type":"select"},"Type":{"name":"Type","options":[{"color":"brown","name":"Weekly Meeting"},{"color":"green","name":"Team weekly"},{"color":"purple","name":"Leads"},{"color":"orange","name":"Handover"},{"color":"gray","name":"Cross-team Sync"},{"color":"blue","name":"Design Review"},{"color":"default","name":"Work Session"},{"color":"yellow","name":"Standup"},{"color":"blue","name":"Brainstorm"},{"color":"pink","name":"Training"},{"color":"red","name":"Firmware Integration"}],"type":"select"}},"url":"collection://a4459b60-824c-48a3-82d4-ea10aae4b6a0"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://a4459b60-824c-48a3-82d4-ea10aae4b6a0" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Term" TEXT, -- one of ["F26", "S26", "W26", "F25", "S25", "W25", "F24", "S24", "W24", "F23", "S23"]
	"Files & media" TEXT, -- JSON array of zero or more file IDs, Notion Folder URLs, or <folder> tags copied from fetch output. Folders are stored as native Folder references.
	"Name" TEXT,
	"Attendees" TEXT, -- JSON array of zero or more user URLs
	"Created by" TEXT,
	"Created time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"date:Event time:start" TEXT, -- ISO-8601 date or datetime string. Use the expanded property (date:<column_name>:start) to set this value.
	"date:Event time:end" TEXT, -- ISO-8601 date or datetime string, can be empty. Must be NULL if the date is a single date, and must be present if the date is a range. Use the expanded property (date:<column_name>:end) to set this value.
	"date:Event time:is_datetime" INTEGER, -- 1 if the date is a datetime, 0 if it is a date, NULL defaults to 0. Use the expanded property (date:<column_name>:is_datetime) to set this value.
	"Type" TEXT, -- one of ["Weekly Meeting", "Team weekly", "Leads", "Handover", "Cross-team Sync", "Design Review", "Work Session", "Standup", "Brainstorm", "Training", "Firmware Integration"]
	"Last edited by" TEXT,
	"Last edited time" TEXT NOT NULL -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was last edited.
)
</sqlite-table>

<templates>
<template id="332385c8-9970-498e-84f0-26ceb7a2d618" name="New Standup"/>
<template id="965d96be-269f-4f46-8747-543f331b4328" name="@Today GNC Weekly"/>
<template id="e12a9200-a802-4a52-87d3-efd7720883a0" name="GNC Design Review"/>
</templates>

<page-layout>
{"main":[{"type":"cover"},{"type":"title"},{"type":"properties","properties":[{"property":"Attendees"},{"property":"Created by","visibility":"hide"},{"property":"Created time","visibility":"hide"},{"property":"Event time"},{"property":"Files \u0026 media"},{"property":"Last edited by","visibility":"hide"},{"property":"Last edited time","visibility":"hide"},{"property":"Term","visibility":"hide_if_empty"},{"property":"Type"}]},{"type":"editor"},{"type":"discussions"}]}
</page-layout>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://7d7d68f5-c776-4d87-a4c8-93fef06931df">
{"columnWidths":{"Attendees":200,"Created by":200,"Event time":200,"Files & media":200,"Last edited time":200,"Name":322,"Term":100,"Type":158},"dataSourceUrl":"collection://a4459b60-824c-48a3-82d4-ea10aae4b6a0","displayProperties":["Name","Event time","Type","Term","Attendees","Files & media","Created by","Last edited time"],"name":"Meetings","sorts":[{"direction":"descending","property":"Event time"}],"type":"table"}
</view>
<view url="view://3ea8a26d-7677-81c1-af25-000c27915b42">
{"advancedFilter":{"filters":[{"operator":"enum_is","property":"Term","propertyType":"select","type":"property","value":{"type":"exact","value":"F26"}}],"operator":"and","type":"group"},"dataSourceUrl":"collection://a4459b60-824c-48a3-82d4-ea10aae4b6a0","displayProperties":["Name","Event time","Type","Attendees"],"name":"📌 This Term","sorts":[{"direction":"descending","property":"Event time"}],"type":"table"}
</view>
<view url="view://3ea8a26d-7677-8180-aa36-000c069c104b">
{"dataSourceUrl":"collection://a4459b60-824c-48a3-82d4-ea10aae4b6a0","displayProperties":["Name","Event time","Type","Attendees"],"groupBy":{"hideEmptyGroups":true,"property":"Term","propertyType":"select","sort":{"type":"manual"}},"name":"🗂️ By Term","type":"table"}
</view>
<view url="view://a50428f4-8f8e-42ae-9af2-090b5bb42f01">
{"calendarBy":"Event time","dataSourceUrl":"collection://a4459b60-824c-48a3-82d4-ea10aae4b6a0","displayProperties":["Name"],"name":"📅 Calendar","type":"calendar"}
</view>
</views>](Meetings%20Minutes.md)