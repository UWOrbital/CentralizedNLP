---
title: "Assessment and Viability of 3D-printed parts in CubeSat"
notion_id: "ba7b610f35384c31be29055a9a8b180b"
notion_url: "https://app.notion.com/p/uworbital/ba7b610f35384c31be29055a9a8b180b"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Assessment and Viability of 3D-printed parts in CubeSat.md"
---

<span color="orange">By: Shammo Saha and Saawan Patel</span>

<span color="orange">Date: August 19, 2021</span>

<p color="red">
<b>A PDF version of the report is included at the bottom of this page!</b>
</p>

---

<table-of-contents color="gray" />

---

<h1 color="blue_bg">
Executive Summary
</h1>

The purpose of this research report is to look at the viability of 3D-printed parts in CubeSat’s. This report looks at the strength, cost, degradation, and thermal concerns of ASA, ABS, and PC.

3D printing is a manufacturing process that stems as far back as the 1980s and involves creating a 3D object from an electronic CAD file. The CAD file is sent to a slicing software that generates the steps and layers that the 3D printer will make to create the final 3D object.

Through preliminary research, the three 3D printing filaments that are to be investigated in this report are ASA, ABS, and PC. Comparing the tensile strengths and impact strengths of the filaments, it was determined that the strongest filament is PC. From the internet, it was determined that the most cost-effective filament would be either ASA or ABS. In terms of photodegradation and degradation, ASA is the best, and PC is the worst. Finally, PC is the best material when comparing performance at different temperatures.

Recommendations regarding the viability of 3D-printing parts in the CubeSat is to only 3D-print smaller sub-components and avoid printing the entire structure of the CubeSat. ASA filament is the prime candidate for printing these smaller parts is ASA.

<h1 color="green_bg">
Introduction
</h1>

3D printing is a process by which a 3D object is created from an electronic file drafted on a computer. Once the 3D file is drafted using a 3D CAD program, this 3D file is then “sliced” using 3D slicing software to break the 3D object into thousands of different layers and steps for the printer to make. Finally, the print job is sent to the printer, and the printer performs the necessary steps for it to print the 3D model.

The history of 3D printing stems as far back as the 1980s, and since then, there have been great breakthroughs and innovations in the 3D printer realm for it to become widely available for use. Many of the applications of 3D printing include rapid prototyping, and in our case, the CubeSat. This report discusses the feasibility of 3D printing parts for the CubeSat.

Through preliminary research, it was decided that the three filaments that are to be researched in this report are Acrylonitrile Butadiene Styrene (ABS), Polycarbonate (PC), and Acrylonitrile/Styrene/Acrylate (ASA). These three filaments were chosen because of the similarity between their properties and what is needed for our applications \[1\].

This report discusses and compares the strength, cost, degradation, and thermal concerns for each of the three materials.

<h1 color="orange_bg">
Strength and Stress Testing
</h1>

For this report, the three properties that are to be used to determine the strength of each of the three filaments are their yield strength (σy), ultimate tensile strength (σUTS), and impact strength.

The yield strength (σy) of a material is the stress at which the material begins to experience plastic deformation, meaning the stress at which the material does not return to its original shape after the stress has been released. At stresses below the yield strength of a material, the material exhibits elastic deformation, meaning that the material returns to its original shape after the stress has been released. The ultimate tensile strength (σUTS) of a material is the maximum engineering stress that the material can withstand before failing. The failing point of the material is initially visualized by “necking” occurring in the material. These properties are determined by performing a tensile test on the specimen. This is a test in which the specimen is subjected to tensile stress and the strain is calculated. These data points are then plotted on a graph, and then this graph can be used to determine the yield strength and tensile strength.

The impact strength of a material is its capability to withstand a suddenly applied load. This property is often determined by performing a Charpy impact test or an Izod Impact test. Both tests subject the test specimen to a sudden load and calculate the amount of energy the specimens absorb before breaking. The more energy absorbed, the more resistant it is to sudden impacts.

According to a report written by the Interlligent Manufacturing Key Laboratory of the Ministry of Education, the maximum stress exhibited on a CubeSat structure is approximately 8.06 MPa. This number was obtained by simulating an “Equivalent (Von-Mises) stress test in ANSYS. \[2\]

<image source="notion-file-block://8a52a2bf-379b-42ea-9e5a-3943f7428df3/ec755bf5-206a-4338-9f2e-6723d8e96360?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png">
Figure 1: The Von-Mises stress diagram of the CubeSat structure \[3\]
</image>

From MatWeb, the following data was retrieved regarding yield strength, tensile strength, and impact strength. The results are shown in the following table.

