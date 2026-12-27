---
title: "Firmware Projects"
notion_id: "3d78a26d767780a1864cd72cc5046e99"
notion_url: "https://app.notion.com/p/uworbital/3d78a26d767780a1864cd72cc5046e99"
section: "Firmware"
path: "Firmware/Firmware Projects.md"
---

[The title of this Database is: Firmware Projects
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://3d78a26d-7677-80c0-89c6-000b1b10a58b" database-url="https://app.notion.com/p/3d78a26d767780a1864cd72cc5046e99">
The title of this Data Source is: Firmware Projects
The description of this Data Source is: Firmware’s Ongoing and Completed projects/Epics

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"default_page_template":"https://app.notion.com/p/3d78a26d767780c0bb0cd7d634c5c885","icon":"/icons/iterate_blue.svg","name":"Firmware Projects","notAvailableInQuerySql":["Progress"],"schema":{"Assignee":{"description":"Who’s responsible for the project?","name":"Assignee","type":"person"},"Attach file":{"name":"Attach file","type":"file"},"End date":{"date_format":"MM/DD/YYYY","name":"End date","querySqlColumns":{"columns":[{"name":"date:End date:start","sqlType":"TEXT"},{"name":"date:End date:end","sqlType":"TEXT"},{"name":"date:End date:is_datetime","sqlType":"INTEGER"}],"usage":"For connections.notion.querySql. Main schema name not queryable."},"type":"date"},"Priority":{"name":"Priority","options":[{"color":"red","name":"High"},{"color":"yellow","name":"Medium"},{"color":"green","name":"Low"}],"type":"select"},"Progress":{"codeUrl":"formulaCode://3d78a26d-7677-80c0-89c6-000b1b10a58b/ZVI_XA","description":"Calculated as start value divided by end value","name":"Progress","type":"formula"},"Progress Value":{"name":"Progress Value","type":"number"},"Project name":{"name":"Project name","type":"title"},"Start date":{"date_format":"MM/DD/YYYY","name":"Start date","querySqlColumns":{"columns":[{"name":"date:Start date:start","sqlType":"TEXT"},{"name":"date:Start date:end","sqlType":"TEXT"},{"name":"date:Start date:is_datetime","sqlType":"INTEGER"}],"usage":"For connections.notion.querySql. Main schema name not queryable."},"type":"date"},"Status":{"defaultOption":"Not started","groups":{"complete":[{"color":"green","name":"Done"}],"in_progress":[{"color":"blue","name":"In progress"}],"to_do":[{"name":"Not started"}]},"name":"Status","type":"status"}},"url":"collection://3d78a26d-7677-80c0-89c6-000b1b10a58b"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://3d78a26d-7677-80c0-89c6-000b1b10a58b" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Assignee" TEXT, -- JSON array of zero or more user URLs
	"Status" TEXT, -- one of ["Not started", "In progress", "Done"] Default: "Not started".
	"date:End date:start" TEXT, -- ISO-8601 date or datetime string. Use the expanded property (date:<column_name>:start) to set this value.
	"date:End date:end" TEXT, -- ISO-8601 date or datetime string, can be empty. Must be NULL if the date is a single date, and must be present if the date is a range. Use the expanded property (date:<column_name>:end) to set this value.
	"date:End date:is_datetime" INTEGER, -- 1 if the date is a datetime, 0 if it is a date, NULL defaults to 0. Use the expanded property (date:<column_name>:is_datetime) to set this value.
	"Priority" TEXT, -- one of ["High", "Medium", "Low"]
	"Progress Value" FLOAT,
	"Attach file" TEXT, -- JSON array of zero or more file IDs, Notion Folder URLs, or <folder> tags copied from fetch output. Folders are stored as native Folder references.
	"date:Start date:start" TEXT, -- ISO-8601 date or datetime string. Use the expanded property (date:<column_name>:start) to set this value.
	"date:Start date:end" TEXT, -- ISO-8601 date or datetime string, can be empty. Must be NULL if the date is a single date, and must be present if the date is a range. Use the expanded property (date:<column_name>:end) to set this value.
	"date:Start date:is_datetime" INTEGER, -- 1 if the date is a datetime, 0 if it is a date, NULL defaults to 0. Use the expanded property (date:<column_name>:is_datetime) to set this value.
	"Project name" TEXT
)
</sqlite-table>

<templates>
<template id="3d78a26d-7677-80c0-bb0c-d7d634c5c885" name="New project" default="true"/>
</templates>

<page-layout>
{"main":[{"type":"cover"},{"type":"title","pinnedProperties":["Status","Assignee","Priority","End date"]},{"type":"discussions"},{"type":"editor"}],"sidebar":[{"type":"properties","properties":[{"property":"Start date"},{"property":"Progress Value"},{"property":"Progress"},{"property":"Attach file"}]}]}
</page-layout>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://3d78a26d-7677-807a-a41c-000c8363d228">
{"cardLayoutMode":"default","dataSourceUrl":"collection://3d78a26d-7677-80c0-89c6-000b1b10a58b","displayProperties":["Project name","Assignee","Progress","Priority"],"fullWidthProperties":[],"groupBy":{"disableBoardColorColumns":false,"groupBy":"option","hideEmptyGroups":false,"property":"Status","propertyType":"status","sort":{"type":"ascending"}},"icon":"icons/arrow-right_gray","name":"By Status","type":"board"}
</view>
<view url="view://3d78a26d-7677-801f-80cc-000c7f9e4466">
{"columnWidths":{"Assignee":142,"Attach file":152,"End date":130,"Priority":121,"Progress":200,"Progress Value":120,"Project name":278,"Start date":130,"Status":136},"dataSourceUrl":"collection://3d78a26d-7677-80c0-89c6-000b1b10a58b","displayProperties":["Project name","Assignee","Status","Start date","End date","Priority","Progress Value","Progress","Attach file"],"icon":"icons/star_gray","name":"All Projects","type":"table"}
</view>
<view url="view://3d78a26d-7677-80ca-b7bf-000c371418fb">
{"dataSourceUrl":"collection://3d78a26d-7677-80c0-89c6-000b1b10a58b","displayProperties":["Project name","Assignee"],"groupBy":{"groupBy":"option","property":"Status","propertyType":"status","sort":{"type":"ascending"}},"icon":"icons/timeline_gray","name":"Gantt","showTable":true,"timelineBy":"Start date","timelineByEnd":"End date","type":"timeline"}
</view>
<view url="view://3d78a26d-7677-806b-bbe6-000c1d00716c">
{"columnWidths":{"Assignee":142,"End date":117,"Priority":100,"Project name":280,"Start date":121,"Status":136},"dataSourceUrl":"collection://3d78a26d-7677-80c0-89c6-000b1b10a58b","displayProperties":["Project name","Assignee","Priority","Status","Start date","End date"],"icon":"icons/user_gray","name":"My Projects","simpleFilters":[{"filter":{"operator":"person_contains","property":"Assignee","propertyType":"person","type":"property","value":{"type":"relative","value":"me"}},"id":"0d39af44-b384-4dd4-adf8-437d69737e66"}],"type":"table"}
</view>
</views>](Firmware%20Projects.md)