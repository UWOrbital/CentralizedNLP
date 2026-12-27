---
title: "CUBICS Cycle"
notion_id: "3d58a26d76778065a864ef2731878e48"
notion_url: "https://app.notion.com/p/uworbital/3d58a26d76778065a864ef2731878e48"
section: "Mechanical"
path: "Mechanical/CUBICS Cycle.md"
---

[The title of this Database is: CUBICS Cycle
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://3bc8a26d-7677-83a1-81e6-07c3b5854ba0" database-url="https://app.notion.com/p/3d58a26d76778065a864ef2731878e48">
The title of this Data Source is: CUBICS Cycle
The description of this Data Source is: If you missed any meetings, feel free to read over summarized notes and send the mechanical leads any questions/suggestions/concerns!

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"icon":"🧊","name":"CUBICS Cycle","page_templates":[{"name":"Leads Meeting","url":"https://app.notion.com/p/4a58a26d76778291836081fd183b93c0"},{"name":"Workshop DD-MM-YYYY","url":"https://app.notion.com/p/d3e8a26d767782a68c78018ffd39d0e9"}],"schema":{"Created":{"name":"Created","type":"created_time"},"Date":{"name":"Date","querySqlColumns":{"columns":[{"name":"date:Date:start","sqlType":"TEXT"},{"name":"date:Date:end","sqlType":"TEXT"},{"name":"date:Date:is_datetime","sqlType":"INTEGER"}],"usage":"For connections.notion.querySql. Main schema name not queryable."},"type":"date"},"Name":{"name":"Name","type":"title"},"Tags":{"name":"Tags","options":[{"color":"purple","name":"F26 Leads"},{"color":"red","name":"F26 Weekly"},{"color":"purple","name":"Intro"},{"color":"blue","name":"General"},{"color":"default","name":"All-team"},{"color":"green","name":"Spring"},{"color":"yellow","name":"Fall"},{"color":"red","name":"Important"},{"color":"pink","name":"CAD"},{"color":"gray","name":"Winter"},{"color":"brown","name":"FEA"},{"color":"orange","name":"Mech"},{"color":"pink","name":"Leads"},{"color":"red","name":"Thermals"},{"color":"green","name":"Integration"}],"type":"multi_select"}},"url":"collection://3bc8a26d-7677-83a1-81e6-07c3b5854ba0"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://3bc8a26d-7677-83a1-81e6-07c3b5854ba0" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Tags" TEXT, -- JSON array with zero or more of ["F26 Leads", "F26 Weekly", "Intro", "General", "All-team", "Spring", "Fall", "Important", "CAD", "Winter", "FEA", "Mech", "Leads", "Thermals", "Integration"]
	"Created" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"date:Date:start" TEXT, -- ISO-8601 date or datetime string. Use the expanded property (date:<column_name>:start) to set this value.
	"date:Date:end" TEXT, -- ISO-8601 date or datetime string, can be empty. Must be NULL if the date is a single date, and must be present if the date is a range. Use the expanded property (date:<column_name>:end) to set this value.
	"date:Date:is_datetime" INTEGER, -- 1 if the date is a datetime, 0 if it is a date, NULL defaults to 0. Use the expanded property (date:<column_name>:is_datetime) to set this value.
	"Name" TEXT
)
</sqlite-table>

<templates>
<template id="4a58a26d-7677-8291-8360-81fd183b93c0" name="Leads Meeting"/>
<template id="d3e8a26d-7677-82a6-8c78-018ffd39d0e9" name="Workshop DD-MM-YYYY"/>
</templates>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://c848a26d-7677-821a-b42f-889f56814913">
{"dataSourceUrl":"collection://3bc8a26d-7677-83a1-81e6-07c3b5854ba0","displayProperties":["Name","Created","Date","Tags"],"name":"List view","sorts":[{"direction":"descending","property":"Date"}],"type":"table"}
</view>
</views>](CUBICS%20Cycle.md)