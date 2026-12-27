---
title: "Mechanical Task Board"
notion_id: "cdca6896483d42778b0beb0aafd493ad"
notion_url: "https://app.notion.com/p/uworbital/cdca6896483d42778b0beb0aafd493ad"
section: "Mechanical"
path: "Mechanical/Mechanical Task Board.md"
---

[The title of this Database is: Mechanical Task Board
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://574425c0-385c-4e16-bb41-1fd6e6ebad8c" database-url="https://app.notion.com/p/cdca6896483d42778b0beb0aafd493ad">
The title of this Data Source is: Mechanical Task Board

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"icon":"✅","name":"Mechanical Task Board","page_templates":[{"name":"Task Template","url":"https://app.notion.com/p/6d916b6cf9304903b3e8f829e081dcd3"}],"schema":{"Assign":{"name":"Assign","type":"person"},"Due date":{"name":"Due date","querySqlColumns":{"columns":[{"name":"date:Due date:start","sqlType":"TEXT"},{"name":"date:Due date:end","sqlType":"TEXT"},{"name":"date:Due date:is_datetime","sqlType":"INTEGER"}],"usage":"For connections.notion.querySql. Main schema name not queryable."},"type":"date"},"Name":{"name":"Name","type":"title"},"Priority":{"name":"Priority","options":[{"color":"red","name":"High Priority"},{"color":"yellow","name":"Medium Priority"},{"color":"green","name":"Low Priority"},{"color":"blue","name":"Onboarding/Training"}],"type":"select"},"Property":{"name":"Property","options":[{"color":"green","name":"💚 Low Priority"},{"color":"yellow","name":"⚠ Medium Priority"},{"color":"red","name":"🔥 High Priority"},{"color":"blue","name":"📘 Research"},{"color":"default","name":"🦾 Leads"},{"color":"orange","name":"📝 Testing"},{"color":"default","name":"🛶 Onboarding"},{"color":"pink","name":"🚂 Training"},{"color":"purple","name":"📱 Social"},{"color":"gray","name":"😎 All"},{"color":"brown","name":"🖥 CAD/Machining Team"},{"color":"purple","name":"🤖 FEA Team"},{"color":"orange","name":"♨Thermals Team"},{"color":"pink","name":"👫Multi-Member"},{"color":"default","name":"🐺Single Member"}],"type":"multi_select"},"Status":{"name":"Status","options":[{"color":"red","name":"Not started"},{"color":"yellow","name":"In progress"},{"color":"purple","name":"In Review"},{"color":"green","name":"Completed"},{"color":"orange","name":"Ideas"},{"color":"blue","name":"Training Links"},{"color":"pink","name":"On Hold"}],"type":"select"},"userDefined:URL":{"name":"URL","type":"url"}},"url":"collection://574425c0-385c-4e16-bb41-1fd6e6ebad8c"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://574425c0-385c-4e16-bb41-1fd6e6ebad8c" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"userDefined:URL" TEXT,
	"Priority" TEXT, -- one of ["High Priority", "Medium Priority", "Low Priority", "Onboarding/Training"]
	"Property" TEXT, -- JSON array with zero or more of ["💚 Low Priority", "⚠ Medium Priority", "🔥 High Priority", "📘 Research", "🦾 Leads", "📝 Testing", "🛶 Onboarding", "🚂 Training", "📱 Social", "😎 All", "🖥 CAD/Machining Team", "🤖 FEA Team", "♨Thermals Team", "👫Multi-Member", "🐺Single Member"]
	"Status" TEXT, -- one of ["Not started", "In progress", "In Review", "Completed", "Ideas", "Training Links", "On Hold"]
	"date:Due date:start" TEXT, -- ISO-8601 date or datetime string. Use the expanded property (date:<column_name>:start) to set this value.
	"date:Due date:end" TEXT, -- ISO-8601 date or datetime string, can be empty. Must be NULL if the date is a single date, and must be present if the date is a range. Use the expanded property (date:<column_name>:end) to set this value.
	"date:Due date:is_datetime" INTEGER, -- 1 if the date is a datetime, 0 if it is a date, NULL defaults to 0. Use the expanded property (date:<column_name>:is_datetime) to set this value.
	"Assign" TEXT, -- JSON array of zero or more user URLs
	"Name" TEXT
)
</sqlite-table>

