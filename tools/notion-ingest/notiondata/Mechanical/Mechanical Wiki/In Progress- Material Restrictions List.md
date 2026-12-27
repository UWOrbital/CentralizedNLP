---
title: "In Progress: Material Restrictions List"
notion_id: "d3c8d18eb73649a984570e9f0f867d57"
notion_url: "https://app.notion.com/p/uworbital/d3c8d18eb73649a984570e9f0f867d57"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/In Progress- Material Restrictions List.md"
---

<span color="orange">By: </span><span color="orange"><mention url="user://0824df53-9f79-48e6-ac6f-a1daa82412b7/mkizilta@uwaterloo.ca">Melda Kızıltan</mention></span><span color="orange"> </span>

<span color="orange">Date: October 11, 2021</span>

<callout icon="❗" color="gray_bg">
These are subject to change at any time! This document may not include every single thing to be weary of. If you have any questions or concerns, contact the Mechanical Team for consulting.
</callout>

---

<table-of-contents color="gray" />

---

<h1 color="blue_bg">
Executive Summary
</h1>

This document serves as a reference point and quick reference sheet for certain materials that should be strongly avoided or are impermissible due to competition regulations. For a complete list without the explanations behind them, skip to the Conclusion.

<h1 color="green_bg">
Introduction
</h1>

<columns>
<column ratio="50">
This materials list takes into account several different kinds of materials - any of which are relevant to multiple sub teams (including Business for export laws and CSDC rule violations).

Not every material in this list will violate a rule, but would not be wise to use in our cubesat.

Materials questions should be directed to the Mechanical Sub Team and the author of this article.
</column>
<column ratio="50">
### Legend of major risks:

🔥 = Flammability risk

💣 = Explosive risk

💀 = Toxic

⚡ = Short Circuit

✈️ = Export issue

🔩 = Corrosive
</column>
</columns>

<h1 color="orange_bg">
Body
</h1>

### <span color="orange_bg">Metals</span>

<b>Steel </b>🔩

Because our frame is made of aluminum, steel poses a serious <b>corrosion risk</b> to the frame. Galvanized metals are metals that have been coated with another metal that is more reactive and will thus corrode before the primary metal. The electronegativity potential between steel and aluminum will cause the aluminum to corrode at an accelerated pace in the presence of a corrosive environment. The outside of the aluminum frame is anodized, but the interior architecture will not be and thus this risk is one to consider. \[1\]

<span color="red">Violates: \[DIETR-0100\] Space Debris</span>

<b>Magnesium </b>🔥 💣

Magnesium is a metal that poses as a <b>flammability and explosion risk</b>. It commonly catches fire during machining processes, making it very expensive to machine. In addition, it reacts violently with fire, making it difficult to put out. Because of it's flammable nature, it is often used in fireworks and was used on bombs in WW2. In addition, magnesium is a highly reactive metal in general and is almost always put in a compound to stabilize it. The flammability and explosion risk is greater for it's powdered form due to increased surface area. \[2\]

<span color="red">Violates: \[DIETR-0110\] Pyrotechnic Devices</span>

<b>Pure Tin Plating </b>⚡

Pure tin finishes are susceptible to the spontaneous growth of electrically conductive single crystal structures known as<b> tin whiskers</b>. Over time these whiskers may grow to be several millimeters (mm) long. Tin whiskers are capable of causing electrical failures ranging from parametric deviations to sustained plasma arcing that can result in catastrophic short circuits. \[3\]

<b>Cadmium Plating </b>⚡ 💀

Cadmium is known to <b>sublimate</b> in a hard vacuum environment (especially at temperatures above 75°C). The sublimation products, which are conductive, can redeposit resulting in short circuits. The sublimation products may also interfere with sensitive optics. Cadmium is subject to the spontaneous growth of <b>Cadmium whiskers</b>. The propensity of Cadmium to grow whiskers appears to be lower than that of zinc and especially tin. Cadmium whiskers (like tin whiskers) grow spontaneously and are capable of causing electrical failures ranging from parametric deviations to sustained plasma arcing that can result in catastrophic short circuits (see above for more on the danger of whiskers). In addition, cadmium is <b>toxic</b>. \[4\]

<span color="red">Violates: \[DIETR-0100\] Space Debris</span>

<b>Zinc Plating </b>⚡

Zinc is known to <b>sublimate</b> in a vacuum environment (especially at elevated temperatures). The sublimation products are conductive and can result in short circuits. Zinc is subject to the spontaneous growth of <b>Zinc whiskers</b>. Zinc whiskers (like tin whiskers) grow spontaneously and are capable of causing electrical failures ranging from parametric deviations to sustained plasma arcing that can result in catastrophic short circuits. \[5\]

<span color="red">Violates: \[DIETR-0100\] Space Debris</span>

<p />

Adhesives

