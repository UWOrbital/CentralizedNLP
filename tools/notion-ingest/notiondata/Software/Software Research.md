---
title: "Software Research"
notion_id: "3d78a26d7677807b8e4aeaa55684e509"
notion_url: "https://app.notion.com/p/uworbital/3d78a26d7677807b8e4aeaa55684e509"
section: "Software"
path: "Software/Software Research.md"
---

[The title of this Database is: Software Research
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://d3a8a26d-7677-8307-aea5-877073d59678" database-url="https://app.notion.com/p/3d78a26d7677807b8e4aeaa55684e509">
The title of this Data Source is: Software Research
The description of this Data Source is: STRICTLY for research docs only. For other docs use Wiki or Learning

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"default_page_template":"https://app.notion.com/p/e4a8a26d7677829f835201ab66ed860e","icon":"🔭","name":"Software Research","page_templates":[{"name":"Guide Template","url":"https://app.notion.com/p/cc58a26d767783f5985981c3881ea9b8"}],"schema":{"Author":{"name":"Author","type":"person"},"Category":{"name":"Category","options":[{"color":"blue","name":"Architecture"},{"color":"orange","name":"New Project Idea"}],"type":"multi_select"},"Created time":{"name":"Created time","type":"created_time"},"Doc name":{"name":"Doc name","type":"title"},"Last edited time":{"name":"Last edited time","type":"last_edited_time"},"Status":{"defaultOption":"Draft","groups":{"complete":[{"color":"green","name":"Published"},{"color":"brown","name":"Outdated"}],"in_progress":[{"color":"blue","name":"In Review"}],"to_do":[{"name":"Draft"}]},"name":"Status","type":"status"}},"url":"collection://d3a8a26d-7677-8307-aea5-877073d59678"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://d3a8a26d-7677-8307-aea5-877073d59678" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Last edited time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was last edited.
	"Author" TEXT, -- JSON array of zero or more user URLs
	"Category" TEXT, -- JSON array with zero or more of ["Architecture", "New Project Idea"]
	"Status" TEXT, -- one of ["Draft", "In Review", "Published", "Outdated"] Default: "Draft".
	"Created time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Doc name" TEXT
)
</sqlite-table>

<templates>
<template id="e4a8a26d-7677-829f-8352-01ab66ed860e" name="New document" default="true"/>
<template id="cc58a26d-7677-83f5-9859-81c3881ea9b8" name="Guide Template"/>
</templates>

<page-layout>
{"main":[{"type":"cover"},{"type":"title","pinnedProperties":["Author","Status","Category"]},{"type":"discussions"},{"type":"editor"}],"sidebar":[{"type":"properties","properties":[{"property":"Last edited time"},{"property":"Created time"}]}]}
</page-layout>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://80b8a26d-7677-823f-8b8e-88b204138af0">
{"columnWidths":{"Author":152,"Doc name":380,"Status":200},"dataSourceUrl":"collection://d3a8a26d-7677-8307-aea5-877073d59678","displayProperties":["Doc name","Author","Status"],"groupBy":{"groupOrder":["Architecture","MPPT",null],"hideEmptyGroups":false,"property":"Category","propertyType":"multi_select","sort":{"type":"manual"}},"icon":"icons/categories_gray","name":"Docs by Category","sorts":[{"direction":"descending","property":"Last edited time"}],"type":"table"}
</view>
<view url="view://0678a26d-7677-8357-9303-086a332f8b61">
{"dataSourceUrl":"collection://d3a8a26d-7677-8307-aea5-877073d59678","displayProperties":["Doc name","Category","Author","Last edited time"],"icon":"icons/print_gray","name":"Published Docs","simpleFilters":[{"filter":{"operator":"status_is","property":"Status","propertyType":"status","type":"property","value":{"type":"is_option","value":"Published"}},"id":"3f64b980-797e-4f1b-813c-cf1e187943c5"}],"sorts":[{"direction":"descending","property":"Last edited time"}],"type":"list"}
</view>
<view url="view://6918a26d-7677-82a5-b794-886c7a5c0e74">
{"columnWidths":{"Author":152,"Category":139,"Created time":200,"Doc name":380,"Last edited time":176,"Status":130},"dataSourceUrl":"collection://d3a8a26d-7677-8307-aea5-877073d59678","displayProperties":["Doc name","Author","Status","Category","Created time","Last edited time"],"icon":"icons/star_gray","name":"All Docs","sorts":[{"direction":"descending","property":"Last edited time"}],"type":"table"}
</view>
<view url="view://d228a26d-7677-8201-ac2d-08a1c43c981f">
{"columnWidths":{"Author":141,"Category":141,"Doc name":380,"Last edited time":150,"Status":132},"dataSourceUrl":"collection://d3a8a26d-7677-8307-aea5-877073d59678","displayProperties":["Doc name","Category","Status","Author","Last edited time"],"icon":"icons/history_gray","name":"Recently Edited","sorts":[{"direction":"descending","property":"Last edited time"}],"type":"table"}
</view>
<view url="view://9768a26d-7677-822e-874c-88fa4bc2e254">
{"columnWidths":{"Category":134,"Doc name":380,"Last edited time":173,"Status":156},"dataSourceUrl":"collection://d3a8a26d-7677-8307-aea5-877073d59678","displayProperties":["Doc name","Category","Status","Last edited time"],"icon":"icons/user-circle-filled_gray","name":"My Docs","simpleFilters":[{"filter":{"operator":"person_contains","property":"Author","propertyType":"person","type":"property","value":{"type":"relative","value":"me"}},"id":"fa8f09f6-dee1-4aee-8cb8-004cb559d736"}],"sorts":[{"direction":"descending","property":"Last edited time"}],"type":"table"}
</view>
</views>](Software%20Research.md)