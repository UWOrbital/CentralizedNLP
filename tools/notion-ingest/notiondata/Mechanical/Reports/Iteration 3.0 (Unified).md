---
title: "Iteration 3.0 (Unified)"
notion_id: "18c8a26d767780a0a0bbe5eae9f40bfa"
notion_url: "https://app.notion.com/p/uworbital/18c8a26d767780a0a0bbe5eae9f40bfa"
section: "Mechanical"
path: "Mechanical/Reports/Iteration 3.0 (Unified).md"
---

<table-of-contents color="gray" />

---

<h2 color="blue_bg">
Objective
</h2>

Validate V6 / V7 under CSDC-7 launch conditions

<h2 color="green_bg">
Setup
</h2>

<h3 color="orange">
Materials
</h3>

Aluminum 6061-T6: [ASM Material Data Sheet](https://asm.matweb.com/search/specificmaterial.asp?bassnum=ma6061t6)

- All chassis panels (side, top, bottom, inner)
- Battery mount
- IMU

AISI 304 Stainless Steel: [ASM Material Data Sheet](https://asm.matweb.com/search/specificmaterial.asp?bassnum=mq304a)

- Standoffs
- Nuts
- Shims

<s>AISI 316 Stainless Steel: </s>[<s>ASM Material Data Sheet</s>](https://asm.matweb.com/search/specificmaterial.asp?bassnum=mq316j)

<s>FR4:</s>

- <s>PCBs</s>

<h3 color="green">
Point Masses
</h3>

Mass values taken from the latest mass budget on the Google Drive <link-preview url="https://app.notion.com/p/18c8a26d767780a0a0bbe5eae9f40bfa#3128a26d76778007b71cd6a7968198cd" source="https://docs.google.com/spreadsheets/d/1SIRB961w6qk_jJn9p7wR31TdouHLNfTj0raMb584VVs/edit?usp=sharing" />

Items replaced with point masses

Batteries: 185 grams total

QEYNET: 160 grams

Reaction wheels

PCB stack

Solar panels

Magnetorquers

<h3 color="blue">
Fixtures
</h3>

Top and bottom faces of the corner rails are fixed in all three dimensions (fixed BC)

Outer 4 edges are fixed in X and Z directions (displacement BC). <br />

<image source="notion-file-block://3fc8a26d-7677-801a-89d5-fabb0d75654d/8088b38c-f931-4dc7-b047-69b38d446eaa?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

### <span color="yellow">Connections</span>

The PCB stack is assembled onto 4 threaded rods. The PCB stack is approximated as a point mass attached to where the 4 threaded rods are mounted on the reaction wheel mount.

Appropriate contacts and fasteners should be used where possible.

- Approximate contacts between chassis panels as rough
- Use beam connections to approximate chassis panel fasteners

Preload

- Fasteners are AISI 304 Stainless Steel

<p>
Preload study: change preload from nominal by +-10% and record changes to natural frequencies 
</p>

<image source="notion-file-block://3fc8a26d-7677-8027-9ab7-c4b8d967702e/34dbeb0b-1a46-4ed2-8a01-fc484d695a81?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<h3 color="red">
Mesh Parameters
</h3>

Hex dominant meshes used for inner and top/bottom panels since they have simpler geometry

Use mesh refinement at fastener holes.

<p>
Once we have a working model, perform a mesh convergence study:

- [ ] Quasi-static
- [ ] Random vibration
</p>

<h3 color="purple">
Damping
</h3>

<p />

<h3 color="pink">
External Loads
</h3>

- [ ] <u>Quasi-Static</u>

12g of acceleration in each axis (+/- X, Y, and Z)

<p />

- [ ] <b><u>Random Vibration</u></b>

From the CSDC-7 DIETR:

> <b>\[DIETR-0320\] Launch Vibration Test</b><br />The spacecraft shall be designed to withstand the qualification-level launch random<br />vibration environment shown in Figure 3-1.<br />Comment: This environment is applicable at the interface between the spacecraft<br />dispenser and the test platform, in each axis.

> \[DIETR-0200\] Fundamental Frequency<br />The spacecraft shall have a fundamental frequency of at least 90 Hz in each axis.

<toggle>
Graphs

<image source="notion-file-block://1938a26d-7677-805b-882f-f624942b4d86/3078d35c-6487-4f29-be38-28b241d5d236?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image source="notion-file-block://1938a26d-7677-800d-a5bf-ce25487d0bd5/57a10032-82f1-4b58-9260-655bf59135a7?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</toggle>

Points to be input into the random vibration curve

<table>
<tr>
<td>
<b>Frequency (Hz)</b>
</td>
<td>
<b>PSD (g\^2/Hz)</b>
</td>
</tr>
<tr>
<td>
23.00552036
</td>
<td>
0.014707748
</td>
</tr>
<tr>
<td>
106.7196211
</td>
<td>
0.401995911
</td>
</tr>
<tr>
<td>
474.6088999
</td>
<td>
0.405676097
</td>
</tr>
<tr>
<td>
1428.768386
</td>
<td>
0.059304421
</td>
</tr>
<tr>
<td>
2201.649047
</td>
<td>
0.059304421
</td>
</tr>
<tr>
<td>
6188.751626
</td>
<td>
0.014978273
</td>
</tr>
</table>

Check the natural frequency of each panel individually

<h2 color="pink_bg">
Metrics
</h2>

- [ ] \<Insert requirements from <mention url="https://app.notion.com/p/c6897197741a4fdf876744c95bf3aa9b">Requirements Document</mention> relevant to test>
- [ ] CSDC Random Vibration Digitized Data

<h2 color="purple_bg">
Results
</h2>

### Random Vibration Without Preload

<p>
Maximum 3 sigma deflection occurs for random vibration in the x axis along the x direction. Observed 3 sigma deflection of 0.33mm. 
</p>

<image source="notion-file-block://3148a26d-7677-802b-a048-d8c944246e87/b73602ec-2426-4ab8-a2c5-f5d27dfe229c?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

Maximum deflection occurs on the payload mount. Corresponds to a natural frequency of 734.11 Hz

<image source="notion-file-block://3148a26d-7677-806a-af2d-d00075818d88/38b7b9ff-cc18-4358-ba87-358c4b35a515?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

Some deflection on the PCB stack observed too, corresponding to a natural frequency of 1116.1 Hz

<image source="notion-file-block://3148a26d-7677-8007-8847-d67044841169/a6a76f20-85e5-4df2-951a-62dcb76ab42e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

Y axis and Z axis random vibration do not show significant deflection in any direction. Gneerally below 0.03mm.

<h3>
RV, No Preload, Bonded, ESA 
</h3>

<image source="notion-file-block://31c8a26d-7677-8098-9d1f-ed3257f8bbf5/e78604dc-ece0-4091-9f5f-8998ad47b5df?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image source="notion-file-block://31c8a26d-7677-80e8-afbb-e288cdbd5881/6c26ce2b-bc46-4753-b96a-31d15117f4d8?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image source="notion-file-block://31c8a26d-7677-802d-9c2f-ca452bc32a2e/0ace33f4-4b4e-4984-a11f-64561f1b7bb7?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image source="notion-file-block://31c8a26d-7677-8034-a946-eb57f77c9f72/79f4b2ce-07e0-487f-80dc-e11ed4ea22c9?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image source="notion-file-block://31c8a26d-7677-80cf-a233-fcce830a8501/2f0feb88-24c7-441b-9839-ee9644afd95a?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image source="notion-file-block://31c8a26d-7677-808d-ae00-ddcb382772b3/18d7b17b-002b-4440-b929-ac4e03e69c4c?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<h2 color="orange_bg">
Recommendations & Solutions
</h2>

<ol>
<li></li>
</ol>

<p />