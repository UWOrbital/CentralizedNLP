---
title: "SW Meeting Minutes"
notion_id: "3d78a26d767780a88ac3e760c71eefbf"
notion_url: "https://app.notion.com/p/uworbital/3d78a26d767780a88ac3e760c71eefbf"
section: "Software"
path: "Software/SW Meeting Minutes.md"
---

[The title of this Database is: SW Meeting Minutes
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://b198a26d-7677-83cc-b2e4-871b96925d2f" database-url="https://app.notion.com/p/3d78a26d767780a88ac3e760c71eefbf">
The title of this Data Source is: SW Meeting Minutes

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"default_page_template":"https://app.notion.com/p/3d78a26d767780058d36e0679131e0b8","icon":"📝","name":"SW Meeting Minutes","schema":{"Created time":{"name":"Created time","type":"created_time"},"Name":{"name":"Name","type":"title"},"Term":{"name":"Term","options":[{"color":"blue","name":"W24"},{"color":"default","name":"F23"},{"color":"orange","name":"S23"},{"color":"green","name":"W23"},{"color":"purple","name":"F22"},{"color":"red","name":"S22"},{"color":"brown","name":"W22"},{"color":"pink","name":"F21"},{"color":"gray","name":"S21"},{"color":"yellow","name":"S24"},{"color":"orange","name":"F24"},{"color":"blue","name":"W25"},{"color":"yellow","name":"S25"},{"color":"green","name":"F25"},{"color":"blue","name":"W26"},{"color":"brown","name":"S26"}],"type":"select"}},"url":"collection://b198a26d-7677-83cc-b2e4-871b96925d2f"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://b198a26d-7677-83cc-b2e4-871b96925d2f" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Created time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Term" TEXT, -- one of ["W24", "F23", "S23", "W23", "F22", "S22", "W22", "F21", "S21", "S24", "F24", "W25", "S25", "F25", "W26", "S26"]
	"Name" TEXT
)
</sqlite-table>

<templates>
<template id="3d78a26d-7677-8005-8d36-e0679131e0b8" name="New page" default="true"/>
</templates>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://b398a26d-7677-8358-b726-0811f164773e">
{"dataSourceUrl":"collection://b198a26d-7677-83cc-b2e4-871b96925d2f","defaultPageTemplate":"https://app.notion.com/p/3d78a26d767780058d36e0679131e0b8","displayProperties":["Name","Created time","Term"],"icon":"icons/document_gray","name":"Minutes","sorts":[{"direction":"descending","property":"Created time"}],"type":"list"}
</view>
<view url="view://56e8a26d-7677-821c-b4e8-88b6d4aa9056">
{"dataSourceUrl":"collection://b198a26d-7677-83cc-b2e4-871b96925d2f","displayProperties":["Name","Created time","Term"],"name":"","type":"table"}
</view>
</views>](SW%20Meeting%20Minutes.md)