We can use LocTite: [https://llis.nasa.gov/lesson/6937](https://llis.nasa.gov/lesson/6937)

<p />

### <span color="orange_bg">CSDC Restrictions</span>

<callout icon="❗" color="gray_bg">
There are more sub team restrictions from the <b>CSDC</b>, only mech and materials focused ones are listed here
</callout>

1. <b>\[CSDC-0600\] 5.1.1 Exportable Technology</b><br />"<i>The spacecraft shall only contain components which can be exported from Canada to any of the following countries without restrictions: India, Russia, United States, French Guyana, New Zealand.<br /></i><i><b>Comment:</b></i><i> The CSDCMS will manage any export permit paperwork and/or any required interfacing with the Canadian Government regarding the export of the satellite for launch.</i>" [https://www.csdcms.ca/documents/CubeSat\_DC/CSDC\_Rules\_6a\_2021-23.pdf](https://www.csdcms.ca/documents/CubeSat_DC/CSDC_Rules_6a_2021-23.pdf)
2. <b>\[DIETR-0030\] Spacecraft Structure Material</b><br />"<i>Aluminum 7075, 6061, 5005, and/or 5052 shall be used for both the main spacecraft structure and the corner rails.</i>" [https://www.csdcms.ca/documents/CubeSat\_DC/CSDC\_DIETR\_6a.pdf](https://www.csdcms.ca/documents/CubeSat_DC/CSDC_DIETR_6a.pdf)
3. <b>\[DIETR-0080\] Spacecraft Material Out-gassing</b><br />"<i>Spacecraft materials shall satisfy the following low-out-gassing requirements to prevent contamination of other spacecraft during integration, testing, and launch:<br />• Total Mass Loss (TML) ≤ 1.0%.<br />• Collected Volatile Condensable Material (CVCM) ≤ 0.1%.</i>" [https://www.csdcms.ca/documents/CubeSat\_DC/CSDC\_DIETR\_6a.pdf](https://www.csdcms.ca/documents/CubeSat_DC/CSDC_DIETR_6a.pdf)
4. <b>\[DIETR-0100\] Space Debris</b><br />"<i>All parts shall remain attached to the spacecraft during launch, ejection, and operation. The spacecraft shall not create space debris.</i>" [https://www.csdcms.ca/documents/CubeSat\_DC/CSDC\_DIETR\_6a.pdf](https://www.csdcms.ca/documents/CubeSat_DC/CSDC_DIETR_6a.pdf)
5. <b>\[DIETR-0110\] Pyrotechnic Devices</b><br />"<i>Pyrotechnic devices shall not be used. </i><i><b>Comment</b></i><i>: Electrically-operated melt-wire systems for deployables are permitted.</i>" [https://www.csdcms.ca/documents/CubeSat\_DC/CSDC\_DIETR\_6a.pdf](https://www.csdcms.ca/documents/CubeSat_DC/CSDC_DIETR_6a.pdf)
6. <b>\[DIETR-0125\] Secondary Locking</b><br />"<i>CubeSats shall use a secondary locking feature for fasteners external to the CubeSat chassis. An acceptable secondary locking compound is LocTite. Other secondary locking methods must be approved prior to use</i>." [https://www.csdcms.ca/documents/CubeSat\_DC/CSDC\_DIETR\_6a.pdf](https://www.csdcms.ca/documents/CubeSat_DC/CSDC_DIETR_6a.pdf)

<p />

### <span color="orange_bg">Export Laws</span>

1. <b>Restriction of Hazardous Substances Directive<br /></b>Restrictions on electronics entering the EU. <b><span color="red">We are exempt</span></b> → "<i>This Directive does not apply to: b. equipment designed to be sent into space;</i>" [https://en.wikipedia.org/wiki/Restriction\_of\_Hazardous\_Substances\_Directive#Scope\_exclusions](https://en.wikipedia.org/wiki/Restriction_of_Hazardous_Substances_Directive#Scope_exclusions)
2. <b>\[CSDC-0600\] 5.1.1 Exportable Technology</b><br />"<i>The spacecraft shall only contain components which can be exported from Canada to any of the following countries without restrictions: India, Russia, United States, French Guyana, New Zealand.<br /></i><i><b>Comment:</b></i><i> The CSDCMS will manage any export permit paperwork and/or any required interfacing with the Canadian Government regarding the export of the satellite for launch.</i>" [https://www.csdcms.ca/documents/CubeSat\_DC/CSDC\_Rules\_6a\_2021-23.pdf](https://www.csdcms.ca/documents/CubeSat_DC/CSDC_Rules_6a_2021-23.pdf)

<p />

<h1 color="pink_bg">
Conclusion
</h1>

Final list of materials to avoid:

### <span color="pink_bg">Metals</span>

- Steel 🔩
- Magnesium 🔥 💣
- Pure Tin Plating ⚡
- Cadmium Plating ⚡ 💀
- Zinc Plating ⚡

<h1 color="purple_bg">
References
</h1>

\[1\] [https://galvanizeit.org/design-and-fabrication/design-considerations/dissimilar-metals-in-contact](https://galvanizeit.org/design-and-fabrication/design-considerations/dissimilar-metals-in-contact)

\[2\] [https://firefighterinsider.com/magnesium-flammable/](https://firefighterinsider.com/magnesium-flammable/)

\[3\] [https://nepp.nasa.gov/npsl/prohibited/tin\_prohibition.htm](https://nepp.nasa.gov/npsl/prohibited/tin_prohibition.htm)

\[4\] [https://nepp.nasa.gov/npsl/prohibited/cadmium\_prohibition.htm](https://nepp.nasa.gov/npsl/prohibited/cadmium_prohibition.htm)

\[5\] [https://nepp.nasa.gov/npsl/prohibited/zinc\_prohibition.htm](https://nepp.nasa.gov/npsl/prohibited/zinc_prohibition.htm)

<p />

<p />