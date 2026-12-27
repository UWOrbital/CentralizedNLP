---
title: "Electrical Team Meeting Minutes"
notion_id: "5caafc319c7b49e28513ea1a8bec5502"
notion_url: "https://app.notion.com/p/uworbital/5caafc319c7b49e28513ea1a8bec5502"
section: "Electrical"
path: "Electrical/Electrical Team Meeting Minutes.md"
---

[The title of this Database is: Electrical Team Meeting Minutes
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://51c545d9-bbf0-4848-b12d-73187a9a89f8" database-url="https://app.notion.com/p/5caafc319c7b49e28513ea1a8bec5502">
The title of this Data Source is: Electrical Team Meeting Minutes

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"icon":"📝","name":"Electrical Team Meeting Minutes","schema":{"Created":{"name":"Created","type":"created_time"},"Created by":{"name":"Created by","type":"created_by"},"Date Hosted":{"name":"Date Hosted","querySqlColumns":{"columns":[{"name":"date:Date Hosted:start","sqlType":"TEXT"},{"name":"date:Date Hosted:end","sqlType":"TEXT"},{"name":"date:Date Hosted:is_datetime","sqlType":"INTEGER"}],"usage":"For connections.notion.querySql. Main schema name not queryable."},"type":"date"},"Last edited time":{"name":"Last edited time","type":"last_edited_time"},"Name":{"name":"Name","type":"title"},"Tags":{"name":"Tags","options":[{"color":"pink","name":"Team Meeting"},{"color":"green","name":"Leads Meeting"},{"color":"orange","name":"Knowledge Transfer"},{"color":"purple","name":"Planning"}],"type":"multi_select"},"Type":{"name":"Type","options":[{"color":"purple","name":"Update Meetings"},{"color":"red","name":"Leads Meetings"},{"color":"yellow","name":"Knowledge Transfer"}],"type":"select"}},"url":"collection://51c545d9-bbf0-4848-b12d-73187a9a89f8"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://51c545d9-bbf0-4848-b12d-73187a9a89f8" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Last edited time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was last edited.
	"date:Date Hosted:start" TEXT, -- ISO-8601 date or datetime string. Use the expanded property (date:<column_name>:start) to set this value.
	"date:Date Hosted:end" TEXT, -- ISO-8601 date or datetime string, can be empty. Must be NULL if the date is a single date, and must be present if the date is a range. Use the expanded property (date:<column_name>:end) to set this value.
	"date:Date Hosted:is_datetime" INTEGER, -- 1 if the date is a datetime, 0 if it is a date, NULL defaults to 0. Use the expanded property (date:<column_name>:is_datetime) to set this value.
	"Created" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Created by" TEXT,
	"Tags" TEXT, -- JSON array with zero or more of ["Team Meeting", "Leads Meeting", "Knowledge Transfer", "Planning"]
	"Name" TEXT,
	"Type" TEXT -- one of ["Update Meetings", "Leads Meetings", "Knowledge Transfer"]
)
</sqlite-table>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://eed90c0a-e732-4f34-9b47-11983029bf7f">
{"columnWidths":{"Created":200,"Date Hosted":200,"Name":416,"Tags":200},"dataSourceUrl":"collection://51c545d9-bbf0-4848-b12d-73187a9a89f8","displayProperties":["Name","Tags","Date Hosted","Created"],"name":"","type":"table"}
</view>
</views>](Electrical%20Team%20Meeting%20Minutes.md)