<database url="https://app.notion.com/p/2354df5d5df243ca987c26551b016a0d" data-source-url="collection://b23e02de-02b6-480d-9640-007df8109951" inline="true">
Table 1: Yield Strength, Ultimate Tensile Strength, and Impact Strength for ASA, ABS, and PC
</database>

The data above is given in ranges because of the temperature dependence of each of the properties. The temperatures at which the testing was performed are included where possible.

From the data above, it can be seen that PC has the highest yield strength and the highest ultimate tensile strength, followed by ASA, and with ABS last. The temperature dependence of yield strength and ultimate tensile strength can also be seen as both properties increase as the temperature is increased. From the data, it can also be seen that PC and ABS have almost the same impact strength with ASA following closely behind. Since CubeSat’s are experienced to a wide range of temperatures, and the strength of the materials decreases with a decrease in temperature, the lowest possible strength in the range must be used to determine whether the material has the strength to be able to survive. From the report cited above, it was determined that CubeSat’s exhibit stresses of around 8.06MPa. This means that it would be unwise to use ABS since its yield strength and tensile strength at the bottom of the range is 2.00MPa and 2.60MPa respectively. Therefore, the only two materials that are expected to be safe to use in terms of strength would be either PC or ASA.

<h1 color="green_bg">
Cost
</h1>

Typically, the framework of CubeSAT’s are made of 7075 Aluminum Alloy. From the internet, the prices of the Aluminum Alloy and 3D printing filaments can easily be obtained, however, the prices are usually listed in terms of price per kg. Comparing the prices in terms of kg is not effective since each of the materials have different densities. Performing some simple calculations using the densities of each material, the cost of the material per cubic centimeter can be obtained. The results of the calculations are shown in Table 2.

<database url="https://app.notion.com/p/4762d1307303498b92fbc49e6fdc3e34" data-source-url="collection://02c413bb-b120-4782-9a95-a1a2be96c040" inline="true">
Table 2: Cost per Kilogram, Density, and Cost per cm3 for 7075 Aluminum Alloy, ASA, ABS, and PC
</database>

From Table 2, it can be observed that 7075 Aluminum Alloy is the most expensive per cubic centimeter, followed by PC. ASA and ABS are relatively inexpensive compared to PC and Aluminum Alloy. Although 7075 Aluminum Alloy is the most expensive, it is important to note that the Aluminum is to be processed through a subtractive process compared to the additive processes of the 3D filaments. This means that more material will need to be used to machine the Aluminum Alloy part. In terms of cost, either ASA or ABS is the most desirable material for CubeSat’s.

<h1 color="brown_bg">
Degradation and Photodegradation
</h1>

While in space, the CubeSat will experience a lot of radiation that it needs to handle without degrading. Most plastics cannot handle being hit with radiation and will start to degrade, and this is evident with the material becoming yellow; ABS and PC will suffer from this. When PC is exposed to more than 25 kGy (J/kg) of ionizing radiation, it will become brittle reducing the integrity of the structure and increasing the risk of failure \[6\]. In the composition of ABS, the polybutadiene in it gets attacked first so it has the same degradation properties as polybutadiene. ASA is highly resistant to UV, so it won’t degrade when exposed to ionizing radiation. PC will also degrade when exposed to high heat and high humidity which will be explained more in the Thermal Concerns section. In terms of degradation, ASA is the best that can be used, and PC is the worst since it degrades the fastest.

<h1 color="red_bg">
Thermal Concerns
</h1>

Anything in outer space must be able to withstand large thermal ranges. Temperatures within Earth’s orbit can range from -40°C to 80°C. There are many materials commonly used in space travel, and they are all protected from the heat during takeoff and the large temperature range in outer space. For 3D-printed parts to be viable they must be able to handle these conditions. All plastics have a service temperature range that establishes the temperatures at which they exhibit their normal properties. When the material experiences temperatures outside of its service temperature range, its mechanical and electrical properties significantly degrade. Another property that is useful to look at is glass transition temperature (T¬g). The glass transition temperature is the temperature at which a polymer turns from hard, brittle material to a ductile material when heated. This is a property that affects an amorphous portion of a semicrystalline material. When a material is heated past its T¬g, it turns into a viscous liquid or rubber. Since the service temperature range for ABS is small, an alternate version of ABS was found that is more resistant to temperature changes, and it's called flame retardant ABS (ABS-FR). It maintains almost all the mechanical properties of ABS while having a larger service temperature range. The service temperature range and glass transition temperature can be found in Table 3.

<database url="https://app.notion.com/p/8bbcafd3c467419db59aecda657fc64f" data-source-url="collection://69e8a693-b752-4c37-bb0f-801c63b90ed5" inline="true">
Table 3: Service Temperature Range and Glass Transition Temperature for ABS, ABS-FR, ASA, PC \[6\] \[7\] \[8\]
</database>

