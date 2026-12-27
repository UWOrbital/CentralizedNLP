---
title: "View of Mechanical Task Board"
notion_id: "3d68a26d767780ad859dc4735e7add87"
notion_url: "https://app.notion.com/p/uworbital/3d68a26d767780ad859dc4735e7add87"
section: "Mechanical"
path: "Mechanical/Mechanical Home/View of Mechanical Task Board.md"
---

[The title of this Database is: View of Mechanical Task Board
<ancestor-path>
<parent-page url="https://app.notion.com/p/3d68a26d767780928ff3d78d51e237a1" title="Mechanical Home "/>
</ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://574425c0-385c-4e16-bb41-1fd6e6ebad8c" database-url="https://app.notion.com/p/cdca6896483d42778b0beb0aafd493ad">
The title of this Data Source is: Mechanical Task Board

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"icon":"✅","name":"Mechanical Task Board","page_templates":[{"name":"Untitled","url":"https://app.notion.com/p/6d916b6cf9304903b3e8f829e081dcd3"}],"schema":{"Assign":{"name":"Assign","type":"person"},"Due date":{"name":"Due date","querySqlColumns":{"columns":[{"name":"date:Due date:start","sqlType":"TEXT"},{"name":"date:Due date:end","sqlType":"TEXT"},{"name":"date:Due date:is_datetime","sqlType":"INTEGER"}],"usage":"For connections.notion.querySql. Main schema name not queryable."},"type":"date"},"Name":{"name":"Name","type":"title"},"Priority":{"name":"Priority","options":[{"color":"red","name":"High Priority"},{"color":"yellow","name":"Medium Priority"},{"color":"green","name":"Low Priority"},{"color":"blue","name":"Onboarding/Training"}],"type":"select"},"Property":{"name":"Property","options":[{"color":"green","name":"💚 Low Priority"},{"color":"yellow","name":"⚠ Medium Priority"},{"color":"red","name":"🔥 High Priority"},{"color":"blue","name":"📘 Research"},{"color":"default","name":"🦾 Leads"},{"color":"orange","name":"📝 Testing"},{"color":"default","name":"🛶 Onboarding"},{"color":"pink","name":"🚂 Training"},{"color":"purple","name":"📱 Social"},{"color":"gray","name":"😎 All"},{"color":"brown","name":"🖥 CAD/Machining Team"},{"color":"purple","name":"🤖 FEA Team"},{"color":"orange","name":"♨Thermals Team"},{"color":"pink","name":"👫Multi-Member"},{"color":"default","name":"🐺Single Member"}],"type":"multi_select"},"Status":{"name":"Status","options":[{"color":"red","name":"Not started"},{"color":"yellow","name":"In progress"},{"color":"purple","name":"In Review"},{"color":"green","name":"Completed"},{"color":"orange","name":"Ideas"},{"color":"blue","name":"Training Links"},{"color":"pink","name":"On Hold"}],"type":"select"},"userDefined:URL":{"name":"URL","type":"url"}},"url":"collection://574425c0-385c-4e16-bb41-1fd6e6ebad8c"}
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
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://3d68a26d-7677-801b-85f1-000cf3fd899c">
{"cardLayoutMode":"default","dataSourceUrl":"collection://574425c0-385c-4e16-bb41-1fd6e6ebad8c","displayProperties":["Name"],"fullWidthProperties":[],"groupBy":{"groupOrder":["Not started","In progress","In Review","Completed","Training Links","On Hold",null],"hiddenGroups":[null],"hideEmptyGroups":true,"property":"Status","propertyType":"select","sort":{"type":"manual"}},"name":"Table","type":"board"}
</view>
</views>](View%20of%20Mechanical%20Task%20Board.md)