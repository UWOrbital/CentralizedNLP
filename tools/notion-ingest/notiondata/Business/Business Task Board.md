---
title: "Business Task Board"
notion_id: "9958a26d7677822dafc3014a47504d1e"
notion_url: "https://app.notion.com/p/uworbital/9958a26d7677822dafc3014a47504d1e"
section: "Business"
path: "Business/Business Task Board.md"
---

[The title of this Database is: Business Task Board 
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://2af8a26d-7677-82ab-aaff-07d1b6cb5094" database-url="https://app.notion.com/p/9958a26d7677822dafc3014a47504d1e">
The title of this Data Source is: Business Task Board 

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"icon":"💼","name":"Business Task Board ","page_templates":[{"name":"Task Template","url":"https://app.notion.com/p/d418a26d767783f29a728179410eb394"}],"schema":{"Assign":{"name":"Assign","type":"person"},"Due date":{"name":"Due date","querySqlColumns":{"columns":[{"name":"date:Due date:start","sqlType":"TEXT"},{"name":"date:Due date:end","sqlType":"TEXT"},{"name":"date:Due date:is_datetime","sqlType":"INTEGER"}],"usage":"For connections.notion.querySql. Main schema name not queryable."},"type":"date"},"Name":{"name":"Name","type":"title"},"Priority":{"name":"Priority","options":[{"color":"red","name":"High Priority"},{"color":"yellow","name":"Medium Priority"},{"color":"green","name":"Low Priority"},{"color":"blue","name":"Onboarding/Training"}],"type":"select"},"Property":{"name":"Property","options":[{"color":"orange","name":"Internal"},{"color":"default","name":"Merch"},{"color":"purple","name":"Event/Social"},{"color":"gray","name":"Sponsorship"},{"color":"green","name":"💚 Low Priority"},{"color":"yellow","name":"⚠ Medium Priority"},{"color":"red","name":"🔥 High Priority"},{"color":"pink","name":"🚂 Training"}],"type":"multi_select"},"Status":{"name":"Status","options":[{"color":"red","name":"Not started"},{"color":"yellow","name":"In progress"},{"color":"purple","name":"In Review"},{"color":"green","name":"Completed"},{"color":"orange","name":"Ideas"},{"color":"pink","name":"On Hold"}],"type":"select"},"userDefined:URL":{"name":"URL","type":"url"}},"url":"collection://2af8a26d-7677-82ab-aaff-07d1b6cb5094"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://2af8a26d-7677-82ab-aaff-07d1b6cb5094" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"userDefined:URL" TEXT,
	"Priority" TEXT, -- one of ["High Priority", "Medium Priority", "Low Priority", "Onboarding/Training"]
	"Property" TEXT, -- JSON array with zero or more of ["Internal", "Merch", "Event/Social", "Sponsorship", "💚 Low Priority", "⚠ Medium Priority", "🔥 High Priority", "🚂 Training"]
	"Status" TEXT, -- one of ["Not started", "In progress", "In Review", "Completed", "Ideas", "On Hold"]
	"date:Due date:start" TEXT, -- ISO-8601 date or datetime string. Use the expanded property (date:<column_name>:start) to set this value.
	"date:Due date:end" TEXT, -- ISO-8601 date or datetime string, can be empty. Must be NULL if the date is a single date, and must be present if the date is a range. Use the expanded property (date:<column_name>:end) to set this value.
	"date:Due date:is_datetime" INTEGER, -- 1 if the date is a datetime, 0 if it is a date, NULL defaults to 0. Use the expanded property (date:<column_name>:is_datetime) to set this value.
	"Assign" TEXT, -- JSON array of zero or more user URLs
	"Name" TEXT
)
</sqlite-table>

<templates>
<template id="d418a26d-7677-83f2-9a72-8179410eb394" name="Task Template"/>
</templates>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://f2a8a26d-7677-835c-9b7f-8892951512d5">
{"cardLayoutMode":"default","cardSize":"medium","coverAspect":"cover","dataSourceUrl":"collection://2af8a26d-7677-82ab-aaff-07d1b6cb5094","displayProperties":["Name","Assign","Due date","Property"],"fullWidthProperties":[],"groupBy":{"groupOrder":["Ideas","Not started","In progress","In Review","On Hold","Completed",null],"hiddenGroups":[null],"property":"Status","propertyType":"select","sort":{"type":"manual"}},"name":"Progress","simpleFilters":[{"filter":{"operator":"enum_is","property":"Status","propertyType":"select","type":"property","value":[{"type":"exact","value":"Not started"},{"type":"exact","value":"In progress"},{"type":"exact","value":"In Review"},{"type":"exact","value":"Ideas"},{"type":"exact","value":"Training Links"},{"type":"exact","value":"On Hold"}]},"id":"a14ca836-3f3d-401d-b5de-6877978f26b2"}],"sorts":[{"direction":"ascending","property":"Due date"}],"type":"board"}
</view>
<view url="view://9af8a26d-7677-83a5-ae96-08ce84a63cb7">
{"columnWidths":{"Assign":200,"Due date":200,"Name":280,"Priority":200,"Property":200,"Status":200,"userDefined:URL":200},"dataSourceUrl":"collection://2af8a26d-7677-82ab-aaff-07d1b6cb5094","displayProperties":["Name","Assign","Due date","Property","Priority","Status","userDefined:URL"],"name":"Completed","simpleFilters":[{"filter":{"operator":"enum_is","property":"Status","propertyType":"select","type":"property","value":{"type":"exact","value":"Completed"}},"id":"55f727eb-3c1b-4d43-9aac-772bee74fef6"}],"sorts":[{"direction":"descending","property":"Due date"}],"type":"table"}
</view>
<view url="view://1a98a26d-7677-8251-b737-88986bd1e191">
{"cardLayoutMode":"default","cardSize":"medium","coverAspect":"cover","dataSourceUrl":"collection://2af8a26d-7677-82ab-aaff-07d1b6cb5094","displayProperties":["Name","Assign","Due date","Property"],"fullWidthProperties":[],"groupBy":{"groupOrder":["Not started","In progress","In Review","On Hold","Training Links","Completed","Ideas",null],"property":"Status","propertyType":"select","sort":{"type":"manual"}},"name":"WIP","simpleFilters":[{"filter":{"operator":"enum_is","property":"Status","propertyType":"select","type":"property","value":[{"type":"exact","value":"Not started"},{"type":"exact","value":"In progress"},{"type":"exact","value":"In Review"},{"type":"exact","value":"Ideas"},{"type":"exact","value":"Training Links"},{"type":"exact","value":"On Hold"}]},"id":"a14ca836-3f3d-401d-b5de-6877978f26b2"}],"sorts":[{"direction":"descending","property":"Due date"}],"subGroupBy":{"groupOrder":["🔥 High Priority","⚠ Medium Priority","💚 Low Priority",null,"♨Thermals Team","🐺Single Member","👫Multi-Member","📘 Research","🖥 CAD/Machining Team","😎 All","🤖 FEA Team","🦾 Leads","📝 Testing","📱 Social","🚂 Training","🛶 Onboarding"],"hiddenGroups":["♨Thermals Team","🐺Single Member","👫Multi-Member","📘 Research","🖥 CAD/Machining Team","😎 All","🤖 FEA Team","🦾 Leads","📝 Testing","📱 Social","🚂 Training","🛶 Onboarding"],"hideEmptyGroups":true,"property":"Property","propertyType":"multi_select","sort":{"type":"manual"}},"type":"board"}
</view>
</views>](Business%20Task%20Board.md)