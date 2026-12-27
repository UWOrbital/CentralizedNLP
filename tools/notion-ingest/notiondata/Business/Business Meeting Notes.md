---
title: "Business Meeting Notes"
notion_id: "f08be679a9af44e2b805209831ac97c0"
notion_url: "https://app.notion.com/p/uworbital/f08be679a9af44e2b805209831ac97c0"
section: "Business"
path: "Business/Business Meeting Notes.md"
---

[The title of this Database is: Business Meeting Notes
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://de21fe2d-3c32-46f9-b556-705f49044543" database-url="https://app.notion.com/p/f08be679a9af44e2b805209831ac97c0">
The title of this Data Source is: Business Meeting Notes

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"icon":"📝","name":"Business Meeting Notes","page_templates":[{"name":"Business General Meeting","url":"https://app.notion.com/p/78d75344f1a64e9e82154e857169321c"},{"name":"State of Business ","url":"https://app.notion.com/p/369753b7ef6142e2a01d003ea7d2cdbc"},{"name":"External Meeting","url":"https://app.notion.com/p/fcc58fb2deee45baad9c8293c6f9084f"},{"name":"Ad Hoc","url":"https://app.notion.com/p/6489dece0f6a40c9b46a0f9e0fcc2538"},{"name":"Finance Meeting","url":"https://app.notion.com/p/f9db3985c10845d6861afbe878cf7f45"},{"name":"New page","url":"https://app.notion.com/p/2cb5e23e032a4cab9c825230aef70755"}],"schema":{"":{"name":"","options":[{"color":"blue","name":"Marketing"}],"type":"multi_select"},"Created":{"name":"Created","type":"created_time"},"Created By":{"name":"Created By","type":"created_by"},"Date":{"name":"Date","querySqlColumns":{"columns":[{"name":"date:Date:start","sqlType":"TEXT"},{"name":"date:Date:end","sqlType":"TEXT"},{"name":"date:Date:is_datetime","sqlType":"INTEGER"}],"usage":"For connections.notion.querySql. Main schema name not queryable."},"type":"date"},"Date 1":{"name":"Date 1","querySqlColumns":{"columns":[{"name":"date:Date 1:start","sqlType":"TEXT"},{"name":"date:Date 1:end","sqlType":"TEXT"},{"name":"date:Date 1:is_datetime","sqlType":"INTEGER"}],"usage":"For connections.notion.querySql. Main schema name not queryable."},"type":"date"},"Date 3":{"name":"Date 3","querySqlColumns":{"columns":[{"name":"date:Date 3:start","sqlType":"TEXT"},{"name":"date:Date 3:end","sqlType":"TEXT"},{"name":"date:Date 3:is_datetime","sqlType":"INTEGER"}],"usage":"For connections.notion.querySql. Main schema name not queryable."},"type":"date"},"Last Edited Time":{"name":"Last Edited Time","type":"last_edited_time"},"Name":{"name":"Name","type":"title"},"Tags":{"name":"Tags","options":[{"color":"blue","name":"Launch Provider"}],"type":"multi_select"},"Term":{"name":"Term","options":[{"color":"gray","name":"Recruitment"},{"color":"default","name":"Marketing"},{"color":"purple","name":"F22"},{"color":"green","name":"S23"},{"color":"blue","name":"S22"},{"color":"pink","name":"W22"},{"color":"red","name":"F21"},{"color":"brown","name":"S21"},{"color":"orange","name":"W23"},{"color":"yellow","name":"F23"},{"color":"blue","name":"F24"},{"color":"red","name":"W25"},{"color":"purple","name":"S25"},{"color":"pink","name":"F25"},{"color":"red","name":"W26"},{"color":"orange","name":"S26"},{"color":"green","name":"F26"}],"type":"multi_select"},"Type":{"name":"Type","options":[{"color":"yellow","name":"Business General"},{"color":"red","name":"External Meeting"},{"color":"purple","name":"Ad Hoc"},{"color":"green","name":"R&C"},{"color":"blue","name":"Finance"},{"color":"purple","name":"State of Business"},{"color":"orange","name":"Events"},{"color":"default","name":"Outreach"},{"color":"brown","name":"Marketing"}],"type":"select"}},"url":"collection://de21fe2d-3c32-46f9-b556-705f49044543"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://de21fe2d-3c32-46f9-b556-705f49044543" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Last Edited Time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was last edited.
	"date:Date:start" TEXT, -- ISO-8601 date or datetime string. Use the expanded property (date:<column_name>:start) to set this value.
	"date:Date:end" TEXT, -- ISO-8601 date or datetime string, can be empty. Must be NULL if the date is a single date, and must be present if the date is a range. Use the expanded property (date:<column_name>:end) to set this value.
	"date:Date:is_datetime" INTEGER, -- 1 if the date is a datetime, 0 if it is a date, NULL defaults to 0. Use the expanded property (date:<column_name>:is_datetime) to set this value.
	"Created By" TEXT,
	"Created" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Type" TEXT, -- one of ["Business General", "External Meeting", "Ad Hoc", "R&C", "Finance", "State of Business", "Events", "Outreach", "Marketing"]
	"Term" TEXT, -- JSON array with zero or more of ["Recruitment", "Marketing", "F22", "S23", "S22", "W22", "F21", "S21", "W23", "F23", "F24", "W25", "S25", "F25", "W26", "S26", "F26"]
	"Name" TEXT,
	"" TEXT, -- JSON array with zero or more of ["Marketing"]
	"date:Date 3:start" TEXT, -- ISO-8601 date or datetime string. Use the expanded property (date:<column_name>:start) to set this value.
	"date:Date 3:end" TEXT, -- ISO-8601 date or datetime string, can be empty. Must be NULL if the date is a single date, and must be present if the date is a range. Use the expanded property (date:<column_name>:end) to set this value.
	"date:Date 3:is_datetime" INTEGER, -- 1 if the date is a datetime, 0 if it is a date, NULL defaults to 0. Use the expanded property (date:<column_name>:is_datetime) to set this value.
	"Tags" TEXT, -- JSON array with zero or more of ["Launch Provider"]
	"date:Date 1:start" TEXT, -- ISO-8601 date or datetime string. Use the expanded property (date:<column_name>:start) to set this value.
	"date:Date 1:end" TEXT, -- ISO-8601 date or datetime string, can be empty. Must be NULL if the date is a single date, and must be present if the date is a range. Use the expanded property (date:<column_name>:end) to set this value.
	"date:Date 1:is_datetime" INTEGER -- 1 if the date is a datetime, 0 if it is a date, NULL defaults to 0. Use the expanded property (date:<column_name>:is_datetime) to set this value.
)
</sqlite-table>

