---
title: "In Progress: Aluminum 7075, T6-6061, 5005, and 5052"
notion_id: "98b3d36ff5be4d20a1ba9bc8d8bd6ae7"
notion_url: "https://app.notion.com/p/uworbital/98b3d36ff5be4d20a1ba9bc8d8bd6ae7"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/In Progress- Aluminum 7075, T6-6061, 5005, and 5052.md"
---

<p>
<span color="orange">By: </span><mention url="user://0824df53-9f79-48e6-ac6f-a1daa82412b7/mkizilta@uwaterloo.ca">Melda Kızıltan</mention> 
</p>

<span color="orange">Date: November 19, 2021</span>

<callout icon="❗" color="gray_bg">
Not all material properties my have been taken into account, this document may updated with such properties
</callout>

---

<table-of-contents color="gray" />

---

<h1 color="blue_bg">
Executive Summary
</h1>

This paper serves as a reference point for material property values for aluminum 7075, 6061, 5005 and 5052. There are comparison charts and definitions of each discussed material property to further the reader's understanding of the topic. The goal is to determine which kind of aluminum would best serve for the frame of the cubesat or the internal structure.

<h1 color="green_bg">
Introduction and Definitions
</h1>

<callout icon="⚠️" color="yellow_bg">
This paper focuses heavily on the basics of material science. It is recommended that the reader does some independent research regarding stress vs. strain, plastic vs elastic deformation, ductile transition temperature, and other such terms if the explanation in the toggle isn't sufficient. If you are in first year, you will learn this information in your materials course - depending on the program. Feel free to contact <mention url="user://0824df53-9f79-48e6-ac6f-a1daa82412b7/mkizilta@uwaterloo.ca">Melda Kızıltan</mention> for a crash course.
</callout>

<columns>
<column ratio="50">
<p color="green_bg">
This paper will look at the following material properties, click the toggle to see their definition \[1\]:
</p>

<toggle>
Thermal Conductivity

Thermal conductivity is a measure of the quantity of heat that flows through a material. It is measured as one degree per unit of time, per unit of cross-sectioned area, per unit of length. <span color="green_bg">Higher value = Higher thermal conductivity</span>
</toggle>

<toggle>
Thermal Expansion

The tendency of a material to change in volume, length, density and/or area due to a change in temperature.

<b><span color="green_bg">Generally</span></b><span color="green_bg">, Higher temperature = Greater thermal expansion\* </span>

\*not true for materials like natural rubber
</toggle>

<toggle>
Corrosion Resistance

Corrosion resistance describes a material’s ability to prevent natural chemical or electro-chemical attack by atmosphere, moisture or other agents. Corrosion takes many forms including pitting, galvanic reaction, stress corrosion, parting, inter-granular, and others. Corrosion resistance may be expressed as the maximum depth in mils to which corrosion would penetrate in one year; it is based on a linear extrapolation of penetration occurring during the lifetime of a given test or service.

<span color="green_bg">Higher value = Less resistant to corrosion</span>
</toggle>

<toggle>
Density

Density, often expressed as pounds per cubic inch, or grams per cubic centimeter, etc., describes the mass of the alloy per unit volume. The density of the alloy will determine how much a component of a certain size will weigh.

<span color="green_bg">Higher value = Heavier/More Dense</span>
</toggle>

<toggle>
Ductility

Ductility is the ability of a material to deform plastically (that is, stretch) without fracturing and retain the new shape when the load is removed. Think of it as the ability to stretch a given metal into a wire. Ductility is often measured using a tensile test as a percentage of elongation, or the reduction in the cross sectional area of the sample before failure.

❗Ductility changes rapidly at the <u>ductile transition temperature</u>. This varies for each material.

<span color="green_bg">Higher value = Easier to stretch into wires</span>
</toggle>

<toggle>
Malleability

Malleability, a physical property, describes a metal’s ability to be formed without breaking. Pressure, or compressive stress, is used to press or roll the material into thinner sheets. A material with high malleability will be able to withstand higher pressure without breaking.

<span color="green_bg">Higher value = Easier to mold into different shapes</span>
</toggle>

<toggle>
Elasticity

Elasticity describes a material’s tendency to return to its original size and shape when a distorting force is removed. This means that any distortions are only temporary and not permanent. (Opposite of plasticity) Materials transition from elastic behavior to plastic at the yield point (see below, Point B) \[2\].

<image source="notion-file-block://afb4469d-ad43-4fa5-a29e-ea05af2eb666/60c3e293-5637-4b75-9135-f8416b3f572d?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

<span color="green_bg">"Bigger" elastic region/later the yield point = the material can be temporarily deformed for greater amounts of stress and strain before permanent deformation</span>
</toggle>

<toggle>
Plasticity

Plasticity describes the tendency of a certain solid material to hold its new shape when subjected to forming forces. It is the quality that allows materials to be bent or worked into a permanent new shape. Materials transition from elastic behavior to plastic at the yield point (see below, Point B) \[2\].

