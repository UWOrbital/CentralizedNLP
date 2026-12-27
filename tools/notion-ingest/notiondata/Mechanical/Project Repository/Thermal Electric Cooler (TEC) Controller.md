---
title: "Thermal Electric Cooler (TEC) Controller"
notion_id: "1f38a26d767780fd9dbcd30f3b051283"
notion_url: "https://app.notion.com/p/uworbital/1f38a26d767780fd9dbcd30f3b051283"
section: "Mechanical"
path: "Mechanical/Project Repository/Thermal Electric Cooler (TEC) Controller.md"
---

In order to control the temperature of a Thermal Electric Cooler (TEC) such as a Peltier module, a TEC Controller can be used. When a voltage is applied to a TEC, the temperatures of the sides may not reach steady-state values, and may continue to heat up/ cool down, which is undesirable if the goal is to keep the TVAC at a constant temperature. Thus, using only a power supply is not sufficient to control the Peltier modules in the desired manner.

One way of controlling the temperature of a TEC is to use a TEC Controller. The controller UW Orbital has acquired is linked here: [https://ca.robotshop.com/products/opt-lasers-temperature-tec-controller-tec-10a-24v](https://ca.robotshop.com/products/opt-lasers-temperature-tec-controller-tec-10a-24v)

<p>
A screw is used to set the desired temperature. The turning of the screw essentially sets a voltage that corresponds to a temperature. A voltmeter can be used in conjunction with a Temperature vs. Voltage chart to accurately set the desired temperature. 
</p>

<u>Circuit Schematic</u>

<image source="notion-file-block://1f48a26d-7677-8026-af8d-c781cac026f1/2d790f22-87f5-42da-9bab-d09c317706c4?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<u>Control Temperature vs. Set-Point Voltage Chart</u>

<p>
As mentioned, the potentiometer sets the desired control temperature by limiting the voltage to a specific value. The chart below is a correlation between the set-point voltage and the control temperature. 
</p>

<image source="notion-file-block://1f48a26d-7677-802a-8a8f-fbf49d49bba4/22e2842a-da7f-4f3f-b7a0-8b1063c9e81c?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<u>Questions to be answered:</u>

<ul>
<li>
If we want to cool the TVAC, or reach high temperatures, is the controller capable of doing this? 

- I.e., what is the temperature range the controller can output to the TEC?
</li>
<li>
How precise is it? 
</li>
<li>
How quickly does it respond?
</li>
<li>
Can it be automated somehow? Probably not :(
</li>
</ul>

<u>Useful Resources</u>

Choosing the correct TEC Controller to use: [https://www.youtube.com/watch?v=OI9NaVGPl7A](https://www.youtube.com/watch?v=OI9NaVGPl7A)

How to use and setup a TEC Controller: [https://www.youtube.com/watch?v=SrQ1FfFp8xo](https://www.youtube.com/watch?v=SrQ1FfFp8xo)

TEC-10A-24V User Manual: [https://optlasers.com/manual/temperature-controller-tec-10a-24v-optlasers.com.pdf](https://optlasers.com/manual/temperature-controller-tec-10a-24v-optlasers.com.pdf)

Source for Voltage vs. Temperature graph: [https://www.analogtechnologies.com/document/TEC5V4A-D.pdf](https://www.analogtechnologies.com/document/TEC5V4A-D.pdf)

<page url="https://app.notion.com/p/774c05a3431c474db95c15ac2b29b22b">
To-Do List
</page>