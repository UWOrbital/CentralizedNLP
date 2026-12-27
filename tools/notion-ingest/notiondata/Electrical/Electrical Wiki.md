---
title: "Electrical Wiki"
notion_id: "3d58a26d767780ac9274debf6bf0d35d"
notion_url: "https://app.notion.com/p/uworbital/3d58a26d767780ac9274debf6bf0d35d"
section: "Electrical"
path: "Electrical/Electrical Wiki.md"
---

[The title of this Database is: Electrical Wiki
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://3d58a26d-7677-80cf-91d3-000b8d048bcd" database-url="https://app.notion.com/p/3d58a26d767780ac9274debf6bf0d35d">
The title of this Data Source is: Electrical Wiki
The description of this Data Source is: The Electrical Wiki

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"default_page_template":"https://app.notion.com/p/3d58a26d7677803cb325dcc9c8658398","icon":"📔","name":"Electrical Wiki","schema":{"Category":{"name":"Category","options":[{"color":"orange","name":"Solar Panel"},{"color":"pink","name":"BMS"},{"color":"red","name":"EPS"},{"color":"purple","name":"ADCS"},{"color":"yellow","name":"Projects"},{"color":"gray","name":"Reference"},{"color":"green","name":"OBC"},{"color":"brown","name":"Comms"},{"color":"blue","name":"Payload"},{"color":"brown","name":"Miscellaneous"},{"color":"default","name":"Archive"},{"color":"green","name":"Ground Station"}],"type":"multi_select"},"Created by":{"name":"Created by","type":"created_by"},"Created time":{"name":"Created time","type":"created_time"},"Date":{"name":"Date","querySqlColumns":{"columns":[{"name":"date:Date:start","sqlType":"TEXT"},{"name":"date:Date:end","sqlType":"TEXT"},{"name":"date:Date:is_datetime","sqlType":"INTEGER"}],"usage":"For connections.notion.querySql. Main schema name not queryable."},"type":"date"},"Doc name":{"name":"Doc name","type":"title"},"Last edited by":{"name":"Last edited by","type":"last_edited_by"},"Last updated time":{"name":"Last updated time","type":"last_edited_time"},"Place":{"name":"Place","type":"place"}},"url":"collection://3d58a26d-7677-80cf-91d3-000b8d048bcd"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://3d58a26d-7677-80cf-91d3-000b8d048bcd" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Last edited by" TEXT,
	"date:Date:start" TEXT, -- ISO-8601 date or datetime string. Use the expanded property (date:<column_name>:start) to set this value.
	"date:Date:end" TEXT, -- ISO-8601 date or datetime string, can be empty. Must be NULL if the date is a single date, and must be present if the date is a range. Use the expanded property (date:<column_name>:end) to set this value.
	"date:Date:is_datetime" INTEGER, -- 1 if the date is a datetime, 0 if it is a date, NULL defaults to 0. Use the expanded property (date:<column_name>:is_datetime) to set this value.
	"Created time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Last updated time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was last edited.
	"Created by" TEXT,
	"Category" TEXT, -- JSON array with zero or more of ["Solar Panel", "BMS", "EPS", "ADCS", "Projects", "Reference", "OBC", "Comms", "Payload", "Miscellaneous", "Archive", "Ground Station"]
	"Place" TEXT,
	"Doc name" TEXT
)
</sqlite-table>

<templates>
<template id="3d58a26d-7677-803c-b325-dcc9c8658398" name="New doc" default="true"/>
</templates>

<page-layout>
{"main":[{"type":"cover"},{"type":"title","pinnedProperties":["Category","Created by"]},{"type":"discussions"},{"type":"editor"}],"sidebar":[{"type":"properties","properties":[{"property":"Created time"},{"property":"Last edited by"},{"property":"Last updated time"},{"property":"Date"},{"property":"Place"}]}]}
</page-layout>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://3d58a26d-7677-808b-8813-000cc3c77a91">
{"columnWidths":{"Category":200,"Created by":142,"Created time":206,"Date":200,"Doc name":385,"Last edited by":164,"Last updated time":222,"Place":200},"dataSourceUrl":"collection://3d58a26d-7677-80cf-91d3-000b8d048bcd","displayProperties":["Doc name","Category","Created by","Created time","Last edited by","Last updated time","Date","Place"],"groupBy":{"groupOrder":["ADCS","BMS","EPS","OBC","Projects","Reference","Solar Panel","Miscellaneous","Payload","Comms","Archive","Ground Station",null],"hiddenGroups":["Archive",null],"hideEmptyGroups":true,"property":"Category","propertyType":"multi_select","sort":{"type":"manual"}},"icon":"icons/archive_gray","name":"By Category","sorts":[{"direction":"ascending","property":"Category"}],"type":"table"}
</view>
<view url="view://3d68a26d-7677-805e-bd1c-000c4c5602d7">
{"columnWidths":{"Category":200,"Created by":142,"Created time":206,"Doc name":241,"Last edited by":164,"Last updated time":222},"dataSourceUrl":"collection://3d58a26d-7677-80cf-91d3-000b8d048bcd","displayProperties":["Doc name","Category","Created by","Created time","Last edited by","Last updated time","Date","Place"],"icon":"icons/star_gray","name":"All Docs","type":"table"}
</view>
<view url="view://3d68a26d-7677-8031-ad7f-000c0d761e05">
{"cardLayoutMode":"compact","dataSourceUrl":"collection://3d58a26d-7677-80cf-91d3-000b8d048bcd","displayProperties":["Doc name"],"fullWidthProperties":[],"groupBy":{"hideEmptyGroups":false,"property":"Category","propertyType":"multi_select","sort":{"type":"manual"}},"icon":"icons/photo-landscape_gray","name":"Gallery","type":"board"}
</view>
<view url="view://3d58a26d-7677-8001-b3be-000ca2ebad6f">
{"columnWidths":{"Category":168,"Doc name":280},"dataSourceUrl":"collection://3d58a26d-7677-80cf-91d3-000b8d048bcd","displayProperties":["Doc name","Category"],"icon":"icons/user_gray","name":"My Docs","simpleFilters":[{"filter":{"operator":"person_contains","property":"Created by","propertyType":"created_by","type":"property","value":{"type":"relative","value":"me"}},"id":"e8b236b0-6ac2-45d8-9f7c-c6f2d636d5c0"}],"type":"table"}
</view>
</views>](Electrical%20Wiki.md)