---
title: "Liquid Cooling of Peltier Hot Side"
notion_id: "1328a26d7677801cb63beaae72e837c1"
notion_url: "https://app.notion.com/p/uworbital/1328a26d7677801cb63beaae72e837c1"
section: "Mechanical"
path: "Mechanical/Project Repository/Liquid Cooling of Peltier Hot Side.md"
---

The Peltier module has a hot and a cold side. Let’s say the cold side is in contact with the TVAC chamber, meaning the hot side is facing away from the chamber. When a constant current is applied to the module, heat will move from the cold side to the hot side until a steady temperature difference is constant across the module. At this point, the voltage will be cap out as well, which is based on the graph that is in the data sheet for the specific module.

However, through physical testing on November 2, 2024, it was found that even when the current and voltage were constant (voltage was not super constant and climbed), a constant temperature difference exists across the module, but the cold side begins to heat up, meaning the hot side will heat up by the same amount since the temperature difference across the entire module is constant. Thus, it is necessary to cool the hot side of the module to be able to keep the cold side at a desired temperature. For example, if it is desired to keep the cold side at 10℃, and 6V and 2 amps are applied to the module to create a temperature difference of 40℃, then the hot side would react 50℃. But, as the cold side heats up due to heat generated from the applied current, the hot side will also heat up. Thus, is is necessary to keep the hot side at 50℃ by taking heat away from this hot side via cooling, preferably liquid cooling.

Now, if a lower temperature on the cold side is desired, like -30℃, then by using the same voltage and current values meaning a temperature difference of 40℃ is made, the hot side would be 10℃. This is lower than ambient conditions (room temp.), so in order for it to reach the desired cold side temperature, it is required to cool the hot side, and keep it at this temperature. <b>Therefore, by cooling the hot side to keep it at a constant temperature, we can keep the cold side at a constant desired temperature, and also reach very cold temperatures on the cold side.</b>

Parts Needed:

- Peltier modules
- Mount to TVAC (Al)
- Al water blocks
- Heat transfer tape (double sided)
- Thermal Paste (May be needed to fill in gaps)
- Coolant fluid (TBD)
  - Can use water for > 0℃ runs
  - IPA?
  - Actual coolant?
  - Compare heat capacities, prices, viscosities (for mass flow rates), etc.
- Pump
  - Will certain fluids damage the pump?
  - Quantify pressure drop to correctly size the pump. Allow for expansion/addition of elements/Al blocks (i.e., buy a more powerful pump than currently needed).

# Solutions

<p>
<b>Heat Transfer Tape: </b>