<image source="notion-file-block://5aeb3a28-24ec-4dd3-b06b-df7e0153b6f4/60c3e293-5637-4b75-9135-f8416b3f572d?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

<span color="green_bg">"Bigger" plastic region/earlier the yield point = the material can be temporarily deformed for lesser amounts of stress and strain before permanent deformation</span>
</toggle>

<toggle>
Stiffness

The stiffness of a metal is often measured by the Young’s Modulus, which compares the relationship between stress (the force applied) and strain (the resulting deformation). The higher the Modulus – meaning greater stress results in proportionally lesser deformation – the stiffer the material. Glass would be an example of a stiff/high Modulus material, where rubber would be a material that exhibits low stiffness/low Modulus.

<span color="green_bg">Higher modulus value = Stiffer material</span>
</toggle>

<toggle>
Fracture Toughness

Impact resistance is a measure of a material’s ability to withstand a shock. The effect of impact – a collision that occurs in a short period of time – is typically greater than the effect of a weaker force delivered over a longer period.

This can be measured using a Charpy or Izod test \[3\]:

<image source="notion-file-block://e7d402e8-1f0f-4c45-853d-a0cda9c6d350/223deddf-1d0c-46d3-b4cd-a3b641ea73b5?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

<span color="green_bg">Higher fracture toughness = More prone to </span><span color="green_bg"><u>ductile</u></span><span color="green_bg"> fracture</span>

<span color="green_bg">Lower fracture toughness = More prone to </span><span color="green_bg"><u>brittle</u></span><span color="green_bg"> fracture</span>
</toggle>

<toggle>
Toughness

Measured using the Charpy impact test similar to Impact Resistance, toughness represents a material’s ability to absorb impact without fracturing at a given temperature. Since impact resistance is often lower at low temperatures, materials may become more brittle. Related to the <u>ductile to brittle transition temperature</u>.

<span color="green_bg">Higher toughness = greater impact force absorbed</span>
</toggle>

<toggle>
Hardness

Hardness is defined as a material’s ability to resist plastic deformation. Typically, the harder the material, the better it resists wear or deformation. The term hardness, thus, also refers to local surface stiffness of a material or its resistance to scratching, abrasion, or cutting. Hardness is measured by employing such methods as Brinell, Rockwell, and Vickers, which measure the depth and area of a depression by a harder material, including a steel ball, diamond, or other indenter.

<span color="green_bg">Values depend on the test. Greater the plastic deformation = Lower hardness</span>
</toggle>

<toggle>
Wear Resistance

Wear resistance is a measure of a material’s ability to withstand the effect of two materials rubbing against each other. This can take many forms including adhesion, abrasion, scratching, gouging, galling, and others. When the materials are of different hardness, the softer metal can begin to show the effects first, and management of that may be part of the design. Even rolling can cause abrasion because of the presence of foreign materials. Wear resistance may be measured as the amount of mass lost for a given number of abrasion cycles at a given load.

<span color="green_bg">Greater mass loss = Lower wear resistance</span>
</toggle>
</column>
<column ratio="50">
<p color="green_bg">
The following factors deal with stress, strain, and strength\*:
</p>

<toggle>
Fatigue Strength

Fatigue can lead to fracture under repeated or fluctuating stresses (for example loading or unloading) that have a maximum value less than the tensile strength of the material. Higher stresses will accelerate the time to failure, and vice versa, so there is a relationship between the stress and cycles to failure. Fatigue limit, then, refers to the maximum stress the metal can withstand (the variable) in a given number of cycles. Conversely, the fatigue life measure holds the load fixed and measures how many load cycles the material can withstand before failure.

<span color="pink">\*Note that this is generally considered for regular, cyclic stress</span>

<p color="green_bg">
More load cycles before failure = Greater Fatigue Strength
</p>
</toggle>

<toggle>
Shear Strength

Shear strength is a consideration in applications like bolts or beams where the direction as well as the magnitude of the stress is important. Shear occurs when directional forces cause the internal structure of the metal to slide against itself, at the granular level.

It's equation is as follows: $\tau = \frac F A$

where $\tau$ is the shear <b>stress</b>, $F$ is the applied force, and $A$ is the cross-sectional area

<p color="green_bg">
Larger force & Smaller area = Larger shear stress
</p>
</toggle>

<toggle>
Tensile Stress

This is the force per unit area, associated with stretching in the <b>elastic region</b>. Once in the plastic region of deformation, stretching becomes necking which is a permanent form of deformation. Different then tensile strength because this can be described a "static" stress. As in, when s rope is in tension, it is undergoing tensile stress. If the rope snaps, it has reached it's Ultimate Tensile Strength (more below).

The formula for tensile stress is as follows: $\sigma = \frac F A$

where $\sigma$ is the tensile stress, $F$ is the applied force, and $A$ is the cross-sectional area.

<p color="green_bg">
Larger force & Smaller area = Larger tensile stress
</p>
</toggle>