<h1 color="pink_bg">
Conclusion and Recommendations
</h1>

From the values given in Table 3, PC is the most versatile material in terms of service temperature range and it covers the whole of temperatures of -40°C to 80°C. ABS-FR is an alternate material that could be used since it has a range that can also cover the range that was mentioned but it has a smaller range compared to PC. ASA might also be a material that could be used but the minimum service temperature could not be found online. ASA has properties like ABS so it is reasonable to think that the minimum service temperature would be less than -20°C but this would have to be tested to get the true value of it. Looking at the T­g of each material, PC has the highest, so it is the least likely to start deforming while the other three materials have roughly the same likelihood of deforming.

When PC is heated above 70°C and in high humidity, it will go through a reaction with the water vapor creating Bis-phenol A which would reduce the integrity of the structure. This could be problematic during takeoff. If the CubeSat is enclosed during takeoff and then released in space, there would be no problem since it would not be exposed to the atmosphere and the high heat. If there is any exposed PC, then it would go through the reaction and reduce the integrity of the structure increasing the risk of failure while in space. In terms of the thermal concern if precautions are taken then PC would be the best material. ABS-FR and ASA could be alternate picks but the minimum service temperature for ASA would have to be confirmed before using it.

<h1 color="purple_bg">
<span color="purple_bg">References</span>
</h1>

\[1\]	SIMPLIFY3D, "Ultimate 3D Printing Materials Guide," SIMPLIFY3D, \[Online\]. Available: [https://www.simplify3d.com/support/materials-guide/](https://www.simplify3d.com/support/materials-guide/). \[Accessed 4 August 2021\].

\[2\]	Z. Chen and N. Zosimovych, "Mission Capability Assessment of 3D Printing Cubesats," IOP Conference Series: Materials Science and Engineering, Shantou, 2019.

\[3\]	MatWeb, "MatWeb: Online Materials Information Resource," MatWeb, \[Online\]. Available: [http://www.matweb.com/](http://www.matweb.com/). \[Accessed 5 August 2021\].

\[4\]	Wick's Aircraft and Motorsports, "7075-0 & 7075-T6 Aluminum Sheet," Wick's Aircraft and Motorsports, \[Online\]. Available: [https://www.wicksaircraft.com/shop/7075-0-7075-t6-aluminum-sheet/?\_\_cf\_chl\_jschl\_tk\_\_=pmd\_fVeAzQ3U9VLpTqf83Yfs4XdW4JS2Pkipwm4Jo8pfNtI-1629511117-0-gqNtZGzNAjujcnBszQi9](https://www.wicksaircraft.com/shop/7075-0-7075-t6-aluminum-sheet/?__cf_chl_jschl_tk__=pmd_fVeAzQ3U9VLpTqf83Yfs4XdW4JS2Pkipwm4Jo8pfNtI-1629511117-0-gqNtZGzNAjujcnBszQi9). \[Accessed 20 August 2021\].

\[5\]	Fusion3Design, "HOW MUCH DOES 3D PRINTING FILAMENT COST?," Fusion3Design, \[Online\]. Available: [https://www.fusion3design.com/how-much-does-3d-printing-filament-cost/](https://www.fusion3design.com/how-much-does-3d-printing-filament-cost/). \[Accessed 20 August 2021\].

\[6\]	W. contributors, "Polycarbonate," 26 August 2021. \[Online\]. Available: [https://en.wikipedia.org/w/index.php?title=Polycarbonate&oldid=1040804734](https://en.wikipedia.org/w/index.php?title=Polycarbonate&oldid=1040804734). \[Accessed 28 August 2021\].

\[7\]	Omnexus, "Maximum Continuous Service Temperature - Plastic Properties," Omnexus, \[Online\]. Available: [https://omnexus.specialchem.com/polymer-properties/properties/max-continuous-service-temperature](https://omnexus.specialchem.com/polymer-properties/properties/max-continuous-service-temperature). \[Accessed 26 August 2021\].

\[8\]	Omnexus, "Min Continuous Service Temperature," Omnexus, \[Online\]. Available: [https://omnexus.specialchem.com/polymer-properties/properties/min-continuous-service-temperature](https://omnexus.specialchem.com/polymer-properties/properties/min-continuous-service-temperature). \[Accessed 26 August 2021\].

<p />

<pdf source="notion-file-block://f305f2f7-b5a8-406c-a7c2-b1ae7aee90db/4f30dc9b-a630-4c5d-b60c-1e47853b9b68?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Feasibility_of_3D_printed_parts_in_CubeSAT.pdf" />