---
title: "Thermal Sims Information"
notion_id: "5f1fd459179f46fda5216577f00a399f"
notion_url: "https://app.notion.com/p/uworbital/5f1fd459179f46fda5216577f00a399f"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Thermal Sims Information.md"
---

Hello! Welcome to the thermal simulations info page. Here you’ll find all the parameters you need to set up your very own thermal simulation of our CubeSat. If you’d like to take a look at results from old simulations, please refer to our [reports page](/5e43739455e34140b07a906f42704e7e?pvs=25). If you are interested in heat transfer fundamentals, check out the [thermals](/0aa0b672b9ac42a9b7e5adf8d566e656?pvs=25) page. If you are interested in spacecraft thermal control principles, check out [this page](/28a8a26d76778030b540cd53280eb989?pvs=25). And if you’d like to learn more about how simulations are setup, go to [here](/2748a26d7677803d932df9dbc29db66f?pvs=25). Thanks so much for taking an interest in thermals, and feel free to reach out to <mention url="user://979c5bb2-1c7d-4db8-b56e-b606b6fed72d/ky2deng@uwaterloo.ca">Kevin Deng</mention> if you ever have any questions. Happy simulating!

<table-of-contents color="gray" />

## Parts materials

<table header-row="true">
<colgroup>
<col width="526.3333740234375" />
<col width="506.3333435058594" />
</colgroup>
<tr>
<td>
<b>Part name</b>
</td>
<td>
Material
</td>
</tr>
<tr>
<td>
M-CH2-6B0 (Side pane w/o rails)
</td>
<td>
Al 6061-T6 (Anodized)
</td>
</tr>
<tr>
<td>
M-CH1-6A1 (Side panel w/ rails)
</td>
<td>
Al 6061-T6 (Anodized)
</td>
</tr>
<tr>
<td>
M-CH4-6A1 (Top end panel)
</td>
<td>
Al 6061-T6
</td>
</tr>
<tr>
<td>
M-RW1-6A0 (Rxn wheels inner brace)
</td>
<td>
Al 6061-T6
</td>
</tr>
<tr>
<td>
M-CH5-6B0 (Camera mount inner brace)
</td>
<td>
Al 6061-T6
</td>
</tr>
<tr>
<td>
M-CH3-6B1 (Bottom inner brace)
</td>
<td>
Al 6061-T6
</td>
</tr>
<tr>
<td>
P-QE1-6A0 (QEYNet Beacon)
</td>
<td>
Al 6061-T6
</td>
</tr>
<tr>
<td>
M-DS1-6A0 (Deployment switch)
</td>
<td>
Al 6061-T6
</td>
</tr>
<tr>
<td>
G-MT1-6A0 (Magnetorquer)
</td>
<td>
Copper
</td>
</tr>
<tr>
<td>
P-CA1-6A0 (Camera board)
</td>
<td>
FR4
</td>
</tr>
<tr>
<td>
P-CA2-6A0 (Camera lens)
</td>
<td>
Al 6061-T6
</td>
</tr>
<tr>
<td>
M-CA2-6A0 (Camera mounting mechanism)
</td>
<td>
Al 6061-T6
</td>
</tr>
<tr>
<td>
M-CA1-6A0 (Camera bottom support brace)
</td>
<td>
Al 6061-T6
</td>
</tr>
<tr>
<td>
G-RW1-6A0 (Rxn wheel)
</td>
<td>
Al 6061-T6
</td>
</tr>
<tr>
<td>
E-PS1-6A0 (PCB board)
</td>
<td>
See below
</td>
</tr>
<tr>
<td>
E-FS1-6A0 (Hex stand-off)
</td>
<td>
AISI 304
</td>
</tr>
<tr>
<td>
E-BA2-6A0 (Battery mount)
</td>
<td>
Al 6061-T6
</td>
</tr>
<tr>
<td>
E-BA1-6A0 (Batteries)
</td>
<td>
See below
</td>
</tr>
<tr>
<td>
E-BN1-6A0 (Battery mounting spacer nut)
</td>
<td>
AISI 304
</td>
</tr>
<tr>
<td>
G-PS1-6A0 (IMU)
</td>
<td>
Al 6061-T6
</td>
</tr>
<tr>
<td>
E-SP1-6A0 (Solar panels)
</td>
<td>
See below
</td>
</tr>
<tr>
<td>
E-SN1-6A0 (Sun sensors)
</td>
<td>
Al 6061-T6 (Anodized)
</td>
</tr>
<tr>
<td>
E-AM1-6A0 (Antenna)
</td>
<td>
Al 6061-T6
</td>
</tr>
<tr>
<td>
E-SP2-6A0 (Solar cells)
</td>
<td>
GaAs
</td>
</tr>
</table>

<h2>
Material parameters 
</h2>

<p>
For Thermal Desktop, import these files for material (.tdp) and optical (.rco) properties: 
</p>

<file source="notion-file-block://3dd8a26d-7677-8092-800e-d96f0c1c2eba/e13551cd-60e1-4249-91c8-8b1c9c9641bd?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=TdThermo.tdp" />

<file source="notion-file-block://3dd8a26d-7677-8042-b1ce-efad572b457e/764fbbc1-4b8b-45d1-936f-ba6c26a70ab3?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=RcOptics.rco" />

