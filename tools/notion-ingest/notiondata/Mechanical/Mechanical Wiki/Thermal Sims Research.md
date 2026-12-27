---
title: "Thermal Sims Research"
notion_id: "2748a26d7677803d932df9dbc29db66f"
notion_url: "https://app.notion.com/p/uworbital/2748a26d7677803d932df9dbc29db66f"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Thermal Sims Research.md"
---

This page summarizes research into the techniques and practices commonly employed in thermal modelling, such as how components can be simplified, how heating loads are properly accounted for, as well as how electrical components can be accurately represented. This information will serve to support the development of a full scale, high fidelity model of the CubeSat assembly. Note that for the sake of simplicity, references are only cited at the end of a “block” (ex. rows of bullet points or a few consecutive paragraphs) of information from the same source.

<h2>
Simulation Model 
</h2>

- It seems that in some cases, even relatively “simple” (i.e. low number of nodes) models can yield fairly accurate results if set up and tuned correctly. That being said, Thermal Desktop (the software used in \[1\]) vs. Siemens NX fees kind of like the C++ vs. Python scenario? One is a bit harder to use but more efficient, whereas the other is more user friendly but also computationally expensive \[1\].
  <image source="notion-file-block://2788a26d-7677-8002-bf9e-f7462d0cbf02/e1dac566-c7b0-4f55-bbd7-700041e7098e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
- It may be worthwhile to simplify components into 2D meshes, such as what’s seen below. Define thickness of the element appropriately, since it’s just at the midface of the object \[2\].
  <image source="notion-file-block://2788a26d-7677-8062-be9d-e560593f4fe7/132877ce-04ff-4bf2-a19b-cf04b3927d3f?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

## Testing Setup

- Use Krylon black paint in TVAC setup to increase emissivity?
- Could use Delrin blocks to minimize conduction \[1\].

## Result Validation

<ul>
<li>
A typical strategy is to refine parameters such as thermal conductance in the simulation model until there is a good match between calculated and actual results. Sometimes this can be a pretty drastic change from expected to actual values, but if simulations results match up nicely… then it should be fine.
</li>
<li>
Typically, a 5C difference between simulated and measured values is already good agreement, with 3C being an even better goal to aim for. 

- Should be more careful with sensitive components (ex. batteries), whereas larger discrepancies can be tolerated for non-critical components (ex. solar panels) \[1\].
</li>
</ul>

## Specific Component Modelling

<h3>
PCBs 
</h3>

- May be worth adding a copper layer in PCB boards to allow for better heat conduction? Not for battery board tho cuz we want to isolate that from the rest of the chassis. \[1\]
- A good way to model PCBs is the use a weighted average of copper and FR4 thermal conductivities based on layer thickness. These values can then be further tuned to account for other parameters such as the dimensions of the PCB in relation to the heat load? I’m honestly not too sure. The paper seems cool tho \[13\].
  - Actually..? Nevermind for now. Will just use a weighted average, same formula given in \[12\] and \[13\].

<h3>
Batteries 
</h3>

<ul>
<li>
Referencing the datasheet of the battery model: [Molicel P26A 18650 2600mAh 35A Battery](https://www.18650batterystore.com/en-ca/collections/18650-batteries/products/molicel-p26a). This is a lithium ion battery and will be modelled as such.
</li>
<li>
Batteries are examples of orthotropic materials, as they exhibit different properties in the radial and axial directions. The radial directions experience a higher thermal resistance due to the contacts between the wrapped winding layers. To determine these properties, one paper used a weighted average approach to sum the thermal conductivities and heat capacities of the various battery materials to yield the following result: 

<image source="notion-file-block://28b8a26d-7677-8051-bbc0-e91bf1ef2b58/90619808-70c3-411b-a8d0-c358dd8651ea?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

Since the simulation model constructed using these parameters showed good agreement with experimental results, these parameters will be employed for modelling \[11\].
</li>
<li>
For further reference, there are more [detailed breakdown of material properties](https://www.sciencedirect.com/science/article/abs/pii/S0196890411001439?casa_token=2ff4jMOI9WYAAAAA:P9XcyBdGcoMuMmwGF3zUjuPrPXIipTKlD-qAFX_3564AuGIvwjcEjQMFz8Yg5iM6BuunLY2-jlyc), as well as other examples of [measuring the radial thermal conductivity experimentally](https://tfaws.nasa.gov/wp-content/uploads/TFAWS18-IN-08_Paper.pdf).
</li>
</ul>

<h2>
Sources List 
</h2>

\[1\]: [s3vi.ndc.nasa.gov/ssri-kb/static/resources/Thermal\_Balance\_Paper\_Rev4.pdf](https://s3vi.ndc.nasa.gov/ssri-kb/static/resources/Thermal_Balance_Paper_Rev4.pdf)

\[2\]: [(PDF) Thermal Modelling and Simulation of a Pico-Satellite Using Finite Element Method](https://www.researchgate.net/publication/267902781_Thermal_Modelling_and_Simulation_of_a_Pico-Satellite_Using_Finite_Element_Method)

\[3\]: [Thermal analysis and experimental validation of the thermal subsystem of AlAinSat-1 - ScienceDirect](https://www.sciencedirect.com/science/article/pii/S1110982325000146) (Useful material properties?)

\[4\]: [scholarworks.sjsu.edu](https://scholarworks.sjsu.edu/cgi/viewcontent.cgi?article=7740&context=etd_theses#page=42.01) (Contains useful examples of formulas to find things like eclipse time)

\[5\]: [apps.dtic.mil/sti/trecms/pdf/AD1170386.pdf](https://apps.dtic.mil/sti/trecms/pdf/AD1170386.pdf#page=26.25)

\[6\]: [s3vi.ndc.nasa.gov](https://s3vi.ndc.nasa.gov/ssri-kb/static/resources/Thermal%20analysis%20and%20control%20of%20small%20satellites%20in%20low%20Earth%20orb.pdf)

\[7\]: [ntrs.nasa.gov](https://ntrs.nasa.gov/api/citations/20220017174/downloads/20220017174.pdf)

<span color="yellow_bg">\[8\]: </span>[<span color="yellow_bg">https://link.springer.com/article/10.1007/s10973-021-10566-z</span>](https://link.springer.com/article/10.1007/s10973-021-10566-z)

<span color="yellow_bg">\[9\]: </span>[<span color="yellow_bg">https://www.mdpi.com/2226-4310/5/2/63</span>](https://www.mdpi.com/2226-4310/5/2/63)<span color="yellow_bg"> </span>

<span color="yellow_bg">\[10\]: </span>[<span color="yellow_bg">https://etda.libraries.psu.edu/files/final\_submissions/7241</span>](https://etda.libraries.psu.edu/files/final_submissions/7241)

\[11\]: [ieeexplore.ieee.org](https://ieeexplore.ieee.org/abstract/document/7971896)

\[12\]: [apps.dtic.mil](https://apps.dtic.mil/sti/trecms/pdf/AD1170386.pdf)

\[13\]: [ieeexplore.ieee.org](https://ieeexplore.ieee.org/stamp/stamp.jsp?tp=&arnumber=1012496)