<toggle>
Tensile Strength/Ultimate Strength

Very similar to tensile stress, tensile strength refers to the amount of tensile stress a section of metal can withstand before it breaks. In lab testing, the metal will elongate but return to its original shape through the area of elastic deformation. When it reaches the point of permanent or plastic deformation (measured as Yield), it retains the elongated shape even when load is removed. At the Tensile point, the load causes the metal to ultimately fracture. This measure helps differentiate between materials that are brittle from those that are more ductile. See below for where the Ultimate Tensile Strength (UTS) occurs on a stress-strain graph \[4\]

<image source="notion-file-block://41a464c4-ec6d-4632-a064-0ce5b37af5fc/02f4a095-d14d-4116-ab8a-bb549f1a0238?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

The formula is as follows: $s = \frac P A$

where $s$ is the tensile strength, $P$ is the force required to break, and $A$ is the cross-sectional area

<p color="green_bg">
Larger force & Smaller area = Larger tensile strength
</p>
</toggle>

<toggle>
Yield Strength

Similar in concept and measure to Tensile Strength, Yield Strength describes the point after which the material under load will no longer return to its original position or shape. Deformation moves from elastic to plastic. This is where we transition from elastic stretching to plastic, permanent necking. Design calculations include the Yield Point to understand the limits of dimensional integrity under load. See below for a comparing table between Yield Strength and UTS:

<image source="notion-file-block://739bde0b-ea64-4696-a305-69e7d34c6149/f4cbfaee-006b-4729-be6b-a0301be303c5?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<p color="green">
<span color="pink">\*Note that "strength" can be considered the same as stress in some cases. In other cases a special equation or even estimation is required to give an approximation.</span>
</p>

<p />

<p color="green_bg">
The following factors are for manufacturing and production:
</p>

<toggle>
Cold Workability
</toggle>

<toggle>
Machinability
</toggle>

<toggle>
Brazability
</toggle>

<toggle>
Weldability (Gas/Arc)
</toggle>
</column>
</columns>

<p />

<h1 color="orange_bg">
Body
</h1>

- Similar to essay bodies and will be where you will be explaining, in a detail that is<br />relevant to the team, ideas you learned from readings
- Feel free to include photos, graphs and/or tables to help you explain
- Be sure to separate subtopics with headers
- Be sure to cite any information/photos not your own (preferably in IEEE standards, but<br />any citation standard will be fine)

<h1 color="pink_bg">
Conclusion
</h1>

- Summary of insights in the body section
- Provides recommendations to the team on what can be done
- You can add decision matrices, final evaluations, and other things to validate your conclusion (if not already done in the body section)

<h1 color="purple_bg">
<span color="purple_bg">References</span>
</h1>

1. D. Olsen, “How to evaluate materials - properties to consider,” MetalTek, 09-Dec-2020. \[Online\]. Available: [https://www.metaltek.com/blog/how-to-elevate-materials-properties-to-consider/](https://www.metaltek.com/blog/how-to-elevate-materials-properties-to-consider/). \[Accessed: 30-Aug-2021\].
2. tomtomtom1, “Understanding yield strength & stress strain curve,” Physics Forums \| Science Articles, Homework Help, Discussion, 13-Oct-2018. \[Online\]. Available: [https://www.physicsforums.com/threads/understanding-yield-strength-stress-strain-curve.957541/](https://www.physicsforums.com/threads/understanding-yield-strength-stress-strain-curve.957541/). \[Accessed: 30-Aug-2021\].
3. “Impact testing IZOD AND CHARPY,” Impact Solutions, 25-Apr-2018. \[Online\]. Available: [https://www.impact-solutions.co.uk/impact-testing/](https://www.impact-solutions.co.uk/impact-testing/). \[Accessed: 30-Aug-2021\].

I think this link would prove to be very useful for research —> [https://apps.fcc.gov/els/GetAtt.html?id=205628&x=#:\~:text=Stainless steel 6-32 and,inserted for back-out protection.&text=There no pressure vessels%2C hazardous or exotic materials](https://apps.fcc.gov/els/GetAtt.html?id=205628&x=#:~:text=Stainless%20steel%206%2D32%20and,inserted%20for%20back%2Dout%20protection.&text=There%20no%20pressure%20vessels%2C%20hazardous%20or%20exotic%20materials).

4. G. Mathers, “Mechanical testing - tensile testing part 1,” <i>TWI</i>. \[Online\]. Available: [https://www.twi-global.com/technical-knowledge/job-knowledge/mechanical-testing-tensile-testing-part-1-069](https://www.twi-global.com/technical-knowledge/job-knowledge/mechanical-testing-tensile-testing-part-1-069). \[Accessed: 20-Nov-2021\].

<h1 color="gray_bg">
Fun Related Reads
</h1>

1. [Materials and Manufacturing at NASA](https://www.nasa.gov/centers/johnson/pdf/584729main_Wings-ch4c-pgs200-225.pdf)

<p />