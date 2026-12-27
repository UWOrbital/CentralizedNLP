---
title: "CSDC-7 CDR Thermal Sims"
notion_id: "2ef8a26d767780cfa57fd77673b48252"
notion_url: "https://app.notion.com/p/uworbital/2ef8a26d767780cfa57fd77673b48252"
section: "Mechanical"
path: "Mechanical/Reports/CSDC-7 CDR Thermal Sims.md"
---

<h2 color="blue_bg">
Introduction
</h2>

This report details the model definition, input parameters, and simulation results from the thermal simulations ran for the Critical Design Review (CDR) of CSDC-7. The .sim, .fem, and result files (i.e. the .BUN files) for both the hot and cold case can be found on the team PC in: C:\\Users\\uworb\\Desktop\\V6 Thermal Simulations\\CSDC 7 CDR

<h2 color="green_bg">
Setup
</h2>

### Mesh and materials

<p>
All parts of the V6 assembly were geometrically simplified by removing small features including fillets and holes, as well as manually converting complex shapes into primitive blocks of approximately the shape to maintain contact area and mass. 
</p>

Most parts were meshed using hexahedral elements with a global maximum size of 5mm. For smaller parts like the PCB stack hex stand-offs and PCB board components, smaller mesh sizes of around 1mm were used.

Material definitions follow the tabulated values in the “Material Parameters” section of the <mention url="https://app.notion.com/p/5f1fd459179f46fda5216577f00a399f">Thermal Sims Information</mention> page.

### Orbital parameters and external heat loads

<p>
Again, the orbital parameters follow the definition laid out in the <mention url="https://app.notion.com/p/5f1fd459179f46fda5216577f00a399f">Thermal Sims Information</mention> page. Case B from the external heating loads table was ran for both the hot and cold case. 
</p>

<p>
External radiation was calculated using Hemicube Rendering, with low view factor accuracy and 1 element subdivision to save computation time. 
</p>

### Internal heat loads

<p>
Another aspect of this model is the incorporation of major heat dissipation PCB components in the model, as shown below. 
</p>

<image source="notion-file-block://2ef8a26d-7677-8071-b32d-f3e516bd6e92/b204c4df-0a1a-4c8c-a382-c47ccdd05cac?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

