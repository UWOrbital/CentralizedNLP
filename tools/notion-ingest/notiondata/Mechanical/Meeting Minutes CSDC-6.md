---
title: "Meeting Minutes CSDC-6"
notion_id: "fecd04ad19054932baddd0b2dbe4e9dc"
notion_url: "https://app.notion.com/p/uworbital/fecd04ad19054932baddd0b2dbe4e9dc"
section: "Mechanical"
path: "Mechanical/Meeting Minutes CSDC-6.md"
---

[The title of this Database is: Meeting Minutes CSDC-6
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://fafb91d5-3c80-4add-b527-03a170659764" database-url="https://app.notion.com/p/fecd04ad19054932baddd0b2dbe4e9dc">
The title of this Data Source is: Meeting Minutes CSDC-6
The description of this Data Source is: If you missed any meetings, feel free to read over summarized notes and send the mechanical leads any questions/suggestions/concerns!

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"icon":"🗒️","name":"Meeting Minutes CSDC-6","page_templates":[{"name":"Leads Meeting","url":"https://app.notion.com/p/44e88d435fce42c38b49f53b3b2cdcb4"},{"name":"Workshop DD-MM-YYYY","url":"https://app.notion.com/p/d9a3edb9aec2499c9df5e683aea91895"}],"schema":{"Created":{"name":"Created","type":"created_time"},"Date":{"name":"Date","querySqlColumns":{"columns":[{"name":"date:Date:start","sqlType":"TEXT"},{"name":"date:Date:end","sqlType":"TEXT"},{"name":"date:Date:is_datetime","sqlType":"INTEGER"}],"usage":"For connections.notion.querySql. Main schema name not queryable."},"type":"date"},"Name":{"name":"Name","type":"title"},"Tags":{"name":"Tags","options":[{"color":"purple","name":"Intro"},{"color":"blue","name":"General"},{"color":"default","name":"All-team"},{"color":"green","name":"Spring"},{"color":"yellow","name":"Fall"},{"color":"red","name":"Important"},{"color":"pink","name":"CAD"},{"color":"gray","name":"Winter"},{"color":"brown","name":"FEA"},{"color":"orange","name":"Mech"},{"color":"pink","name":"Leads"},{"color":"red","name":"Thermals"},{"color":"green","name":"Integration"}],"type":"multi_select"}},"url":"collection://fafb91d5-3c80-4add-b527-03a170659764"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://fafb91d5-3c80-4add-b527-03a170659764" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Tags" TEXT, -- JSON array with zero or more of ["Intro", "General", "All-team", "Spring", "Fall", "Important", "CAD", "Winter", "FEA", "Mech", "Leads", "Thermals", "Integration"]
	"Created" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"date:Date:start" TEXT, -- ISO-8601 date or datetime string. Use the expanded property (date:<column_name>:start) to set this value.
	"date:Date:end" TEXT, -- ISO-8601 date or datetime string, can be empty. Must be NULL if the date is a single date, and must be present if the date is a range. Use the expanded property (date:<column_name>:end) to set this value.
	"date:Date:is_datetime" INTEGER, -- 1 if the date is a datetime, 0 if it is a date, NULL defaults to 0. Use the expanded property (date:<column_name>:is_datetime) to set this value.
	"Name" TEXT
)
</sqlite-table>

<templates>
<template id="44e88d43-5fce-42c3-8b49-f53b3b2cdcb4" name="Leads Meeting"/>
<template id="d9a3edb9-aec2-499c-9df5-e683aea91895" name="Workshop DD-MM-YYYY"/>
</templates>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://4f103924-0306-436c-9f1e-fdc3f27c98fe">
{"dataSourceUrl":"collection://fafb91d5-3c80-4add-b527-03a170659764","displayProperties":["Name","Created","Date","Tags"],"name":"List view","sorts":[{"direction":"descending","property":"Date"}],"type":"table"}
</view>
</views>](Meeting%20Minutes%20CSDC-6.md)