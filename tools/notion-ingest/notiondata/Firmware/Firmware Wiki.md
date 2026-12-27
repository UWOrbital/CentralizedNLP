---
title: "Firmware Wiki"
notion_id: "3d78a26d767780cca890f4a97740be57"
notion_url: "https://app.notion.com/p/uworbital/3d78a26d767780cca890f4a97740be57"
section: "Firmware"
path: "Firmware/Firmware Wiki.md"
---

[The title of this Database is: Firmware Wiki
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://3d78a26d-7677-80b6-953d-000b7ad6abd3" database-url="https://app.notion.com/p/3d78a26d767780cca890f4a97740be57">
The title of this Data Source is: Firmware Wiki
The description of this Data Source is: STRICTLY all things relating to the codebase and architecture. Use the Education or Research pages for all else

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"default_page_template":"https://app.notion.com/p/3d78a26d767780e8a406f1fd00e8ec54","icon":"📔","name":"Firmware Wiki","page_templates":[{"name":"Guide Template","url":"https://app.notion.com/p/3d78a26d767780b3a3d9f494ce27a60e"}],"schema":{"Author":{"name":"Author","type":"person"},"Category":{"name":"Category","options":[{"color":"orange","name":"Best Practices"},{"color":"blue","name":"Architecture"},{"color":"brown","name":"Comms"},{"color":"red","name":"Power"},{"color":"default","name":"CDH"},{"color":"green","name":"General"},{"color":"gray","name":"Guide"},{"color":"yellow","name":"Bug Tracking"},{"color":"pink","name":"Bootloader"},{"color":"purple","name":"Payload"},{"color":"pink","name":"Driver"},{"color":"blue","name":"OTA"}],"type":"multi_select"},"Doc name":{"name":"Doc name","type":"title"},"Last edited time":{"name":"Last edited time","type":"last_edited_time"},"Status":{"defaultOption":"Draft","groups":{"complete":[{"color":"green","name":"Published"},{"color":"brown","name":"Outdated"}],"in_progress":[{"color":"blue","name":"In Review"}],"to_do":[{"name":"Draft"}]},"name":"Status","type":"status"}},"url":"collection://3d78a26d-7677-80b6-953d-000b7ad6abd3"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://3d78a26d-7677-80b6-953d-000b7ad6abd3" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Status" TEXT, -- one of ["Draft", "In Review", "Published", "Outdated"] Default: "Draft".
	"Author" TEXT, -- JSON array of zero or more user URLs
	"Last edited time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was last edited.
	"Category" TEXT, -- JSON array with zero or more of ["Best Practices", "Architecture", "Comms", "Power", "CDH", "General", "Guide", "Bug Tracking", "Bootloader", "Payload", "Driver", "OTA"]
	"Doc name" TEXT
)
</sqlite-table>

<templates>
<template id="3d78a26d-7677-80e8-a406-f1fd00e8ec54" name="New document" default="true"/>
<template id="3d78a26d-7677-80b3-a3d9-f494ce27a60e" name="Guide Template"/>
</templates>

<page-layout>
{"main":[{"type":"cover"},{"type":"title","pinnedProperties":["Author","Status","Category"]},{"type":"discussions"},{"type":"editor"}],"sidebar":[{"type":"properties"}]}
</page-layout>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://3d78a26d-7677-8089-b887-000cf0842e68">
{"columnWidths":{"Author":152,"Doc name":380,"Status":200},"dataSourceUrl":"collection://3d78a26d-7677-80b6-953d-000b7ad6abd3","displayProperties":["Doc name","Author","Status"],"groupBy":{"groupOrder":["Architecture","Best Practices","Guide","Bootloader","Bug Tracking","CDH","Comms","Driver","General","Payload","Power",null,"OTA"],"hideEmptyGroups":false,"property":"Category","propertyType":"multi_select","sort":{"type":"manual"}},"icon":"icons/categories_gray","name":"Docs by Category","sorts":[{"direction":"descending","property":"Last edited time"}],"type":"table"}
</view>
<view url="view://3d78a26d-7677-8010-ba1b-000c7bfad58e">
{"dataSourceUrl":"collection://3d78a26d-7677-80b6-953d-000b7ad6abd3","displayProperties":["Doc name","Category","Author","Last edited time"],"icon":"icons/print_gray","name":"Published Docs","simpleFilters":[{"filter":{"operator":"status_is","property":"Status","propertyType":"status","type":"property","value":{"type":"is_option","value":"Published"}},"id":"3f64b980-797e-4f1b-813c-cf1e187943c5"}],"sorts":[{"direction":"descending","property":"Last edited time"}],"type":"list"}
</view>
<view url="view://3d78a26d-7677-8005-9226-000c5f357e55">
{"columnWidths":{"Author":152,"Category":139,"Doc name":380,"Last edited time":176,"Status":130},"dataSourceUrl":"collection://3d78a26d-7677-80b6-953d-000b7ad6abd3","displayProperties":["Doc name","Author","Status","Category","Last edited time"],"icon":"icons/star_gray","name":"All Docs","sorts":[{"direction":"descending","property":"Last edited time"}],"type":"table"}
</view>
<view url="view://3d78a26d-7677-80d2-abb7-000c5af6a35d">
{"columnWidths":{"Author":141,"Category":141,"Doc name":380,"Last edited time":150,"Status":132},"dataSourceUrl":"collection://3d78a26d-7677-80b6-953d-000b7ad6abd3","displayProperties":["Doc name","Category","Status","Author","Last edited time"],"icon":"icons/history_gray","name":"Recently Edited","sorts":[{"direction":"descending","property":"Last edited time"}],"type":"table"}
</view>
<view url="view://3d78a26d-7677-804f-b5b5-000c072cdc41">
{"columnWidths":{"Category":134,"Doc name":380,"Last edited time":173,"Status":156},"dataSourceUrl":"collection://3d78a26d-7677-80b6-953d-000b7ad6abd3","displayProperties":["Doc name","Category","Status","Last edited time"],"icon":"icons/user-circle-filled_gray","name":"My Docs","simpleFilters":[{"filter":{"operator":"person_contains","property":"Author","propertyType":"person","type":"property","value":{"type":"relative","value":"me"}},"id":"fa8f09f6-dee1-4aee-8cb8-004cb559d736"}],"sorts":[{"direction":"descending","property":"Last edited time"}],"type":"table"}
</view>
</views>](Firmware%20Wiki.md)