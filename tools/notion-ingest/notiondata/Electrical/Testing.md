---
title: "Testing"
notion_id: "3d68a26d7677802d95c7cb2d6f20ed8a"
notion_url: "https://app.notion.com/p/uworbital/3d68a26d7677802d95c7cb2d6f20ed8a"
section: "Electrical"
path: "Electrical/Testing.md"
---

[The title of this Database is: Testing
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://3d68a26d-7677-807b-b34e-000b876cc16b" database-url="https://app.notion.com/p/3d68a26d7677802d95c7cb2d6f20ed8a">
The title of this Data Source is: Testing
The description of this Data Source is: Create and collaborate on documents in one place.

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"default_page_template":"https://app.notion.com/p/3d68a26d76778000b74ce62319e7a56a","icon":"🚩","name":"Testing","schema":{"Category":{"name":"Category","options":[{"color":"orange","name":"TEMPLATE"},{"color":"yellow","name":"Comms"},{"color":"purple","name":"EPS"},{"color":"default","name":"Payload"},{"color":"blue","name":"Solar Panel"},{"color":"brown","name":"OBC"},{"color":"green","name":"BMS"}],"type":"multi_select"},"Created by":{"name":"Created by","type":"created_by"},"Created time":{"name":"Created time","type":"created_time"},"Doc name":{"name":"Doc name","type":"title"},"Last edited by":{"name":"Last edited by","type":"last_edited_by"},"Last updated time":{"name":"Last updated time","type":"last_edited_time"}},"url":"collection://3d68a26d-7677-807b-b34e-000b876cc16b"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://3d68a26d-7677-807b-b34e-000b876cc16b" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Last edited by" TEXT,
	"Last updated time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was last edited.
	"Created time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Category" TEXT, -- JSON array with zero or more of ["TEMPLATE", "Comms", "EPS", "Payload", "Solar Panel", "OBC", "BMS"]
	"Created by" TEXT,
	"Doc name" TEXT
)
</sqlite-table>

<templates>
<template id="3d68a26d-7677-8000-b74c-e62319e7a56a" name="New doc" default="true"/>
</templates>

<page-layout>
{"main":[{"type":"cover"},{"type":"title","pinnedProperties":["Category","Created by"]},{"type":"discussions"},{"type":"editor"}],"sidebar":[{"type":"properties"}]}
</page-layout>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://3d68a26d-7677-8007-b52c-000c2b722494">
{"columnWidths":{"Category":200,"Created by":142,"Created time":206,"Doc name":241,"Last edited by":164,"Last updated time":222},"dataSourceUrl":"collection://3d68a26d-7677-807b-b34e-000b876cc16b","displayProperties":["Doc name","Category","Created by","Created time","Last edited by","Last updated time"],"icon":"icons/star_gray","name":"All Docs","type":"table"}
</view>
<view url="view://3d68a26d-7677-805d-b829-000cfedc2e2c">
{"columnWidths":{"Category":168,"Doc name":280},"dataSourceUrl":"collection://3d68a26d-7677-807b-b34e-000b876cc16b","displayProperties":["Doc name","Category"],"icon":"icons/user_gray","name":"My Docs","simpleFilters":[{"filter":{"operator":"person_contains","property":"Created by","propertyType":"created_by","type":"property","value":{"type":"relative","value":"me"}},"id":"e8b236b0-6ac2-45d8-9f7c-c6f2d636d5c0"}],"type":"table"}
</view>
<view url="view://3d68a26d-7677-807d-afcb-000c048541b7">
{"columnWidths":{"Category":200,"Created by":142,"Created time":206,"Doc name":241,"Last edited by":164,"Last updated time":222},"dataSourceUrl":"collection://3d68a26d-7677-807b-b34e-000b876cc16b","displayProperties":["Doc name","Category","Created by","Created time","Last edited by","Last updated time"],"groupBy":{"hideEmptyGroups":true,"property":"Category","propertyType":"multi_select","sort":{"type":"manual"}},"icon":"icons/archive_gray","name":"By Category","type":"table"}
</view>
</views>](Testing.md)