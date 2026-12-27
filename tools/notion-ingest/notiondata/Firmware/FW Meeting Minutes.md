---
title: "FW Meeting Minutes"
notion_id: "99b1ff505d354a41ad42604ed2a3f10b"
notion_url: "https://app.notion.com/p/uworbital/99b1ff505d354a41ad42604ed2a3f10b"
section: "Firmware"
path: "Firmware/FW Meeting Minutes.md"
---

[The title of this Database is: FW Meeting Minutes
<ancestor-path></ancestor-path>
Here are the Database's Data Sources:
You can use the "fetch" tool on the URL of any Data Source to see its full schema configuration.
<data-sources>
<data-source url="collection://87292396-72e3-42db-907b-09c9364c2705" database-url="https://app.notion.com/p/99b1ff505d354a41ad42604ed2a3f10b">
The title of this Data Source is: FW Meeting Minutes

Here is the database's configurable state:
Properties with `readOnly: true` are synced or system-managed. Do not try to update their values with page update tools.
<data-source-state>
{"icon":"📝","name":"FW Meeting Minutes","page_templates":[{"name":"@Today Meeting Minutes","url":"https://app.notion.com/p/3e38a26d767780d79ebbc1c882c8ad65"}],"schema":{"Created time":{"name":"Created time","type":"created_time"},"Name":{"name":"Name","type":"title"},"Term":{"name":"Term","options":[{"color":"blue","name":"W24"},{"color":"default","name":"F23"},{"color":"orange","name":"S23"},{"color":"green","name":"W23"},{"color":"purple","name":"F22"},{"color":"red","name":"S22"},{"color":"brown","name":"W22"},{"color":"pink","name":"F21"},{"color":"gray","name":"S21"},{"color":"yellow","name":"S24"},{"color":"orange","name":"F24"},{"color":"blue","name":"W25"},{"color":"yellow","name":"S25"},{"color":"green","name":"F25"},{"color":"blue","name":"W26"},{"color":"brown","name":"S26"},{"color":"orange","name":"F26"}],"type":"select"}},"url":"collection://87292396-72e3-42db-907b-09c9364c2705"}
</data-source-state>

Here is the SQLite table definition for this data source.
<sqlite-table>
CREATE TABLE IF NOT EXISTS "collection://87292396-72e3-42db-907b-09c9364c2705" (
	url TEXT UNIQUE,
	createdTime TEXT, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Created time" TEXT NOT NULL, -- ISO-8601 datetime string, automatically set. This is the canonical time for when the page was created.
	"Term" TEXT, -- one of ["W24", "F23", "S23", "W23", "F22", "S22", "W22", "F21", "S21", "S24", "F24", "W25", "S25", "F25", "W26", "S26", "F26"]
	"Name" TEXT
)
</sqlite-table>

<templates>
<template id="3e38a26d-7677-80d7-9ebb-c1c882c8ad65" name="@Today Meeting Minutes"/>
</templates>
</data-source>
</data-sources>
Here are the Database's Views:
You can use the "fetch" tool on the URL of any View to see its full configuration.
<views>
<view url="view://2c5bc286-039d-494a-8bdf-61a487529fff">
{"dataSourceUrl":"collection://87292396-72e3-42db-907b-09c9364c2705","defaultPageTemplate":"https://app.notion.com/p/75206f60625a4e6ea9cecf600e62367e","displayProperties":["Name","Created time","Term"],"name":"List view","sorts":[{"direction":"descending","property":"Created time"}],"type":"list"}
</view>
<view url="view://3fafb1bd-84b7-404e-8ce4-8b39050129ea">
{"dataSourceUrl":"collection://87292396-72e3-42db-907b-09c9364c2705","displayProperties":["Name","Created time","Term"],"name":"","type":"table"}
</view>
<view url="view://6f7efa3a-a888-4252-a3f6-12e578ed8fbc">
{"dataSourceUrl":"collection://87292396-72e3-42db-907b-09c9364c2705","displayProperties":["Name","Created time","Term"],"name":"","type":"table"}
</view>
</views>](FW%20Meeting%20Minutes.md)