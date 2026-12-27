---
title: "Firmware Learning"
notion_id: "3d78a26d76778087bfaccb5267d9033f"
notion_url: "https://app.notion.com/p/uworbital/3d78a26d76778087bfaccb5267d9033f"
section: "Firmware"
path: "Firmware/Firmware Learning.md"
---

[The title of this Database is: Firmware Learning
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://3d78a26d-7677-8067-a4b7-000b531afde9" database-url="https://app.notion.com/p/3d78a26d76778087bfaccb5267d9033f">
The title of this Data Source is: Firmware Learning
The description of this Data Source is: STRICTLY for learning resources. For other docs refer to Research or Wiki

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"default_page_template":"https://app.notion.com/p/3d78a26d767780cd9c38f7de56fa4df8","icon":"✏️","name":"Firmware Learning","page_templates":[{"name":"Guide Template","url":"https://app.notion.com/p/3d78a26d767780788607fda64fe68498"}],"schema":{"Author":{"name":"Author","type":"person"},"Category":{"name":"Category","options":[{"color":"blue","name":"Architecture"},{"color":"default","name":"Power"},{"color":"yellow","name":"How-to"},{"color":"purple","name":"Workshops"},{"color":"green","name":"Guide"},{"color":"orange","name":"Review"},{"color":"gray","name":"Resources"}],"type":"multi_select"},"Created time":{"name":"Created time","type":"created_time"},"Doc name":{"name":"Doc name","type":"title"},"Last edited time":{"name":"Last edited time","type":"last_edited_time"},"Status":{"defaultOption":"Draft","groups":{"complete":[{"color":"green","name":"Published"},{"color":"brown","name":"Outdated"}],"in_progress":[{"color":"blue","name":"In Review"}],"to_do":[{"name":"Draft"}]},"name":"Status","type":"status"}},"url":"collection://3d78a26d-7677-8067-a4b7-000b531afde9"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://3d78a26d-7677-8067-a4b7-000b531afde9" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Created time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Last edited time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was last edited.
	"Status" TEXT, -- one of ["Draft", "In Review", "Published", "Outdated"] Default: "Draft".
	"Author" TEXT, -- JSON array of zero or more user URLs
	"Category" TEXT, -- JSON array with zero or more of ["Architecture", "Power", "How-to", "Workshops", "Guide", "Review", "Resources"]
	"Doc name" TEXT
)
</sqlite-table>

<templates>
<template id="3d78a26d-7677-80cd-9c38-f7de56fa4df8" name="New document" default="true"/>
<template id="3d78a26d-7677-8078-8607-fda64fe68498" name="Guide Template"/>
</templates>

<page-layout>
{"main":[{"type":"cover"},{"type":"title","pinnedProperties":["Author","Status","Category"]},{"type":"discussions"},{"type":"editor"}],"sidebar":[{"type":"properties","properties":[{"property":"Last edited time"},{"property":"Created time"}]}]}
</page-layout>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://3d78a26d-7677-80d2-8ded-000c0a3c6028">
{"columnWidths":{"Author":152,"Doc name":380,"Status":200},"dataSourceUrl":"collection://3d78a26d-7677-8067-a4b7-000b531afde9","displayProperties":["Doc name","Author","Status"],"groupBy":{"groupOrder":["How-to","Guide","Workshops","Architecture","Power","Review","Resources",null],"hideEmptyGroups":false,"property":"Category","propertyType":"multi_select","sort":{"type":"manual"}},"icon":"icons/categories_gray","name":"Docs by Category","sorts":[{"direction":"descending","property":"Last edited time"}],"type":"table"}
</view>
<view url="view://3d78a26d-7677-80ca-a74c-000c8240431d">
{"dataSourceUrl":"collection://3d78a26d-7677-8067-a4b7-000b531afde9","displayProperties":["Doc name","Category","Author","Last edited time"],"icon":"icons/print_gray","name":"Published Docs","simpleFilters":[{"filter":{"operator":"status_is","property":"Status","propertyType":"status","type":"property","value":{"type":"is_option","value":"Published"}},"id":"3f64b980-797e-4f1b-813c-cf1e187943c5"}],"sorts":[{"direction":"descending","property":"Last edited time"}],"type":"list"}
</view>
<view url="view://3d78a26d-7677-80b1-9c36-000c7a1257cb">
{"columnWidths":{"Author":152,"Category":139,"Created time":200,"Doc name":380,"Last edited time":176,"Status":130},"dataSourceUrl":"collection://3d78a26d-7677-8067-a4b7-000b531afde9","displayProperties":["Doc name","Author","Status","Category","Created time","Last edited time"],"icon":"icons/star_gray","name":"All Docs","sorts":[{"direction":"descending","property":"Last edited time"}],"type":"table"}
</view>
<view url="view://3d78a26d-7677-8087-a65f-000c3a5a7407">
{"columnWidths":{"Author":141,"Category":141,"Doc name":380,"Last edited time":150,"Status":132},"dataSourceUrl":"collection://3d78a26d-7677-8067-a4b7-000b531afde9","displayProperties":["Doc name","Category","Status","Author","Last edited time"],"icon":"icons/history_gray","name":"Recently Edited","sorts":[{"direction":"descending","property":"Last edited time"}],"type":"table"}
</view>
<view url="view://3d78a26d-7677-808e-8f7a-000c44b463cf">
{"columnWidths":{"Category":134,"Doc name":380,"Last edited time":173,"Status":156},"dataSourceUrl":"collection://3d78a26d-7677-8067-a4b7-000b531afde9","displayProperties":["Doc name","Category","Status","Last edited time"],"icon":"icons/user-circle-filled_gray","name":"My Docs","simpleFilters":[{"filter":{"operator":"person_contains","property":"Author","propertyType":"person","type":"property","value":{"type":"relative","value":"me"}},"id":"fa8f09f6-dee1-4aee-8cb8-004cb559d736"}],"sorts":[{"direction":"descending","property":"Last edited time"}],"type":"table"}
</view>
</views>](Firmware%20Learning.md)