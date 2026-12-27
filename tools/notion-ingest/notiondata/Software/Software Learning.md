---
title: "Software Learning"
notion_id: "3d78a26d7677800ca5c0cc6bce14a64f"
notion_url: "https://app.notion.com/p/uworbital/3d78a26d7677800ca5c0cc6bce14a64f"
section: "Software"
path: "Software/Software Learning.md"
---

[The title of this Database is: Software Learning
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://e418a26d-7677-82b8-b853-87f36aa12b02" database-url="https://app.notion.com/p/3d78a26d7677800ca5c0cc6bce14a64f">
The title of this Data Source is: Software Learning
The description of this Data Source is: STRICTLY for learning resources. For other docs refer to Research or Wiki

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"default_page_template":"https://app.notion.com/p/dea8a26d767783cfb890013c7be25511","icon":"✏️","name":"Software Learning","page_templates":[{"name":"Guide Template","url":"https://app.notion.com/p/6248a26d7677832a84d401aa53cb6902"}],"schema":{"Author":{"name":"Author","type":"person"},"Category":{"name":"Category","options":[{"color":"blue","name":"Architecture"},{"color":"yellow","name":"How-to"},{"color":"purple","name":"Workshops"},{"color":"green","name":"Guide"},{"color":"orange","name":"Review"},{"color":"gray","name":"Resources"}],"type":"multi_select"},"Created time":{"name":"Created time","type":"created_time"},"Doc name":{"name":"Doc name","type":"title"},"Last edited time":{"name":"Last edited time","type":"last_edited_time"},"Status":{"defaultOption":"Draft","groups":{"complete":[{"color":"green","name":"Published"},{"color":"brown","name":"Outdated"}],"in_progress":[{"color":"blue","name":"In Review"}],"to_do":[{"name":"Draft"}]},"name":"Status","type":"status"}},"url":"collection://e418a26d-7677-82b8-b853-87f36aa12b02"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://e418a26d-7677-82b8-b853-87f36aa12b02" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Created time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Last edited time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was last edited.
	"Status" TEXT, -- one of ["Draft", "In Review", "Published", "Outdated"] Default: "Draft".
	"Author" TEXT, -- JSON array of zero or more user URLs
	"Category" TEXT, -- JSON array with zero or more of ["Architecture", "How-to", "Workshops", "Guide", "Review", "Resources"]
	"Doc name" TEXT
)
</sqlite-table>

<templates>
<template id="dea8a26d-7677-83cf-b890-013c7be25511" name="New document" default="true"/>
<template id="6248a26d-7677-832a-84d4-01aa53cb6902" name="Guide Template"/>
</templates>

<page-layout>
{"main":[{"type":"cover"},{"type":"title","pinnedProperties":["Author","Status","Category"]},{"type":"discussions"},{"type":"editor"}],"sidebar":[{"type":"properties","properties":[{"property":"Last edited time"},{"property":"Created time"}]}]}
</page-layout>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://4008a26d-7677-82bf-a611-0895b753a1b9">
{"columnWidths":{"Author":152,"Doc name":380,"Status":200},"dataSourceUrl":"collection://e418a26d-7677-82b8-b853-87f36aa12b02","displayProperties":["Doc name","Author","Status"],"groupBy":{"groupOrder":["How-to","Guide","Workshops","Architecture","Power","Review","Resources",null],"hideEmptyGroups":false,"property":"Category","propertyType":"multi_select","sort":{"type":"manual"}},"icon":"icons/categories_gray","name":"Docs by Category","sorts":[{"direction":"descending","property":"Last edited time"}],"type":"table"}
</view>
<view url="view://2388a26d-7677-8285-935c-0826745356e5">
{"dataSourceUrl":"collection://e418a26d-7677-82b8-b853-87f36aa12b02","displayProperties":["Doc name","Category","Author","Last edited time"],"icon":"icons/print_gray","name":"Published Docs","simpleFilters":[{"filter":{"operator":"status_is","property":"Status","propertyType":"status","type":"property","value":{"type":"is_option","value":"Published"}},"id":"3f64b980-797e-4f1b-813c-cf1e187943c5"}],"sorts":[{"direction":"descending","property":"Last edited time"}],"type":"list"}
</view>
<view url="view://81a8a26d-7677-837d-b1de-089e10b514bf">
{"columnWidths":{"Author":152,"Category":139,"Created time":200,"Doc name":380,"Last edited time":176,"Status":130},"dataSourceUrl":"collection://e418a26d-7677-82b8-b853-87f36aa12b02","displayProperties":["Doc name","Author","Status","Category","Created time","Last edited time"],"icon":"icons/star_gray","name":"All Docs","sorts":[{"direction":"descending","property":"Last edited time"}],"type":"table"}
</view>
<view url="view://f468a26d-7677-826e-9faa-882de669aeaa">
{"columnWidths":{"Author":141,"Category":141,"Doc name":380,"Last edited time":150,"Status":132},"dataSourceUrl":"collection://e418a26d-7677-82b8-b853-87f36aa12b02","displayProperties":["Doc name","Category","Status","Author","Last edited time"],"icon":"icons/history_gray","name":"Recently Edited","sorts":[{"direction":"descending","property":"Last edited time"}],"type":"table"}
</view>
<view url="view://d378a26d-7677-8297-b964-084bd939fb1c">
{"columnWidths":{"Category":134,"Doc name":380,"Last edited time":173,"Status":156},"dataSourceUrl":"collection://e418a26d-7677-82b8-b853-87f36aa12b02","displayProperties":["Doc name","Category","Status","Last edited time"],"icon":"icons/user-circle-filled_gray","name":"My Docs","simpleFilters":[{"filter":{"operator":"person_contains","property":"Author","propertyType":"person","type":"property","value":{"type":"relative","value":"me"}},"id":"fa8f09f6-dee1-4aee-8cb8-004cb559d736"}],"sorts":[{"direction":"descending","property":"Last edited time"}],"type":"table"}
</view>
</views>](Software%20Learning.md)