These were modelled to be the approximate dimensions as the PCB step files provided by the Electrical subteam. Power dissipation values were assigned to these PCB components, as well as other active components such as the reaction wheels, payload cameras, etc. For the hot case, the maximum average power from the [power budget](https://docs.google.com/spreadsheets/d/1qWXasi1PSTdNZLwApqnauIVcH1LffLTjdao7unGOzks/edit?gid=0#gid=0) (once again found on the team’s Google Drive) was input as a volumetric heating rate (calculated, as the name suggests, by dividing the power by the component’s volume). For the cold case, the power draw was arbitrarily assumed to be 25% of the hot case, since at this time an emergency state is not clearly defined. The loads are summarized below.

| Component | Hot Case Power (mW) | Cold Case Power (mW) | Volume (mm\^3) | Hot Case Input (mW/mm\^3) | Cold Case Input (mW/mm\^3) |
| --- | --- | --- | --- | --- | --- |
| OBC RM46 | 1000 | 250 | 591 | 1692.047 | 423.012 |
| Batteries | 550 | 137.5 | 17109.581 | 32.146 | 8.036 |
| VN100 | 270 | 67.5 | 6168 | 43.774 | 10.944 |
| Reaction wheel | 233 | 58.25 | 19010 | 12.257 | 3.064 |
| OBC dual buck convertor | 130 | 32.5 | 22.42 | 5798.394 | 1449.599 |
| CC1120 | 100 | 25 | 44.622 | 2241.047 | 560.262 |
| Sun sensor | 98 | 24.5 | 1294 | 75.734 | 18.934 |
| QEYNet | 15.6 | 3.9 | 115500 | 0.135 |  |
| Magnetorquer | 4 | 1 | 8430 | 0.474 | 0.119 |
| Camera | 2.53 | 0.633 | 2548.29 | 0.993 |  |
| <b>Total</b> | <b>2403.13</b> | <b>600.783</b> |  |  |  |

For conduction, a perfect contact was assumed for each face pair. This was represented using a heat transfer coefficient of 1e6 W/(m\^2\*C) with medium coupling resolution.

<h2 color="purple_bg">
Results
</h2>

### Hot Case

<image source="notion-file-block://2ef8a26d-7677-80dc-b7b1-f8364d9200e6/b2e6c160-07a9-48bf-bc17-43370bf355f8?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<p>
Note that what is shown in the plot above is the maximum temperature invariant of time. In other words, this is not a “snapshot in time”, but rather the summary of the max temperature that each node will reach at <i>some point</i> in the orbit. 
</p>

### Cold Case

<image source="notion-file-block://2ef8a26d-7677-80fd-be3c-d4ff8246a410/bcc3ade6-b0b2-46f4-8050-34e35039c551?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

### Thermal Budget

For a more detailed breakdown, check out the [Mech Database](https://docs.google.com/spreadsheets/d/1SIRB961w6qk_jJn9p7wR31TdouHLNfTj0raMb584VVs/edit?gid=529288354#gid=529288354) spreadsheet in the team’s Google Drive.

<table header-row="true">
<colgroup>
<col />
<col width="142.11459350585938" />
<col width="153.11459350585938" />
<col width="143.9166717529297" />
<col width="155.25" />
</colgroup>
<tr>
<td>
<b>Component</b>
</td>
<td>
Hot Case Temp (°C)
</td>
<td>
Hot Case Margin (°C)
</td>
<td>
<b>Cold case temp (℃)</b>
</td>
<td>
<b>Cold case margin (℃)</b>
</td>
</tr>
<tr>
<td>
Battery
</td>
<td>
35.13
</td>
<td>
9.87
</td>
<td>
-3.48
</td>
<td>
-3.48
</td>
</tr>
<tr>
<td>
Camera Lens
</td>
<td>
23.98
</td>
<td>
31.02
</td>
<td>
-22.06
</td>
<td>
-12.06
</td>
</tr>
<tr>
<td>
Antenna
</td>
<td>
23.35
</td>
<td>
56.65
</td>
<td>
-19.75
</td>
<td>
15.25
</td>
</tr>
<tr>
<td>
Reaction Wheels
</td>
<td>
24.49
</td>
<td>
45.51
</td>
<td>
-19.29
</td>
<td>
0.71
</td>
</tr>
<tr>
<td>
QEYNet Module
</td>
<td>
23.64
</td>
<td>
46.36
</td>
<td>
-20.11
</td>
<td>
-0.11
</td>
</tr>
<tr>
<td>
Structure
</td>
<td>
23.78
</td>
<td>
41.22
</td>
<td>
-21.45
</td>
<td>
18.55
</td>
</tr>
<tr>
<td>
IMU
</td>
<td>
34.22
</td>
<td>
50.78
</td>
<td>
-6.17
</td>
<td>
33.83
</td>
</tr>
<tr>
<td>
PCBs
</td>
<td>
37.06
</td>
<td>
47.94
</td>
<td>
-13.4
</td>
<td>
26.6
</td>
</tr>
<tr>
<td>
PCB components
</td>
<td>
37
</td>
<td>
47
</td>
<td>
-12.1
</td>
<td>
32.9
</td>
</tr>
<tr>
<td>
Magnetorquers
</td>
<td>
23.88
</td>
<td>
61.12
</td>
<td>
-20.35
</td>
<td>
24.65
</td>
</tr>
<tr>
<td>
Sun sensor
</td>
<td>
26.12
</td>
<td>
58.88
</td>
<td>
-22.39
</td>
<td>
22.61
</td>
</tr>
<tr>
<td>
Solar panels
</td>
<td>
66.79
</td>
<td>
33.21
</td>
<td>
-51.24
</td>
<td>
48.76
</td>
</tr>
</table>

<p>
As seen, most of the margins are positive, which is great! The batteries may be slightly colder than desired in the cold case, but this can easily be resolved by increasing heater capacity or adding thermal insulation to isolate it (ex. adding PEEK plastic washers between the battery mount and the rest of the PCB stack so it loses less heat to the rest of the chassis). The lenses also have a negative margin, and should be investigated in further simulation as to the accuracy of these results. 
</p>

<h2 color="orange_bg">
Next steps
</h2>

<p>
One major goal moving forward is to significantly reduce the model’s complexity. This means using 2D elements where possible (ex. solar panels, side panels, inner braces, etc.), reducing elements to 1D nodes where appropriate (ex. reaction wheels, QEYNet payload, etc.) since most components were observed to be isothermal without significant temperature gradients. 
</p>

<p>
Another goal is to maximize mesh sizes without sacrificing significant fidelity (mesh convergence studies will need to be performed). Once this is done, the simplified model should be run at a wide range of beta angles to get a better sense of worst case conditions. 
</p>