<table header-row="true">
<colgroup>
<col width="178.33333333333334" />
<col width="178.33333333333334" />
<col width="178.33333333333334" />
<col width="178.33333333333334" />
<col width="180.3249969482422" />
<col width="178.33333333333334" />
<col width="186" />
</colgroup>
<tr>
<td>
<b>Material</b>
</td>
<td>
<b>Emissivity</b>
</td>
<td>
<b>Absorptivity</b>
</td>
<td>
<b>Density (g/cm\^3)</b>
</td>
<td>
<b>Thermal conductivity (W/(m\*K))</b>
</td>
<td>
<b>Specific heat (J/(kg\*K))</b>
</td>
<td>
Notes
</td>
</tr>
<tr>
<td>
[Aluminum 6061 (anodized) ](https://ntrs.nasa.gov/api/citations/19840015630/downloads/19840015630.pdf)
</td>
<td>
0.805
</td>
<td>
0.31
</td>
<td>
2.7
</td>
<td>
167
</td>
<td>
897
</td>
<td>
Pg. 14
</td>
</tr>
<tr>
<td>
Aluminum 6061 
</td>
<td>
0.065
</td>
<td>
0.13
</td>
<td>
2.7
</td>
<td>
167
</td>
<td>
897
</td>
<td>
Spacecraft Thermal Control Handbook, pg. 155
</td>
</tr>
<tr>
<td>
[Aluminum 7075](https://asm.matweb.com/search/SpecificMaterial.asp?bassnum=ma7075t6)
</td>
<td>
0.065
</td>
<td>
0.13
</td>
<td>
2.81
</td>
<td>
130
</td>
<td>
960
</td>
<td></td>
</tr>
<tr>
<td>
[AISI 304 ](https://asm.matweb.com/search/SpecificMaterial.asp?bassnum=mq304a)
</td>
<td>
0.14
</td>
<td>
0.47 
</td>
<td>
7.8
</td>
<td>
17.5
</td>
<td>
500
</td>
<td></td>
</tr>
<tr>
<td>
[FR4 ](https://etda.libraries.psu.edu/files/final_submissions/7241)
</td>
<td>
0.89
</td>
<td>
0.9
</td>
<td>
1.9
</td>
<td>
0.3 
</td>
<td>
718
</td>
<td></td>
</tr>
<tr>
<td>
[GaAs solar cells ](https://link.springer.com/article/10.1007/s10973-021-10566-z)
</td>
<td>
0.81
</td>
<td>
0.91
</td>
<td>
5.31
</td>
<td>
55
</td>
<td>
327
</td>
<td></td>
</tr>
<tr>
<td>
[Steel](https://etda.libraries.psu.edu/files/final_submissions/7241)
</td>
<td>
0.07
</td>
<td>
0.4
</td>
<td>
7.85
</td>
<td>
44
</td>
<td>
475
</td>
<td></td>
</tr>
<tr>
<td>
[Copper](https://www.matweb.com/search/DataSheet.aspx?MatGUID=9aebe83845c04c1db5126fada6f76f7e)
</td>
<td>
0.8
</td>
<td>
0.64
</td>
<td>
8.93
</td>
<td>
398
</td>
<td>
385
</td>
<td></td>
</tr>
<tr>
<td>
ABS
</td>
<td>
[0.92](https://www.osti.gov/biblio/1341825)
</td>
<td>
[0.65](https://www.osti.gov/biblio/1341825) 
</td>
<td>
[1.1](https://www.matweb.com/search/DataSheet.aspx?MatGUID=3a8afcddac864d4b8f58d40570d2e5aa)
</td>
<td>
[0.21](https://tpsx.arc.nasa.gov/Material?id=1296)
</td>
<td>
[1510](https://tpsx.arc.nasa.gov/Material?id=1296)
</td>
<td></td>
</tr>
<tr>
<td>
PEEK Plastic (Washer material)
</td>
<td>
0.92
</td>
<td>
0.65
</td>
<td>
1.31
</td>
<td>
0.21
</td>
<td>
1472
</td>
<td>
Useful <i>if</i> we decide to use thermal isolation washers, ex for battery mount or solar panels. Assuming we use [these](https://www.mcmaster.com/products/insulating-flat-washers/metric-high-temperature-plastic-washers/) washers.<br /><br />Note: emissivity/absorptivity values stolen from ABS for now, I can’t be bothered.
</td>
</tr>
<tr>
<td>
[Glass](https://www.otm.sg/complete-list-of-glass-properties#ST)
</td>
<td>
0.84
</td>
<td>
0.13
</td>
<td>
2.2
</td>
<td>
1.7
</td>
<td>
700
</td>
<td></td>
</tr>
<tr>
<td>
[Aluminuma Ceramic](https://accuratus.com/alumox.html) (96%)
</td>
<td></td>
<td></td>
<td>
3.72
</td>
<td>
25
</td>
<td>
880
</td>
<td></td>
</tr>
<tr>
<td>
[Bismuth Telluride](https://asia.matweb.com/search/SpecificMaterialPrint.asp?bassnum=dsem14&n=1)
</td>
<td></td>
<td></td>
<td>
7.73
</td>
<td>
3
</td>
<td>
16
</td>
<td></td>
</tr>
<tr>
<td>
[Silicon](https://www.matweb.com/search/datasheet.aspx?matguid=7d1b56e9e0c54ac5bb9cd433a0991e27&ckck=1)
</td>
<td>
[\~0.6?](https://web.njit.edu/~sirenko/PapersNJIT/Ravi_IJTh_2001.pdf)
</td>
<td>
\~0.6?
</td>
<td>
2.33
</td>
<td>
124
</td>
<td>
713
</td>
<td></td>
</tr>
</table>

### Battery modelling

Lithium ion batteries are tricky to model, since they consist of many different materials. One approach is to treat the battery as a orthotropic material (i.e. having constant, but different, properties in the radial and axial directions) and assume a weighted average for its properties (weighted by mass for specific heat, and weighted by material layer thickness for thermal conductivity). For instance, the specific heat can be found as follows:

$C_p = \frac{\Sigma_{i=1}^n C_i \rho_i V_i}{\rho_i V_i}$

<p>
Where Ci, $\rho_i$, and Vi are the specific heat, density, and volume (or just mass if we combine the last two) of a material within a part. 
</p>

<p>
Notably, since the battery’s internal structure consists of coils of material, there are more layers to resist heat transfer radially and thus thermal conductivity is lower radially compared to axially. 
</p>

Simulations can employ the cell core parameters found by [this paper](https://ieeexplore.ieee.org/abstract/document/7971896) and summarized below:

<image source="notion-file-block://2ef8a26d-7677-809e-a57a-e9b0e1073413/a53f1c65-bd08-461a-a4af-10c97a7e2f90?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png">
Note that “heat transfer rate” is another way of saying “thermal conductivity”. The radial value is 1.6 W/mK, whereas the axial one is slightly higher at 3 W/mK.
</image>

### PCB modelling

PCB material and surface properties can all be approximated using the weighted average approach, as described in [<span color="yellow_bg">this manual</span>](https://apps.dtic.mil/sti/trecms/pdf/AD1170386.pdf#page=42.59) (which also contains useful information on thermal modelling in general). The effective normal and parallel thermal conductivities of a PCB board can be found using the following formulae:

$k_{\text{effective, in-plane}} = \frac{1}{t_\text{total}} \Sigma_{j=1}^n (k_jt_j)$

$k_{\text{effective, normal to plane}} = \frac{t_\text{total}}{\Sigma_{j=1}^n(\frac{t_j}{k_j})}$

<p>
Where kj and tj are the thermal conductivity and thickness of the jth layer. 
</p>

<p>
The results for each board are summarized in the table below, with detailed calculations found in [this spreadsheet](https://docs.google.com/spreadsheets/d/1SIRB961w6qk_jJn9p7wR31TdouHLNfTj0raMb584VVs/edit?gid=778819309#gid=778819309) titled “Mech Database” on the team’s Google Drive. Note that these values are dependent on the current number of copper layers in the PCB, so are subject to change. 
</p>

<table header-row="true">
<colgroup>
<col width="86.33334350585938" />
<col />
<col width="214.33334350585938" />
<col width="212.33334350585938" />
<col />
<col />
</colgroup>
<tr>
<td>
Board
</td>
<td>
# Copper Layers
</td>
<td>
Effective Thermal Conductivity (Normal) \[W/mK\]
</td>
<td>
Effective Thermal Conductivity (Planar) \[W/mK\]
</td>
<td>
Effective Heat Capacity (J/kgK)
</td>
<td>
Effective Density (g/cm\^3)
</td>
</tr>
<tr>
<td>
EPS
</td>
<td>
6
</td>
<td>
0.345
</td>
<td>
52.498
</td>
<td>
579.729
</td>
<td>
2.823
</td>
</tr>
<tr>
<td>
BMS
</td>
<td>
2
</td>
<td>
0.314
</td>
<td>
17.699
</td>
<td>
659.067
</td>
<td>
2.208
</td>
</tr>
<tr>
<td>
OBC
</td>
<td>
6
</td>
<td>
0.345
</td>
<td>
52.498
</td>
<td>
579.729
</td>
<td>
2.823
</td>
</tr>
<tr>
<td>
ADCS
</td>
<td>
4
</td>
<td>
0.329
</td>
<td>
35.099
</td>
<td>
614.547
</td>
<td>
2.515
</td>
</tr>
<tr>
<td>
CT
</td>
<td>
6
</td>
<td>
0.345
</td>
<td>
52.498
</td>
<td>
579.729
</td>
<td>
2.823
</td>
</tr>
<tr>
<td>
Solar Panels
</td>
<td>
4
</td>
<td>
0.329
</td>
<td>
35.099
</td>
<td>
614.547
</td>
<td>
2.515
</td>
</tr>
</table>

<p>
Fun fact: the effective density is calculated so that the board’s volume times that density corresponds to the predicted mass, knowing the number of copper layers, the thickness of each layer, and the density of copper and the FR4 substrate material. 
</p>

<p>
For the solar panels specifically, the effective absorptivity and emissivity of their surfaces are also calculated to account for the solar cells covering them. Similar to before, the formula is simply the absorptivity/emissivity of the solar cells (found in the table near the top) x their area, plus the absorptivity/emissivity of the FR4 PCB material, divided by the total area. The values were found to be: 
</p>

<b><u>Effective solar panel absorptivity</u></b> = 0.84

<b><u>Effective solar panel emissivity</u></b> = 0.91

## Orbital parameters for basic orbit

Beta angle: 0, 30, 60, or 90

Altitude: 411km

Positions: start 0, end 360, 12 increments

<b><u>Extra fun info (for defining Keplerian orbits)</u></b>

Eccentricity: 0.0003695

Orbital inclination: 51.6397

Argument of perigee: 150.2034

Right ascension of ascending node: 36.3444

## Heating loads

These are parameters for when we’re creating the “Orbital Heating” simulation object. Please choose either of the cases from the cold or hot case category. At this point it would be good to try out either combination, and if time permits we can also try the worst <i>worst</i> case scenario by combining both case A and B.

### Cold case

<table header-row="true">
<colgroup>
<col width="267.5" />
<col width="267.5" />
<col width="267.5" />
<col width="267.5" />
</colgroup>
<tr>
<td>
Case
</td>
<td>
Albedo
</td>
<td>
Earth IR (W/m\^2)
</td>
<td>
Solar flux (W/m\^2)
</td>
</tr>
<tr>
<td>
A
</td>
<td>
0.27
</td>
<td>
217
</td>
<td>
1321
</td>
</tr>
<tr>
<td>
B
</td>
<td>
0.22
</td>
<td>
241
</td>
<td>
1321
</td>
</tr>
</table>

### Hot case

<table header-row="true">
<colgroup>
<col width="267.5" />
<col width="267.5" />
<col width="267.5" />
<col width="267.5" />
</colgroup>
<tr>
<td>
Case
</td>
<td>
Albedo
</td>
<td>
Earth IR (W/m\^2)
</td>
<td>
Solar flux (W/m\^2)
</td>
</tr>
<tr>
<td>
A
</td>
<td>
0.27
</td>
<td>
273
</td>
<td>
1423
</td>
</tr>
<tr>
<td>
B
</td>
<td>
0.35
</td>
<td>
241
</td>
<td>
1423
</td>
</tr>
</table>

Similarly, we can also refer to the [power budget](/p/37e8a26d767780e78241e34578c356ee?pvs=25) to model electrical heat generation. For the hot case, we can use the maximum power dissipation, whereas for the cold case we can assume an arbitrary fraction of the maximum for now (say 25%).

## Solution Setup

- Steady state before transient
- Transient solution for 5 orbits
- Output results every 60s

## ARCHIVE: NX Simulation Stuff

<toggle>
1\. Setting Up NX 

If you haven’t already done so, please be sure to download, install, and setup NX using the instructions from the following document:

<p>
<mention url="https://app.notion.com/p/3dbcad43d7134e6f9e0ba2e4ff6b407a">How to Download and Install NX & Simcenter 3D</mention> 
</p>

<b>Note:</b> If you’re trying to use NX on a network other than UW’s eduroam, you’ll need to connect to the uni’s VPN since our licenses are stored on the school’s servers. Check out [this website](https://uwaterloo.ca/mechanical-mechatronics-engineering-information-technology/virtual-private-network-vpn) for more info.
</toggle>

<toggle>
2\. Setting Up the STEP File 

Head over to OnShape and download the part you will be conducting the thermal simulation on. (Found here: [Onshape](https://cad.onshape.com/documents/d84e01b796c81a44a59a9c8a/w/b22f5004be228c34e79f0caa/e/0100b5e10399ff4364504462))

<b><span color="red">Note:</span></b><span color="red"> if you are making a simplified assembly from scratch, please make sure to dissolve all the subassemblies in SolidWorks before exporting. Otherwise, you will run into issues with hex meshing later on.</span>
</toggle>

<toggle>
3\. Opening the part/assembly in NX 

<ol>
<li>
Once NX has been launched, your screen should be similar to the image below:

<image source="notion-file-block://706743a1-cc59-4a2b-82a2-5c8cbaa1afee/d0a7acf2-3fa2-40a9-b583-8cfe157ba65b?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</li>
<li>
Before anything else, please create a dedicated folder as the working repository of your thermal simulation. This is because NX will generate a lot of files throughout the process so it could get a bit messy otherwise.
</li>
<li>
Click “Open” near the top left of the window. From the drop-down menu, change “Part Files” to “STEP Files” (or “All Files”, if you’re like me and just want to click the bottom-most thing) and locate your STEP file from its downloaded location. 

<image source="notion-file-block://3fdc3dab-2283-448c-9ebc-27c34fcb95d3/c593a0b9-9d97-492c-b9e0-bae9bd959fe0?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</li>
<li>
Once you have chosen your file, click on “OK” to move on.
</li>
</ol>
</toggle>

<toggle>
4\. Beginning a New Simulation

1. Go to the “Application” tab at the top of the window and press “Pre/Post”. This should jump the menu to the “Home” tab, at which point we want to click on “New FEM and Simulation”.
   <image source="notion-file-block://fff8a26d-7677-8115-b492-c878e0e007af/2f28b544-e2b7-43bd-af31-5459ac5dfd9e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
2. Head down to the “Solver” drop-down menu on the new window, and choose “Simcenter 3D Space Systems Thermal”. Almost all of our simulations will be conducted using this environment. Ensure that the Analysis Type is set to “Thermal”. We don’t need to change any other settings in this window. Click “OK” to move on once this is done.
   <image source="notion-file-block://fff8a26d-7677-8116-bc3d-ecbe5e107722/79ac60a1-58ec-42d8-a6d4-5186bf98ef30?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
3. On the new window, appropriately name your solution. This will be useful when more simulations are conducted and organization is needed. Click on “Create Solution”.
   <image source="notion-file-block://fff8a26d-7677-814d-9bca-d274b6e04c2b/df055d6d-1031-4d6c-a4da-7194ce2beb74?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
4. This will create a number of files, with the two most important being the FEM file and SIM file. The former is used to mesh the model and define its material properties, whereas the latter contains all the details about the solution itself such as its duration, the satellite’s orbit, and other fun things.
</toggle>

<toggle>
5\. Setting Solution Parameters

1. Solution Details
   1. Change Solution Type from “Steady-State” to “Transient”
      <image source="notion-file-block://fff8a26d-7677-813b-bc6a-d7c0a5b5e63f/4db848ae-a947-4eb4-b450-3a5d1035bac5?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
2. Solution Units
   1. No changes needed.
3. Ambient Conditions
   1. Set the Altitude value to 411 and change the units mm → km
   2. Change Ambient Pressure to 3e-6 MPa
   3. As for gravity, clicking on the lightning icon will bring up a set of purple arrows on the model which allows us to choose the direction of gravity. Click on the appropriate arrow in the direction of gravitational acceleration (this will be the same direction as the satellite’s Earth facing side, i.e. the side with the open space).
      <image source="notion-file-block://fff8a26d-7677-8149-8953-ed4dd7b51755/f7f50a9f-c66e-4957-9986-9b594785064f?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
4. Initial Conditions
   1. Change Initial Temperature from “Automatic” to “Uniform” and set the Temperature Value to 20C. This value may change depending on the simulation you are attempting to conduct, but generally 20C is a good starting point.
      <image source="notion-file-block://fff8a26d-7677-8172-a818-d37b5255eb47/fc100b52-4a27-49b5-b777-c1dabf8ab074?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
5. Restart
   1. No changes needed.
6. Thermal
   1. No changes needed.
7. Transient Setup
   <ol>
   <li>
   Change End Time to be Based on Orbit Period, and change the Maximum Number of Orbits to 2.
   </li>
   <li>
   Change Number of Time Steps to 10. This decreases time taken for the simulation. 
   </li>
   <li>
   Change Number of Results to 1. This decreases time taken for the simulation.
   </li>
   </ol>

   <image source="notion-file-block://1078a26d-7677-8000-a445-e40e9fd0a2d5/f76f55b2-6d96-44eb-a405-004c47cb7e9e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
8. Results Options
   1. No changes needed.
9. Once all parameters have been changed, click “Apply” to move on. You can now close the Solution Window. If you want to check or modify your solution parameters, ensure you’re on the .sim file’s window and go to your simulation node, right click on it, then select “Edit”. Note that this node will have the same name as what we named this solution (please refer back to step 4.3 if you need a refresher).
   <image source="notion-file-block://fff8a26d-7677-8107-83ee-fbe372dd1131/b8412c5a-16c0-4506-b88f-68a5ab063bad?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
6\. Meshing, Materials and Properties

<ol>
<li>
We’re now going to move on to the .fem tab. The first thing we need to do is to create a mesh for the model.

<image source="notion-file-block://1078a26d-7677-8063-a280-cb6bf6499589/c0accd93-ccff-47f0-9c05-7867ac18e181?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</li>
<li>
From the Home Menu, click on 3D swept mesh to begin creating a hexahedral mesh. As a quick fun fact, the reason we use hex meshes is that they tend to be more accurate and also faster, although they require more setup than the more beginner-friendly tetrahedral mesh as we’ll soon see.

<image source="notion-file-block://1078a26d-7677-80ab-91a1-e9848ac9cc51/172aa232-581e-47d8-967f-bbd88f0d23c3?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</li>
<li>
For the more “rectangular parts”, such as the end panels or the solar panels, we can directly mesh them. To do so, simply select the part and specify a mesh size.
</li>
<li>
From Element Size, set an appropriate element size for meshing. Click on the desired parts you want to apply mesh to for that specific size. Click Apply to create a mesh for that part. 

<image source="notion-file-block://1078a26d-7677-8099-9ae2-c0e9e49b526d/d71f1d00-b1b6-4e87-976e-5094466fa2a7?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

This is a pretty involved explanation, so please bear with me. Firstly, choosing a mesh size can be a trial and error process. Setting the element size to be too large causes the simulation yield inaccurate results, whereas setting the mesh size too small causes the simulation to take much longer. So we want to achieve a balance between results that are too inaccurate and results that take too long.

If you are unsure of which size to choose, one potential trick is to click the lightning symbol beside the Element Size option to get NX to estimate a value as a good starting point. You can then increment by a set amount, like 1mm, and get into an iterative cycle of applying a mesh, seeing if there are any errors, then increasing the mesh size if possible. The Parts Info table below provide a good summary of mesh sizes that have worked well in the past, or you can use your own engineering judgement to make a call yourself.

If the mesh size becomes too big, NX will give us a warning like what’s shown below. If anything like this pops up, please decrease the mesh size until it goes away.

<image source="notion-file-block://fff8a26d-7677-819c-b48d-efca26f1748c/f80f78bb-7494-4b06-93cf-90de70768229?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

<p>
Okay, one last bit of detail about this part: make sure that the “Automatic Creation” option is unchecked when we are creating the meshes. This is because the mesh collector groups meshes together, which will make it easier when defining the material of the parts in the model. If we left this option checked, NX would create a new collector for each mesh we make, meaning we’d have to individually specify the material of each mesh instead of just grouping them under one collector and defining material that way. If we had an assembly with parts made from different materials, we would first want to mesh all the parts of one material, then click on the “New Collector” button to make a new collector (and make sure to switch to this collector when we create our next mesh), and then mesh all the parts of a second material. If this sounds confusing, don’t worry; there will be a screenshot later on that should clarify things. 
</p>

<image source="notion-file-block://1078a26d-7677-80bf-ba9b-c333b4d97160/3407670b-36ce-419c-a454-13b16614478d?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</li>
<li>
Now for the fun part. You may notice that meshing fails when you attempt to mesh the side panel with corner rails, and this is because its cutouts and grooves makes it a bit harder for the algorithm to figure out. To fix this, we can section the part. Go to the “Simulation File View” window at the bottom left of the Simulation Navigator and open up the part in question by double clicking its name.

<image source="notion-file-block://1078a26d-7677-801c-83de-c7cac4bec778/991b6a3c-ca54-4388-8a3b-aef7d5a08625?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

Okay. Now, we want to use the “Split Body” option at the top left of the screen. We can do so by selecting the part, choosing “New Plane” as the tool option and clicking on the inner surface of the side panel. Then, click OK.

<image source="notion-file-block://1538a26d-7677-8041-9d7a-f95a32b64880/438b0801-01f6-492f-bf88-9b9b602df021?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image source="notion-file-block://1078a26d-7677-806b-862f-fa65dc7b6da4/c4df5bfc-d170-4879-ac44-c3386c82bad1?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

If we look now, we can see that the side panel has been split into three parts! The “base plate”, as well as the two segments that extend above the surface of the plane we’ve just selected.

<image source="notion-file-block://1078a26d-7677-8076-a644-d8e5b6db2b0b/9bb99e7d-7ba2-4e56-88e1-e366c58827b0?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

At this point, we can use the “Check for Sweepable Body” under the “Simulation Settings” tab. This will allow us to get a visual representation of which sections of the part can be meshed (green), which parts need a bit more geometric modification (yellow), or if it needs some <i>serious</i> modification (red).

<image source="notion-file-block://1078a26d-7677-8023-b585-df76a7d21406/0201505f-c8e7-4363-85a7-1595038abbb2?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image source="notion-file-block://11c156aa-9119-48d5-bfe2-f6da40b3f557/3978c44e-15e9-46ac-a2c4-9d22bf69201a?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

As can be seen, we still need to modify the top two segments a bit. We can do so by sectioning the “hooks” at the end, resulting in four new sections like so (as a hint, you can select multiple bodies at once!):

<image source="notion-file-block://4e7ddf4e-1032-432b-b685-dd404c3ab694/ecac64cc-b87a-4ee4-bbe5-220c50769976?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

Now, we can see our entire part is ready to be meshed.

<image source="notion-file-block://1078a26d-7677-8010-88c8-dba06e168a91/6c3b72d8-797b-49a5-a7f7-a55b77d57d07?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</li>
<li>
Phew! One <i>last</i> step, I promise. You may notice that the meshes at the boundaries of the sections we made don’t exactly match up:

<image source="notion-file-block://1078a26d-7677-80f4-b32f-cce41cfbec1f/1390b567-15f2-4ebc-b034-ca87568024cc?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

To fix this, go to the “Mesh Matings” option in the Connections tab (you may have to press the bottom right little triangle to get a dropdown menu if you don’t see this option at first).

<image source="notion-file-block://1078a26d-7677-8034-b2f3-d0f07adcaf44/631c48bd-861d-4c5c-9a27-5f19f82890ee?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

Select everything, and then click “OK”. Finally, click “Update” at the top left of your screen. And voila!

<image source="notion-file-block://b4b48e91-2e82-4003-8a39-83372cc6d2be/d64e7197-92d5-4fc3-bdcf-23bfcead1797?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image source="notion-file-block://1078a26d-7677-80ce-92b3-dee1c01a3780/d9aef0e9-5040-4e8e-8c15-ca8a8b993536?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<p>
Note that Siemens may give you an error (classic move) about parts not being loaded. In which case, navigate to the model tree in your fem file, select the topmost item, right click and choose “Load”. Alternatively, another option may be to go to the top right search bar, type in the phrase “load” and look for “Assembly Load Options”. We want to choose “Fully Load” and apply it. 
</p>

<image source="notion-file-block://1f98a26d-7677-80db-8c5c-c0bc03bea8c1/4312fd22-9a43-4d80-aa15-ce0a875a8b97?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</li>
<li>
Congrats! The hardest part of setting up the simulation is now complete. Your model should look something like what’s shown below. Please note the organization of the mesh collectors, especially if the previous section confused you.<br />Note: the “LOL NO” stuff was created when we sectioned the side panel. No, I did not name them that on purpose, but I assume the software is programmed to laugh at the suffering needed to make it collaborate.

<image source="notion-file-block://1078a26d-7677-8021-bf94-fff52abcdabe/fbd4752c-555d-4313-b88b-364607af0fe5?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</li>
</ol>
</toggle>

<toggle>
7\. Setting the Materials

1. Head over to the Simulation Navigator on the left side of the screen. Click on the + sign next to “3D Collectors” and you will see a list of previous meshes created. Right click on one of them and click “Edit”.
   <image source="notion-file-block://1078a26d-7677-803e-968e-d14f9021d4a2/9ff806fb-b92d-4584-a074-f276e6c9459d?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
2. On the new window, click the gear icon from the Material Section. Click on this button to open the materials library. If you do not see any materials listed, check that the list selected is “Library Materials”.
   <image source="notion-file-block://fff8a26d-7677-81e8-8bc5-d0db74c97d76/d001026f-4222-4731-a63c-49d06884525f?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

   <image source="notion-file-block://fff8a26d-7677-8103-af63-efb67f438801/d9e54f08-1fd5-4c3c-a862-9db8c4651e3e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
3. Choose your desired material from the material list. For the chassis in this practice simulation, we will be using Aluminum\_6061. Click “OK” to apply the material. Please note that side panels with corner rails are anodized aluminum, meaning we can use the same material in the library here but will have to define different radiation parameters in the next steps. The solar panel boards are made of FR4, which we will have to make ourselves as discussed later.
   <image source="notion-file-block://fff8a26d-7677-814f-ae36-f3e90891581c/a9e2dd4b-fc49-4d94-a414-1653b53a0684?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
4. You may have noticed that some materials, like aluminum, are “missing” information in the material properties table. This is because these materials exist in NX’s library, so we can simply apply them like shown above. If any information is missing, that means we don’t have to enter it ourselves as it’s already been defined in the material library. However, for other instances, we will have to create our own materials. This can be done via navigating to the small gear icon at the bottom right of the previous screenshot, which will bring up the following menu. For any new material we’ll have to specify its name, density, and in the Thermals tab on the botom left enter in its thermal conductivity and specific heat (please see below for an annotated screenshot).
   <image source="notion-file-block://6ab8c98e-1c51-4ace-a6bf-a4701a4c2709/aca38e2a-a80d-447c-963b-de89e7eff512?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
5. We also need to apply optical properties to the components. We can do this in the same initial window by scrolling down to the Thermal-Optical Properties section, and clicking on the button next to “Black Body” to create a new optical property object. We want to select “Thermal Optical Properties - Advanced” from the dropdown menu, and then input the emissivity and absorptivity values. For now, we’ll assume all aluminum pieces have an emissivity of 0.065 and an absorptivity of 0.13. Anodized aluminum and FR4 have different radiation properties, which can be found in the “Parts Info” table further down on this page.
   <image source="notion-file-block://fff8a26d-7677-8199-9949-d96fa7b5ddf0/766162c1-5246-46b0-9908-d261c667c2a5?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

   <image source="notion-file-block://fff8a26d-7677-817b-bd93-fba769f29e87/77ebdf4a-f3df-42cf-8320-35206a46ac01?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

   <p>
   Once we have inputted the appropriate values, we can also close out of this window and then click “OK” again to close the material properties window entirely.
   </p>
</toggle>

<toggle>
8\. Adding Orbital Parameters and Heating Load

<ol>
<li>
We are now finished with the .fem tab. We can now click on the .sim tab moving forward.
</li>
<li>
To create a new Heating Load, head to the top under the “Home” menu, click on “Simulation Object Type” and choose “Orbital Heating”. 

<image source="notion-file-block://574128f2-6f4b-4acf-990a-4bf9ae4b9bfb/e3364456-b576-416e-800e-9c90fa41fe7b?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</li>
<li>
From the new window, click on the envelope icon located under the “Orbit Selection” section.

<image source="notion-file-block://cdaabf90-7063-4f48-8340-6ffeb91c9a5c/e83e515a-d036-4577-9b5e-6492429afcf1?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</li>
<li>
Setting Orbit Parameters:

1. Name your Orbit Modelling Object appropriately. Ensure that properties are left as the default parameters.
   <image source="notion-file-block://f010f89a-cd2c-48f8-9b9a-b6f8bf138384/a48dde11-44bb-414e-a1b1-546feeccb4a6?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
<ol type="a" start="2">
<li>
Spacecraft Attitude

<ul>
<li>
Set the “Aim At” vector to “Nadir”, and the “Align with” vector to “Velocity Vector”. Select the Nadir vector to be the same as the gravity vector (i.e. the direction point towards the Earth), and choose the velocity vector to be its direction of travel (towards the top of the CubeSat, with the solid end panel). Leave Rotation Parameters as the default. 

<image source="notion-file-block://40d48e9a-a1b9-4b6b-99fb-15c662b8dbef/9738c61e-a4fa-453c-8033-1c8204e59251?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</li>
</ul>
</li>
<li>
Sun Planet Characteristics

<ul>
<li>
Leave Planet Data as the default parameters. For now, set Sun Position to be min flux and click “compute” for NX to generate the actual value. 

<image source="notion-file-block://1078a26d-7677-80e2-9667-e49b303652dd/6bc3214d-5ff3-4278-908b-1a25ac8fe982?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</li>
</ul>
</li>
<li>
Orbit Parameters
</li>
</ol>

- Set the Minimum Altitude value to 411, and change the units to km.
- Set the Eccentricity value to 0.0003695
- Set Orbit Inclination to 51.6397
- Set Argument of Periapsis to 150.2034
- Change Satellite Position to ‘Right Ascension  of Ascending Node’. Change the associated value to 36.3444
  <image source="notion-file-block://c5719837-9727-4bb0-974e-90b9042abc26/535efd34-c2b1-4830-b858-9e3f624a0963?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</li>
<li>
Calculation Positions

1. Change Number of Intervals to 6, in order to decrease the time of the simulation.
   <image source="notion-file-block://d2684bd1-6eb1-4960-bd62-a7085335e800/8ff94bc7-e864-42bf-b560-914de9e42e7f?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</li>
<li>
Click “OK” to apply the Orbital Parameters. From the original window, click “Apply”. You can now close the window.
</li>
<li>
From the Simulation Navigator, on the left, you will see your named solution near the bottom. Click on the + sign next to “Simulation Objects” to check and see if “Orbital Heating” is there. If it is not there, or there is no + sign to click on, head upwards to the other “Simulation Objects” folder above it. Orbital Heating should be located here. You can click and drag this to the Simulation Objects below to apply it to your solution.

<image source="notion-file-block://9fc1319f-cd9f-4209-a424-7faea0bb7d3d/0672e747-cc85-4e83-9650-e938d07c1ed3?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</li>
</ol>
</toggle>

<toggle>
9\. Adding Radiation

1. We also need to add a radiation simulation object to account for the model’s heat loss due to radiation to space. Be sure to change the top dropdown to be “All Radiation”. We can also switch the View Factor Accuracy to be low.
   <image source="notion-file-block://e7f849b8-b745-42dd-8e54-fa60f91f3c07/a645554d-a7cf-4499-8e84-0291a59801cb?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</toggle>

<toggle>
10\. Adding Thermal Contacts 

1. We also need to create a “Surface to surface contact” simulation object. To start, we need to click the “Create Face Pairs” button at the top right, then select the entire model and hit OK. Note that by default, the coupling type will be a “Perfect Contact”. This usually works pretty well if we have a well meshed object, but if we have a lot of mismatched nodes between different sized meshed regions, this could cause trouble. Instead, as suggested by this [knowledge article](https://help.mayahtt.com/kb/topics/troubleshooting_convergence_issues.html), we should choose it to be a conduction heat transfer coefficient and give it a large number in the range of 1e6 W/(m\^2 \* °C) to emulate perfect conduction but allow for more reliable convergence. After doing so, we can change the coupling resolution to coarse and finish with this object.
   <image source="notion-file-block://24c8a26d-7677-80ac-bd25-d5a7ebf20ebd/ee8ad63d-3751-42d6-b0ca-800565f387f8?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

   <p>
   Your model should look something like this: 
   </p>

   <image source="notion-file-block://c8895529-166f-4643-86dc-ca5390a57988/5d5c0f8c-493f-4805-bfe7-87e936953418?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</toggle>

<toggle>
11\. Finishing the Simulation

1. From the Home menu, click on “Solve”, and then on “Edit Solver Parameters”.
   <image source="notion-file-block://fff8a26d-7677-8186-9e6f-cb4947c50d00/d745d286-2076-4817-8355-22de9ee9704a?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
2. Change Iteration Limit to 100 for both categories. Click “OK” to apply.
   <image source="notion-file-block://1078a26d-7677-8061-b530-da79a0b641f0/f87095b5-279a-4f52-8868-540d09cb5218?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
3. Click on “OK” to start solving. We’re now done! Solving is underway, and will take some time to complete. A few windows should have appeared. The “Information” window shows any errors that may have occurred when setting up the simulation, and you can use this to diagnose problems. The “Solution Monitor” shows the calculations that the Simulator is conducting in order to setup the simulation. It also display the progress in percentage. YOU MAY BE WORRIED if the percentage reaches 100% but continues, but this is normal. The simulation could be calculated at multiple points during an orbit, and hence the 100% simply refers to one of the calculation cycles. You may also see a black terminal window that opens, this window doesn’t offer much functionality but it is important that we DO NOT close this window as it will cause the solution to be aborted.

<image source="notion-file-block://fff8a26d-7677-8122-ac76-d06d0162794d/ac514eb9-e456-4aba-8a8d-eb9bb88817a0?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
12\. Results

1. After the simulation is finished (you’ll see an output that shows “END” surrounded by a box of \_ and \| around it), close the solution monitor. To determine the results of the simulation, open the Results folder, and double click on “Thermal” located under your simulation in the Simulation Finder on the left. A new window will open.
   <image source="notion-file-block://fff8a26d-7677-810e-81e7-e530bf347990/aee21e30-88ab-4da1-8bb9-4b55bea7a7f3?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
2. Staying in the Post Processing Navigator, open up the toggle menu from “Thermal”. Here there are many different options to choose from, depending on the type data you would like to gather, and at what point throughout the simulation period you would like to analyze. By double clicking on any option, the results will be plotted on the model.
   <image source="notion-file-block://fff8a26d-7677-81ed-8861-f26e0b4d4957/bb4f42c4-c4b3-40ae-84b0-604ed0294cb0?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
3. And if we want to see the temperature at a specific point, we can use the “Identify Results” tool and click on a specific node.
   <image source="notion-file-block://fff8a26d-7677-8151-b669-f546b44bd32d/c41bb800-320d-4538-88d8-cdd6e37ad4d7?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
4. Another cool way to visualize results is to go into your working directory folder and finding the “Solution Monitor Graphs” html file. This will open up an interactive graph in your browser showing some important information about the overall results.
   <image source="notion-file-block://1885e574-a3c9-4da6-bb48-5ab5a4382822/498a0a97-9cb7-4441-afd7-b87b21d671ac?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

   <image source="notion-file-block://1078a26d-7677-805a-8110-fa06d2d9ec7b/00e1807d-e64b-41ac-9ab3-1d38684230bf?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<p />

Results 2.0 (Supplementary)

1. Another method of looking at the results from the simulation, that may give a more accurate picture can be done by going over to the Analysis Job Monitor Window → Click on the simulation → Click on the Analysis Job Information button.
   <image source="notion-file-block://fff8a26d-7677-8153-891f-d3e986924f5d/e3bf27fa-97b9-4e10-ab4e-2912b5d9b0e2?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

   <ol type="a">
   <li>
   In the Information window, a report detailing the simulation results should appear. Feel free to read the contents of the report to understand more about the simulation.
   </li>
   </ol>
2. You are now finished! Remember to send yours results to <mention url="user://979c5bb2-1c7d-4db8-b56e-b606b6fed72d/ky2deng@uwaterloo.ca">Kevin Deng</mention>  on discord to for verification, and you can return to this guide if you are ever lost for future simulations.
   <p>
   With that, you’ve completed your first Thermal Simulation! It is no small task, and with thermals it is especially the case with the number of factors you have to set up. So congratulate yourself! Feel free to use this guide for any future thermal simulations you perform and as always please do reach out to <mention url="user://979c5bb2-1c7d-4db8-b56e-b606b6fed72d/ky2deng@uwaterloo.ca">Kevin Deng</mention> if you ever have any questions.
   </p>
</toggle>

<b>Miscellaneous things </b>

- <span color="yellow_bg">Please remember to apply a radiation and a surface contact simulation objects to the overall assembly! (I.e. for the latter, just click the “Create face pairs” button and select everything, for the former no need to choose anything to apply to).</span> This will significantly decrease the FPS but dramatically improve the results of our simulation :)
- Whenever we need to choose the nadir and velocity vectors (during the initial simulation setup and for orbital heating), choose the +z and +y axis, respectively. A quick reminder that we can just click on the lightning symbol button and then choose our axis from there.
  <image source="notion-file-block://001b462d-b8f6-4d76-8739-be19c8d971d0/b49d0e70-75da-446d-bbc7-86d6e86a3cf4?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
- Occasionally, if simulation geometry needs to be simplified within NX (ideally, this should be done externally in SolidWorks where it is easier), there are some pretty useful tools to do so. Namely, say if we have a cut in a part that we’d like to remove for a more uniform mesh. In that case, we can use the “Delete Face” tool, which should fill that cut and make the part uniform. This option is located in the “Polygon Geometry” section of the .fem file’s menu.
  <image source="notion-file-block://24c8a26d-7677-809a-84aa-d90d8649d248/76e2fee8-e951-4a85-81fc-4fee558d8549?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

  <p>
  In fact, we can also add features in NX! To do this we need to open up the part (find it in the fem file’s bottom left Simulation File View tab, making sure that the assembly is loaded, then right click and choose “Open in New Window”). Then, go to the “Applications” tab, choose “Modelling”, which will enable NX’s CAD tools that can be used for simple modifications. Go ham!
  </p>