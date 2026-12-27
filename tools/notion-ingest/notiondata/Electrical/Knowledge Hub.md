---
title: "Knowledge Hub"
notion_id: "3d68a26d76778047848eefcac38e31dc"
notion_url: "https://app.notion.com/p/uworbital/3d68a26d76778047848eefcac38e31dc"
section: "Electrical"
path: "Electrical/Knowledge Hub.md"
---

[The title of this Database is: Knowledge Hub
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://3d68a26d-7677-80d7-affe-000bd1d28976" database-url="https://app.notion.com/p/3d68a26d76778047848eefcac38e31dc">
The title of this Data Source is: Knowledge Hub
The description of this Data Source is: Create and collaborate on documents in one place.

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"default_page_template":"https://app.notion.com/p/3d68a26d767780849a9ffc0e546f5431","icon":"📕","name":"Knowledge Hub","schema":{"Category":{"name":"Category","options":[],"type":"multi_select"},"Created by":{"name":"Created by","type":"created_by"},"Created time":{"name":"Created time","type":"created_time"},"Doc name":{"name":"Doc name","type":"title"},"Last edited by":{"name":"Last edited by","type":"last_edited_by"},"Last updated time":{"name":"Last updated time","type":"last_edited_time"}},"url":"collection://3d68a26d-7677-80d7-affe-000bd1d28976"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://3d68a26d-7677-80d7-affe-000bd1d28976" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Last updated time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was last edited.
	"Category" TEXT, -- JSON array with zero or more of []
	"Created time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Created by" TEXT,
	"Last edited by" TEXT,
	"Doc name" TEXT
)
</sqlite-table>

<templates>
<template id="3d68a26d-7677-8084-9a9f-fc0e546f5431" name="New doc" default="true"/>
</templates>

<page-layout>
{"main":[{"type":"cover"},{"type":"title","pinnedProperties":["Category","Created by"]},{"type":"discussions"},{"type":"editor"}],"sidebar":[{"type":"properties"}]}
</page-layout>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://3d68a26d-7677-8012-8ca3-000cc8e5264d">
{"columnWidths":{"Category":200,"Created by":142,"Created time":206,"Doc name":241,"Last edited by":164,"Last updated time":222},"dataSourceUrl":"collection://3d68a26d-7677-80d7-affe-000bd1d28976","displayProperties":["Doc name","Category","Created by","Created time","Last edited by","Last updated time"],"icon":"icons/star_gray","name":"All Docs","type":"table"}
</view>
<view url="view://3d68a26d-7677-8034-8f25-000c1806701e">
{"columnWidths":{"Category":168,"Doc name":280},"dataSourceUrl":"collection://3d68a26d-7677-80d7-affe-000bd1d28976","displayProperties":["Doc name","Category"],"icon":"icons/user_gray","name":"My Docs","simpleFilters":[{"filter":{"operator":"person_contains","property":"Created by","propertyType":"created_by","type":"property","value":{"type":"relative","value":"me"}},"id":"e8b236b0-6ac2-45d8-9f7c-c6f2d636d5c0"}],"type":"table"}
</view>
<view url="view://3d68a26d-7677-8007-8828-000cb6ff8eeb">
{"columnWidths":{"Category":200,"Created by":142,"Created time":206,"Doc name":241,"Last edited by":164,"Last updated time":222},"dataSourceUrl":"collection://3d68a26d-7677-80d7-affe-000bd1d28976","displayProperties":["Doc name","Category","Created by","Created time","Last edited by","Last updated time"],"groupBy":{"hideEmptyGroups":true,"property":"Category","propertyType":"multi_select","sort":{"type":"manual"}},"icon":"icons/archive_gray","name":"By Category","type":"table"}
</view>
</views>](Knowledge%20Hub.md)