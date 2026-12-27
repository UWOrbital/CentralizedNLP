---
title: "Requirements Document"
notion_id: "c6897197741a4fdf876744c95bf3aa9b"
notion_url: "https://app.notion.com/p/uworbital/c6897197741a4fdf876744c95bf3aa9b"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Requirements Document.md"
---

<toggle>
Table A: Competition Requirements

<database url="https://app.notion.com/p/735cb3fd9a114b8aad2832295d3957d4" data-source-url="collection://c0fe1045-9e07-4433-953f-a1e67d03861e" inline="true">
Competition Functional Requirements
</database>

### Competition Non-Functional Requirements

- Cannot pose flammable, explosive, toxic, corrosive risk (demonstration)
- Be exportable to other countries (demonstration)
- Be self-contained and not loose (demonstration)

<database url="https://app.notion.com/p/f9a88488b641473a8898ea95787b4203" data-source-url="collection://eccc6f78-df45-4619-aa5b-c54edd955740" inline="true">
Competition Contraints
</database>

<p />
</toggle>

<toggle>
Table B: Spatial/Dimensional Requirements

<database url="https://app.notion.com/p/10b1cd4a4a6d4e9987829191032dcb76" data-source-url="collection://9496bfa8-85e5-4891-962b-5bebd35f1633" inline="true">
Spatial Dimensional Functional Requirements
</database>

### Spatial Dimensional Non-Functional Requirements

- Easy to model
- Not pose danger or risk to nearby parts (inspection)
- Meet geometric toleraces (demonstration)

<database url="https://app.notion.com/p/a13c95908e8d4f3a9f73b29890175a1e" data-source-url="collection://a7683774-f4f6-4ff3-b710-4cd986a3c09d" inline="true">
Spatial Dimensional Constraints
</database>
</toggle>

<toggle>
Table C: Material Requirements

<p>
General Overview of materials: <mention url="https://app.notion.com/p/d3c8d18eb73649a984570e9f0f867d57">In Progress: Material Restrictions List</mention> 
</p>

<database url="https://app.notion.com/p/83ed2c73820b4000af11ed29df66b92a" data-source-url="collection://99fac2da-b582-4622-838c-1733a0cdd95f" inline="true">
Material Functional Requirements
</database>

### Non-functional Requirements

- Cannot pose flammable, explosive, toxic, corrosive risk (testing)
- Have passive thermal cooling or be comptaible for conduction cooling (testing)

### Constraints

- Al 7056, 6061, 5005, 5052 (inspection)
- Little to no rubbers, adhesive and steel use (inspection)
</toggle>

<toggle>
Table D: Subsystem Requirements

<toggle>
Payload

<table header-row="true">
<colgroup>
<col width="450.0234375" />
<col width="450.0234375" />
</colgroup>
<tr>
<td>
Part ID
</td>
<td>
P0
</td>
</tr>
<tr>
<td>
Part Name
</td>
<td>
QEYnet module
</td>
</tr>
<tr>
<td>
Length (mm)
</td>
<td>
90
</td>
</tr>
<tr>
<td>
Width (mm)
</td>
<td>
45
</td>
</tr>
<tr>
<td>
Height (mm)
</td>
<td>
32
</td>
</tr>
<tr>
<td>
# of mounting holes
</td>
<td>
-
</td>
</tr>
<tr>
<td>
Energy output (W)
</td>
<td>
-
</td>
</tr>
<tr>
<td>
Temp range (C)
</td>
<td>
-
</td>
</tr>
<tr>
<td>
Other needs
</td>
<td>
-
</td>
</tr>
</table>
</toggle>

<toggle>
Command Data Handling (CDH)

