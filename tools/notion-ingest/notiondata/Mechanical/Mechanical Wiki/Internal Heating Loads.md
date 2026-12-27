---
title: "Internal Heating Loads"
notion_id: "29458250b28048d7b6f2bc934e2a9835"
notion_url: "https://app.notion.com/p/uworbital/29458250b28048d7b6f2bc934e2a9835"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Internal Heating Loads.md"
---

<span color="orange">By: Edwin Giang</span>

<span color="orange">Date: 2022-12-06</span>

<callout icon="❗" color="gray_bg">
Please check the data of when this document was last updated, as there may be new information constantly being added
</callout>

---

<table-of-contents color="gray" />

---

<h1 color="green_bg">
Introduction
</h1>

<ul>
<li>
This document is meant to summarize and outline all the internal heating load inputs so that they can be inputted into Thermal Simulations in NX SST. 
</li>
<li>
For all components in this document, the WORST CASE was assumed

- These data points were taken from the EPS power budget to determine how much power each component was drawing
  - [https://docs.google.com/spreadsheets/d/1Kx6KQZeo9fR0OttRljEhe\_UJLBIXrU8Ha26EsVlQhu0/edit#gid=0](https://docs.google.com/spreadsheets/d/1Kx6KQZeo9fR0OttRljEhe_UJLBIXrU8Ha26EsVlQhu0/edit#gid=0)
- Average power is not used, rather operating power was used
</li>
<li>
As of 2022-12-06, the model that is being used is 20-M300-A6 which contains 6 PCBs

- The order of the internal heating load inputs should flow from the top of the PCB stack towards the reaction wheels
</li>
</ul>

<h1 color="orange_bg">
Internal Heating Loads
</h1>

- Below lists all the heating loads for all electrical components
  - NOTE: For some components, data could not be acquired, conservative estimates were used

<table header-row="true">
<colgroup>
<col width="174.5" />
<col width="174.5" />
<col width="174.5" />
<col width="174.5" />
</colgroup>
<tr>
<td>
Component
</td>
<td>
Number of Components
</td>
<td>
Dissipation (mW)
</td>
<td>
Maximum Temperature (C)
</td>
</tr>
<tr>
<td>
IMU + Gyro
</td>
<td>
1
</td>
<td>
12.87
</td>
<td>
85
</td>
</tr>
<tr>
<td>
ADCS PCB
</td>
<td>
2
</td>
<td>
1000
</td>
<td>
55
</td>
</tr>
<tr>
<td>
Comms PCB
</td>
<td>
1
</td>
<td>
3350
</td>
<td>
55
</td>
</tr>
<tr>
<td>
EPS PCB
</td>
<td>
1
</td>
<td>
4000
</td>
<td>
55
</td>
</tr>
<tr>
<td>
Payload PCB
</td>
<td>
1
</td>
<td>
1000
</td>
<td>
55
</td>
</tr>
<tr>
<td>
CDH PCB
</td>
<td>
1
</td>
<td>
1000
</td>
<td>
55
</td>
</tr>
<tr>
<td>
Camera Module (+ Lens)
</td>
<td>
2
</td>
<td>
500
</td>
<td>
55
</td>
</tr>
<tr>
<td>
QEYNet Laser Beacon
</td>
<td>
1
</td>
<td>
3225
</td>
<td>
60
</td>
</tr>
<tr>
<td>
Magnetorquer
</td>
<td>
3
</td>
<td>
750
</td>
<td>
60
</td>
</tr>
<tr>
<td>
Reaction Wheel
</td>
<td>
4
</td>
<td>
1800
</td>
<td>
60
</td>
</tr>
<tr>
<td>
Sun Sensors
</td>
<td>
3
</td>
<td>
150
</td>
<td>
70
</td>
</tr>
</table>

<h1 color="pink_bg">
Inputting Into NX SST
</h1>

- After creating the mesh, you are ready to input the heating loads
  - It doesn’t matter if you do ‘Orbital Heating’ or ‘Surface-to-Surface’ contacts before this step

<toggle>
Click on ‘Load Type’ → ‘Thermal Loads’:

<image source="notion-file-block://63e08e87-3f12-45d8-abca-e010532f7b68/d9c18562-f311-4a19-9289-f4df6f4e6eb3?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Click on the mesh of your desired component → Input W into ‘Heat Load’

<image source="notion-file-block://9165dbb7-d220-4182-b6c6-eabbe04b406b/56ffe58c-6727-42ee-8a4d-f19b0f461eeb?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

- Continue for all components

<h1 color="purple_bg">
Questions
</h1>

<ul>
<li>
Please follow the steps from the NX Guide found here: <mention url="https://app.notion.com/p/0aa0b672b9ac42a9b7e5adf8d566e656">Thermals</mention> to conduct a simulation

- Use the parameters from <mention url="https://app.notion.com/p/4cea31043b69484ebf8cbc476899e09b">Hot Case Simulation</mention> to set up the other parameters
</li>
<li>
If you have any questions, please do not hesitate to ask <mention url="user://079aaa7f-f99d-4e38-93f6-58207aa19634/egiang@uwaterloo.ca">Edwin Giang</mention> 
</li>
</ul>

<p />