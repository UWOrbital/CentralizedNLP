---
title: "Design for Manufacturing Principles (DFM)"
notion_id: "b4685486734d4bd781e2eae6e24b13d6"
notion_url: "https://app.notion.com/p/uworbital/b4685486734d4bd781e2eae6e24b13d6"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Design for Manufacturing Principles (DFM).md"
---

<span color="orange">By: </span><span color="orange"><mention url="user://56d8d24a-4209-473a-ba3b-54d8f1a0d5f7/ommpatel3@gmail.com">Om Patel</mention></span><span color="orange"> </span>

<span color="orange">Date: September 30, 2023</span>

---

<table-of-contents color="gray" />

---

<h1 color="green_bg">
Introduction
</h1>

Oftentimes, the parts we design in CAD cannot actually be manufactured in the real world, due to limitations with manufacturing methods. Because of this, engineers should be mindful of these constraints when designing parts. These set of considerations are called “Designing for Manufacture.”

This document goes over DFM guidelines for parts that are to be milled (manually, or with a 3-axis CNC). It will walk through examples of parts manufactured by the team and how they were be designed for easier manufacture.

<h1 color="orange_bg">
Body
</h1>

## Interior Corners

- Because milling involves a spinning bit, it is impossible to cut interior corners that meet at 90 degrees, and there will always be a radius left behind corresponding to the radius of the endmill being used.

<columns>
<column ratio="62.5">
<image source="notion-file-block://e5421732-eccc-471d-a257-9fd129910d4e/02a3aa92-c69d-4611-9efd-3f08356f4b0c?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</column>
<column ratio="37.5">
the part on the left shows what someone may have designed, the one on the right is what the mill is actually capable of producing.

<p />
</column>
</columns>

Consider our initial design for the side panels with corner rails. There are 2 ways to design around this:

<image source="notion-file-block://ac3b76f7-0017-4ecb-af5a-8f728b8b98fe/a5c1af80-c44f-4ed9-9b2e-dac267ccd23e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

<columns>
<column ratio="50">
### Filleted Corners

If we design our corners to instead be rounded, we will be able to produce them. In this case, an endmill with the same radius of the fillet can follow the path shown below:

<image source="notion-file-block://77afb4c9-a95d-411a-a948-52ca6598a592/802ac1b9-4da8-423e-a0b4-496c97c96791?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</column>
<column ratio="50">
### Undercuts

An undercut is when we remove some additional material so that a piece can still fit in, as if there was a sharp corner. Usually, we would do this if the part we are designing needs to interface with another part with square corners. For example, if another part with square corners were to mate with this one, fillets would not work.

<image source="notion-file-block://17828e91-8d07-4a7d-9dff-fe055501f6d5/321f8151-35f2-4d8c-a3ec-66e8c8c06064?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

<image source="notion-file-block://ad67871a-c63d-4380-8f40-86cfb7b8ad4e/02310d2f-9c17-4f42-a94c-12906491403f?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

With undercuts, such a piece would be able to fit in, but at the cost of removing additional material which may affect the FEA of the part.
</column>
</columns>

## Deep Pockets

- When milling pockets, try to keep the depth below 3x the diameter of the endmill to be used.

<image source="notion-file-block://e8cb392d-cb04-45d6-8ce5-6e31324480c6/e8f36cbe-f33e-4dae-8841-1f362a5e7955?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

- Anything more will likely require multiple passes, which will drive up machining time. Attempting to make such a cut in a single pass increases the risk of chatter, and it is possible that the shop might not have a long enough endmill.

<callout icon="💡" color="gray_bg">
<b>Chatter</b>: Vibrations in the workpiece when milling, which result in wavy and imprecise surfaces<br />It can be caused by a variety of things, such as milling too fast, not fixturing the part properly or trying to cut too deep/wide in a single pass
</callout>

## Overhangs/tool reach

- Because the endmill is connected to a shank, which is conencted to the mill itself, care has to be taken so these parts do not collide with the part. For example:

<columns>
<column ratio="31.25">
<image source="notion-file-block://bffa5742-5e86-4a70-94e9-285ba66b5834/6877369b-bdd7-4666-8ffc-24e65d056c16?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</column>
<column ratio="68.75">
For the part on the left, the slot cannot be milled as it would require the mill to crash into the part. There is no way to mount the part to mitigate this since there is no way an endmill can reach the slot.
</column>
</columns>

- In order to get around this, we could add fillets and mill it on its side, as shown below:

<image source="notion-file-block://f3470fcd-3129-4c20-a879-972cf6e6b45c/1ec3a034-3b31-4f9f-8365-12ce84a1462c?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

## Curved Geometries

- Since in manual mills, movement in the 3 axes is done manually, it becomes hard to make any exterior chamfers or curved/angled cuts without additional tooling (such as a rotary table). This is because it is really only possible to move in one axis at a time in a manual mill.
- For example, the following shape is not ideal for milling
  <image source="notion-file-block://906f44c8-353c-46be-8eb9-bbf20c312b0c/ee9db2a1-bb77-47e6-b16e-f39984bcd23e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

<columns>
<column ratio="50">
First, the exterior curves can’t be milled manually. Since the geometry requires the endmill to move in a curved path, manually rotating the x and y axis cranks in the correct combination to follow this path is impossible.

<image source="notion-file-block://3b5a9a44-36e8-43ae-adf5-0b03d40290af/35a1266d-dbb0-4a2b-bf56-43c079b98059?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</column>
<column ratio="50">
Also, the angled slot cannot be milled for the same reason. If we wanted to mill this, we would require a fixture in order to hold the part in such a way that the slot is completely in the x or y direction.

<image source="notion-file-block://45b4dbc5-a379-43bd-bbc1-8eeda07c2b5d/73a4596d-b422-4ae9-9a05-507e4fc0b236?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</column>
</columns>

- Note that CNC’s can cut these geometries, since they use motors to control movement and can move in a combination of the 3 axes.

## Tolerancing

<ul>
<li>
The readouts on the ESMS mills have a resolution of 0.005mm. <br />While in CAD, you can design parts with extremely specific dimensions (eg. 1.2345mm), there are limitations to what can actually be produced. Practically speaking, you can really only machine up to +-0.01mm at the ESMS due to inherent machining inaccuracy and readout resolution. But this is plenty accurate for most applications. 
</li>
</ul>

<h1 color="pink_bg">
Conclusion
</h1>

- When designing for milling, the main points to consider are:
  - sharp inside corners should be filleted
  - try not to go over a 3:1 depth:diameter ratio for milled features
  - Think about how the endmill will get to a certain cut, when deciding on the best position for a feature
  - Exterior fillets and angled cuts require a lot of setup on a 3-axis mill and should be avoided
  - In reality, parts are never exactly sized as their cad/drawings. All machining has some level of inaccuracy.
- DFM involves understanding how the mill itself operates, a skill which is best gained by experiential learning. Going to the shop a few times and milling parts will help you get an understanding of the limitations and capabilities of a mill.
- Feel free to ping <mention url="user://56d8d24a-4209-473a-ba3b-54d8f1a0d5f7/ommpatel3@gmail.com">Om Patel</mention> if you have any questions!