<table header-row="true">
<colgroup>
<col width="180.009375" />
<col width="180.009375" />
<col width="180.009375" />
<col width="180.009375" />
<col width="180.009375" />
</colgroup>
<tr>
<td>
Part ID
</td>
<td>
D0
</td>
<td>
D1
</td>
<td>
D2
</td>
<td>
D3
</td>
</tr>
<tr>
<td>
Part Name
</td>
<td>
PCB board
</td>
<td>
Bed
</td>
<td></td>
<td></td>
</tr>
<tr>
<td>
Length (mm)
</td>
<td>
96
</td>
<td>
96-99
</td>
<td></td>
<td></td>
</tr>
<tr>
<td>
Width (mm)
</td>
<td>
90
</td>
<td>
90-99
</td>
<td></td>
<td></td>
</tr>
<tr>
<td>
Height (mm)
</td>
<td>
-
</td>
<td>
-
</td>
<td></td>
<td></td>
</tr>
<tr>
<td>
# of mounting holes
</td>
<td>
4
</td>
<td>
4
</td>
<td></td>
<td></td>
</tr>
<tr>
<td>
Thermal output
</td>
<td>
-
</td>
<td>
-
</td>
<td></td>
<td></td>
</tr>
</table>
</toggle>

<toggle>
Electrical Power Systems (EPS)

<table header-row="true">
<colgroup>
<col width="112.505859375" />
<col width="112.505859375" />
<col width="112.505859375" />
<col width="112.505859375" />
<col width="112.505859375" />
<col width="112.505859375" />
<col width="112.505859375" />
<col width="112.505859375" />
</colgroup>
<tr>
<td>
Part ID
</td>
<td>
E0
</td>
<td>
E1
</td>
<td>
E2
</td>
<td>
E3
</td>
<td>
E4
</td>
<td>
E5
</td>
<td>
E6
</td>
</tr>
<tr>
<td>
Part Name
</td>
<td>
Onboard PCB board
</td>
<td>
2s2p batteries
</td>
<td>
Battery heaters \[minco model\]
</td>
<td>
Deployment switches
</td>
<td>
Separation springs
</td>
<td>
Solar cells panels
</td>
<td>
Solar cells
</td>
</tr>
<tr>
<td>
Length (mm)
</td>
<td>
90
</td>
<td>
36.6
</td>
<td>
12.7
</td>
<td>
Dependent on force
</td>
<td>
Dependent on force
</td>
<td>
100 
</td>
<td>
80
</td>
</tr>
<tr>
<td>
Width (mm)
</td>
<td>
96
</td>
<td>
36.6
</td>
<td>
25.4
</td>
<td>
Dependent on force
</td>
<td>
Dependent on force
</td>
<td>
-
</td>
<td>
40
</td>
</tr>
<tr>
<td>
Height (mm)
</td>
<td>
-
</td>
<td>
65.1
</td>
<td>
1.143
</td>
<td>
Dependent on force
</td>
<td>
Dependent on force
</td>
<td>
340.5
</td>
<td>
-
</td>
</tr>
<tr>
<td>
# of mounting holes
</td>
<td>
4
</td>
<td>
-
</td>
<td>
-
</td>
<td>
-
</td>
<td></td>
<td>
-
</td>
<td>
-
</td>
</tr>
<tr>
<td>
Energy output (W)
</td>
<td>
-
</td>
<td>
Calculate
</td>
<td>
Calculate
</td>
<td>
-
</td>
<td>
-
</td>
<td>
8.4W
</td>
<td>
-
</td>
</tr>
<tr>
<td>
Temp range (C)
</td>
<td>
-
</td>
<td>
- 
</td>
<td>
-32.22 to 100
</td>
<td>
-
</td>
<td>
-
</td>
<td>
-
</td>
<td>
-
</td>
</tr>
<tr>
<td>
Other needs
</td>
<td>
-
</td>
<td>
Need space for clips and battery
</td>
<td>
Will be placed under batteries
</td>
<td>
Expected to have 9N in total (4)
</td>
<td>
Expected to have 9N in total (4)
</td>
<td>
Will need to be attached outside and act as panels
</td>
<td>
7 per panel
</td>
</tr>
</table>
</toggle>

<p color="red">
Note: If a requirement cannot be determined, skip requirement block. If no requirements have been filled, obtain (i) maximum and minimum dimensions, (ii) function and (iii) if it requires power
</p>

<image source="notion-file-block://f28bdb52-8087-4f09-afb1-dca94098acc3/da215c06-a4ff-4f5c-813a-27bce717a0fa?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Flowchart.jpeg" />

<p />
</toggle>

<page url="https://app.notion.com/p/8bc1f111ffa544a98c4f464396e3d9ec">
Layout Requirements
</page>

<page url="https://app.notion.com/p/d054b2e60770467883d9443cbfb460ea">
Structures & Thermals CDR Requirements
</page>