<templates>
<template id="78d75344-f1a6-4e9e-8215-4e857169321c" name="Business General Meeting"/>
<template id="369753b7-ef61-42e2-a01d-003ea7d2cdbc" name="State of Business "/>
<template id="fcc58fb2-deee-45ba-ad9c-8293c6f9084f" name="External Meeting"/>
<template id="6489dece-0f6a-40c9-b46a-0f9e0fcc2538" name="Ad Hoc"/>
<template id="f9db3985-c108-45d6-861a-fbe878cf7f45" name="Finance Meeting"/>
<template id="2cb5e23e-032a-4cab-9c82-5230aef70755" name="New page"/>
</templates>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://aa790fc5-c2a2-4d9b-9488-eb011c5c8916">
{"columnWidths":{"Created":255,"Name":373,"Term":100,"Type":200},"dataSourceUrl":"collection://de21fe2d-3c32-46f9-b556-705f49044543","displayProperties":["Name","Term","Type","Created"],"name":"","sorts":[{"direction":"descending","property":"Created"}],"type":"table"}
</view>
<view url="view://a9eda510-0a6a-413a-9234-01c492d70d65">
{"dataSourceUrl":"collection://de21fe2d-3c32-46f9-b556-705f49044543","displayProperties":["Name","Type","Term","Date"],"name":"List View","sorts":[{"direction":"descending","property":"Created"}],"type":"list"}
</view>
<view url="view://f70baf27-5806-4619-9fd4-7e40674be82f">
{"cardLayoutMode":"default","dataSourceUrl":"collection://de21fe2d-3c32-46f9-b556-705f49044543","displayProperties":["Name"],"fullWidthProperties":[],"groupBy":{"groupOrder":["Ad Hoc","Business General","External Meeting","Finance","R&C","State of Business","Events",null],"hiddenGroups":[null],"property":"Type","propertyType":"select","sort":{"type":"manual"}},"name":"By Meeting Type","sorts":[{"direction":"descending","property":"Created"}],"type":"board"}
</view>
</views>](Business%20Meeting%20Notes.md)