<templates>
<template id="6d916b6c-f930-4903-b3e8-f829e081dcd3" name="Task Template"/>
</templates>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://2888a26d-7677-80ac-a665-000c5d5a44ee">
{"cardLayoutMode":"default","cardSize":"medium","coverAspect":"cover","dataSourceUrl":"collection://574425c0-385c-4e16-bb41-1fd6e6ebad8c","displayProperties":["Name","Assign","Due date","Property"],"fullWidthProperties":[],"groupBy":{"groupOrder":["Not started","In progress","In Review","On Hold","Training Links","Completed","Ideas",null],"property":"Status","propertyType":"select","sort":{"type":"manual"}},"name":"Progress","simpleFilters":[{"filter":{"operator":"enum_is","property":"Status","propertyType":"select","type":"property","value":[{"type":"exact","value":"Not started"},{"type":"exact","value":"In progress"},{"type":"exact","value":"In Review"},{"type":"exact","value":"Ideas"},{"type":"exact","value":"Training Links"},{"type":"exact","value":"On Hold"}]},"id":"a14ca836-3f3d-401d-b5de-6877978f26b2"}],"sorts":[{"direction":"ascending","property":"Due date"}],"type":"board"}
</view>
<view url="view://24e1e3bc-a28f-4fb3-9c27-e804397ef456">
{"cardLayoutMode":"default","cardSize":"medium","coverAspect":"cover","dataSourceUrl":"collection://574425c0-385c-4e16-bb41-1fd6e6ebad8c","displayProperties":["Name","Assign","Due date","Property"],"fullWidthProperties":[],"groupBy":{"groupOrder":["Not started","In progress","In Review","On Hold","Training Links","Completed","Ideas",null],"property":"Status","propertyType":"select","sort":{"type":"manual"}},"name":"WIP","simpleFilters":[{"filter":{"operator":"enum_is","property":"Status","propertyType":"select","type":"property","value":[{"type":"exact","value":"Not started"},{"type":"exact","value":"In progress"},{"type":"exact","value":"In Review"},{"type":"exact","value":"Ideas"},{"type":"exact","value":"Training Links"},{"type":"exact","value":"On Hold"}]},"id":"a14ca836-3f3d-401d-b5de-6877978f26b2"}],"sorts":[{"direction":"descending","property":"Due date"}],"subGroupBy":{"groupOrder":["🔥 High Priority","⚠ Medium Priority","💚 Low Priority",null,"♨Thermals Team","🐺Single Member","👫Multi-Member","📘 Research","🖥 CAD/Machining Team","😎 All","🤖 FEA Team","🦾 Leads","📝 Testing","📱 Social","🚂 Training","🛶 Onboarding"],"hiddenGroups":["♨Thermals Team","🐺Single Member","👫Multi-Member","📘 Research","🖥 CAD/Machining Team","😎 All","🤖 FEA Team","🦾 Leads","📝 Testing","📱 Social","🚂 Training","🛶 Onboarding"],"hideEmptyGroups":true,"property":"Property","propertyType":"multi_select","sort":{"type":"manual"}},"type":"board"}
</view>
<view url="view://4ce65eac-bb20-47ea-81e9-6d6c62b9ea0e">
{"calendarBy":"Due date","dataSourceUrl":"collection://574425c0-385c-4e16-bb41-1fd6e6ebad8c","displayProperties":["Name"],"name":"","type":"calendar"}
</view>
<view url="view://2058a26d-7677-80b7-ace8-000cf3e81425">
{"columnWidths":{"Assign":200,"Due date":200,"Name":280,"Priority":200,"Property":200,"Status":200,"userDefined:URL":200},"dataSourceUrl":"collection://574425c0-385c-4e16-bb41-1fd6e6ebad8c","displayProperties":["Name","Assign","Due date","Property","Priority","Status","userDefined:URL"],"name":"Completed","simpleFilters":[{"filter":{"operator":"enum_is","property":"Status","propertyType":"select","type":"property","value":{"type":"exact","value":"Completed"}},"id":"55f727eb-3c1b-4d43-9aac-772bee74fef6"}],"sorts":[{"direction":"descending","property":"Due date"}],"type":"table"}
</view>
</views>](Mechanical%20Task%20Board.md)