<ul>
<li>
Heat Transfer Mounting Tape: Product No. 1761N21 
</li>
<li>
Suitable for mounting to heat sinks.
</li>
<li>
[https://www.mcmaster.com/catalog/130/3953/1761N21](https://www.mcmaster.com/catalog/130/3953/1761N21)
</li>
</ul>
</p>

<p>
<b>Aluminum Water Block:</b>

- 40 mm x 40 mm
- Flow channel has a nice geometry
- [https://a.co/d/2nalY6X](https://a.co/d/2nalY6X)
- Copper water block may be more effective at transferring the heat: [https://a.co/d/3oHsAFK](https://a.co/d/3oHsAFK)
  - The internal flow channel geometry is not shown
</p>

<b>Coolant Fluid (from resource \[1\]):</b>

<ul>
<li>
Water is the most feasible option due to its accessibility. 
</li>
<li>
It is considered as an effective heat transfer fluid from resource \[1\].
</li>
<li>
There is a limitation on the lower temperature limit of using water due to its 0 degrees Celsius freezing point. But if the correct current and voltage are used, then the desired temperature differential may be achievable. 
</li>
<li>
For the current TVAC set-up, tap water is the most probable option. For the later TVAC iterations, it may be best to research other fluids; resource \[1\] mentions that a water-glycol mixture has a lower freezing point that water alone, but this comes with increased toxicity of the fluid. 
</li>
</ul>

<b>Thermal Reservoir/Chiller:</b>

<ul>
<li>
A thermal reservoir is needed to cool the fluid that’s flowing through the system and absorbing the heat from the Peltier modules. 
</li>
<li>
Ideally, the temperature of the thermal reservoir can be controlled. This can be done by purchasing off the shelf products. 
</li>
<li>
Here is an example of a product that has temperature control capabilities: [https://a.co/d/dmipPmx](https://a.co/d/dmipPmx)
</li>
<li>
Here is a similar product that has a pump built-in: [https://a.co/d/3ewab6Z](https://a.co/d/3ewab6Z)
</li>
<li>
The wattage rating on the above products is the power required for the device to operate, and is not the heat transfer to cool the water \[2\].
</li>
<li>
Additionally, a large body of water can act as a thermal reservoir. If a tank of cold water is used, this water can be pumped through the system. However, this thermal reservoir will begin to heat up, which will lead to a decrease in cooling performance. The water’s temperature can be decreased by adding ice into the tank. This may be more beneficial thank adding cold water due to the available space in the tank; ice may be more size-effective due to its sub-zero temperature. 
</li>
</ul>

<b>Pump:</b>

- Can be built into chiller
- Need to research the flow rates needed for our heat transfer

## <b>Quantifying Heat Transfer from the Peltier Hot Side</b>

<p>
By quantifying the heat transfer into the liquid and determining the liquid inlet temperature can provide insight into the design and operation of the cooling system. 
</p>

How do we fins how much heat is being transferred into the liquid?

When the system is operating at steady-state, the heat being transferred from the Peltier module into the water block (Q\_in) is the same amount of heat that will be taken out of the water block by the water (Q\_out). If the water block is taken as our system (for thermodynamic purposes), Q\_in = Q\_out.

Q\_in is conductive heat transfer between the Peltier hot side and the water block. Conductive heat transfer is given by: \[3\]

Q = (k\*A\*delta\_T)/L

<p>
where,

k = Thermal Conductivity; for us it will be the thermal conductive of the water block, either Aluminum or Copper

A = Area; size of the Peltier hot side (40mm x 40mm), which is the same size as the water block

delta\_T = Temperature difference; delta\_T = T\_hot\_side - T\_fluid\_entry … eventually the side of the water block in contact with the Peltier module will be the same temperature as the hot side.

L = Length in which the heat flows through; wall thickness of the water block.

Q is actually a rate (Q\_dot).
</p>

<p>
The liquid will absorb this heat and transfer it out of the block. The water block takes heat from the Peltier module via conduction and the water takes the heat from the water block via convection, and transport it out of the block. 
</p>

Convection heat transfer is given by: \[4\]

Q = h\*A\* delta\_T

<p>
where,

h = Convection heat transfer coefficent.

A = Surface area; I assume it’s the cross-sectional area of the fluid flow channel.

delta\_T = Temperature difference; I assume it’s between the water block and the inlet fluid temperature.

Q is actually a rate (Q\_dot).
</p>

The hot side of the Peltier module has three parts to its heat transfer:

1. Heat transferred from the cold side to the hot side due to the module’s operation.
2. Heat transferred from the hot side to the cold side of the module due to the natural tendency for heat to go from high to low temperature.
3. Resistive heating due to the internal circuitry of the Peltier module.

The following equation encompasses all of these parts, in their respective order. \[5\]

Q\_hot\_side = alpha\*I\*T\_hot - K\*(T\_hot - T\_cold) + (0.5)\*(I\^2)\*R

<p>
where, 

alpha = Seebeck coefficient

I = Current

T\_hot = Temperature of the hot side

K = Thermal conductance

T\_cold = Temperature of the cold side

R = Module’s resistance

Q\_hot\_side is actually a rate (Q\_hot\_side\_dot).
</p>

<p>
From resource \[5\], 

K = k\*A/L

<p>
where,

k = thermal conductivity of the module’s elements (approximate it as a semi-conductor)

A = module’s cross-sectional area

L = module thickness
</p>
</p>

For example, it may be desired to keep T\_hot at 50 degrees Celsius. But, it will increase in temperature due to heat transfer via Q\_hot\_side. Thus, to keep the hot side at a constant temperature, we need to the heat transfer to the hot side (Q\_hot\_side) to equal the heat transfer from the hot side (Q\_water), or preferably, Q\_water > Q\_hot\_side (this will actually lower the temperature of the hot side).

Q\_hot\_side = conduction

<p>
Q\_water = convection = h\*A\*delta\_T

h is unknown

A is known

<p>
delta\_T is what we are trying to find because we know T\_hot, but we are trying to find T\_water. This will tell us which temperature to set the liquid cooler to (see products in Thermal Reservoir/Chiller above), or how cold we need to make and keep the liquid reservoir in general.  
</p>
</p>

<p>
The Nusselt Number can help us find h, \[2, 5, 6\]

Nu = h\*L/k

<p>
where,

k = Fluid’s thermal conductivity; 0.6 W/(m\*K) for water.

L = Characteristic length (e.g., will be the diameter of the flow channel).

h = Convective heat transfer coefficient.
</p>

Nu ranges from 1 - 10 for laminar flow. A Nu of 1 means pure conduction.

<p>
This equation can be rearranged to find h, but more simply, resource \[2\] lists a range of h for water to be 300 - 6,000 W/(m\^2 \* K) as a lower limit on the convective heat transfer coefficient of water. 
</p>
</p>

At Q\_water = 15W, h = 500, and the area to be 800 mm\^2 (see images below for this area), then the temperature difference between the Peltier hot side and the inlet fluid temperature is 37.5. At T\_hot = 50 degrees Celsius, then the inlet fluid temperature is 12.5 degrees Celsius. At h = 300 (lower bound), delta\_T = 62.5, and the inlet fliud temperature would have to be -12.5 degrees Celsius, which is impossible for water. Thus, we must decrease Q\_water and increase h.

<b>Next Steps</b>

Since the fluid stream will absorb heat from multiple modules before returning to the chiller or thermal reservoir and getting cooled down, this needs to be taken into account in the above temperature calculation.

<p>
Determine the flow rates (I believe it has to due to the Nusselt Number and h), and size a pump based on this. 
</p>

# Resources

\[1\] [https://lairdthermal.com/thermal-technical-library/application-notes/common-coolant-types-and-their-uses-liquid-cooling-systems#:\~:text=Water%2C either purified or deionized,mineral oil%2C and dielectric fluids](https://lairdthermal.com/thermal-technical-library/application-notes/common-coolant-types-and-their-uses-liquid-cooling-systems#:~:text=Water%2C%20either%20purified%20or%20deionized,mineral%20oil%2C%20and%20dielectric%20fluids).

\[2\] Google AI

\[3\] [https://en.wikipedia.org/wiki/Thermal\_conduction](https://en.wikipedia.org/wiki/Thermal_conduction)

\[4\] [https://www.google.com/search?q=convection+heat+transfer+formula&sca\_esv=d94789332f67040a&ei=MA9JZ--HPKL8ptQP69GPqAY&oq=convection+heat+transfer+&gs\_lp=Egxnd3Mtd2l6LXNlcnAiGWNvbnZlY3Rpb24gaGVhdCB0cmFuc2ZlciAqAggAMgoQABiABBhDGIoFMgoQABiABBhDGIoFMgoQABiABBhDGIoFMgoQABiABBhDGIoFMgUQABiABDIFEAAYgAQyBRAAGIAEMgUQABiABDIFEAAYgAQyBRAAGIAESLgLUMsBWMsBcAF4AZABAJgBX6ABX6oBATG4AQHIAQD4AQGYAgKgAowBwgIKEAAYsAMY1gQYR8ICDRAAGIAEGLADGEMYigWYAwCIBgGQBgqSBwMxLjGgB-IG&sclient=gws-wiz-serp](https://www.google.com/search?q=convection+heat+transfer+formula&sca_esv=d94789332f67040a&ei=MA9JZ--HPKL8ptQP69GPqAY&oq=convection+heat+transfer+&gs_lp=Egxnd3Mtd2l6LXNlcnAiGWNvbnZlY3Rpb24gaGVhdCB0cmFuc2ZlciAqAggAMgoQABiABBhDGIoFMgoQABiABBhDGIoFMgoQABiABBhDGIoFMgoQABiABBhDGIoFMgUQABiABDIFEAAYgAQyBRAAGIAEMgUQABiABDIFEAAYgAQyBRAAGIAESLgLUMsBWMsBcAF4AZABAJgBX6ABX6oBATG4AQHIAQD4AQGYAgKgAowBwgIKEAAYsAMY1gQYR8ICDRAAGIAEGLADGEMYigWYAwCIBgGQBgqSBwMxLjGgB-IG&sclient=gws-wiz-serp)

\[5\] ChatGPT

\[6\] [https://en.wikipedia.org/wiki/Nusselt\_number](https://en.wikipedia.org/wiki/Nusselt_number)

<p />

More Youtube Videos:

[https://www.youtube.com/watch?v=ImiSpAjKjss](https://www.youtube.com/watch?v=ImiSpAjKjss)

[https://www.youtube.com/watch?v=tnKlIc6oCCg](https://www.youtube.com/watch?v=tnKlIc6oCCg)

[https://www.youtube.com/watch?v=DnwnJsICNvg](https://www.youtube.com/watch?v=DnwnJsICNvg)

[https://www.youtube.com/watch?v=V3hQLFJc5rA](https://www.youtube.com/watch?v=V3hQLFJc5rA)

# Rough Work:

<image source="notion-file-block://14d8a26d-7677-80eb-8d9f-c889e76d4123/a5ff01d4-5c32-4087-a655-2860ed5ee2a8?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=9C4090F9-DD72-4826-AB5E-211D987592DA.png" />

<image source="notion-file-block://14d8a26d-7677-8071-945b-d0f22addc012/bd50d800-afa6-48e4-828d-d3cfca0ed0c7?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=9B3FB7CB-518E-4605-9AB0-F52B3DCDB6DE.png" />

<image source="notion-file-block://14d8a26d-7677-8046-b12b-f21e2c3a2e5b/bd03201d-a958-44b0-959f-1bf27c0a59c9?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=189AB091-6555-48AA-8756-44649A0BDB2E.png" />

<image source="notion-file-block://14d8a26d-7677-8061-b338-e7a7beae6760/411c9ca8-30b6-4a32-b993-f73476b975bc?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=2077E752-6070-48EB-AA6D-B22AC3A80DFF.png" />