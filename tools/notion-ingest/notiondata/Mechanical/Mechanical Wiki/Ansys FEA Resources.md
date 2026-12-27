---
title: "Ansys FEA Resources"
notion_id: "c3502d5b3f9440e2bb85aeb5214e2ba9"
notion_url: "https://app.notion.com/p/uworbital/c3502d5b3f9440e2bb85aeb5214e2ba9"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Ansys FEA Resources.md"
---

<span color="orange">By: Alan Hu</span>

<span color="orange">Date: Compiled over 2024-2026</span>

<table-of-contents color="gray" />

This is the main page for all the resources you need to set up and perform an FEA study on our CubeSat.

<h3>
Downloading and Installing Ansys: 
</h3>

<unknown url="https://app.notion.com/p/c3502d5b3f9440e2bb85aeb5214e2ba9#3a28a26d767780d292bed313f7a867e2" alt="alias" />

<p />

### Basic simulation tutorial and resources to get started:

<p>
<mention url="https://app.notion.com/p/12e8a26d7677801f8a2ccaa68a168933">Ansys Onboarding</mention> 
</p>

<p />

### Contacts between multiple parts (for assemblies):

[Ansys Contact Types and Explanations - Mechead.com](https://www.mechead.com/contact-types-and-behaviours-in-ansys/)

[Friction - Coefficients for Common Materials and Surfaces](https://www.engineeringtoolbox.com/friction-coefficients-d_778.html)

<p />

### Preloaded Bolts

<link-preview url="https://app.notion.com/p/c3502d5b3f9440e2bb85aeb5214e2ba9#3648a26d7677803ea819fdaeef95938a" source="https://docs.google.com/spreadsheets/d/1R_6nmI7DC6UskfjGER-qIRjjiGs7Bjzksnn6i5iImaE/edit?gid=925110108#gid=925110108" />

[innovationspace.ansys.com](https://innovationspace.ansys.com/courses/wp-content/uploads/sites/5/2020/09/Connecting-Bolts-Represented-as-Beam-Elements.pdf)

[Tech Tip: Ansys Mechanical: Bolt Pre-Tensioning Using Line Bodies (Beam Elements)](https://www.youtube.com/watch?v=uU9sveBDkio)

<p />

### Random vibration

[www.instarengineering.com](https://www.instarengineering.com/pdf/resources/Instar_Vibration_Testing_of_Small_Satellites_Part_5.pdf)

[Ansys Random Vibration](http://youtube.com/playlist?list=PLKJp8cZQtryIIHhfD7qfuCtG5fQVY3mne)

[apps.dtic.mil](https://apps.dtic.mil/sti/trecms/pdf/AD1054559.pdf)

[s3vi.ndc.nasa.gov](https://s3vi.ndc.nasa.gov/ssri-kb/static/resources/19160715.pdf#page=46.54)

<link-preview url="https://app.notion.com/p/c3502d5b3f9440e2bb85aeb5214e2ba9#3648a26d76778076a131e6b9f9d407ea" source="https://docs.google.com/document/d/1XbSfzWGxzggedHY43vFT65-s0qajjByf7GIFUVBGe14/edit?tab=t.0" />

<p />

### Ansys FEA Simulation Procedure (WIP)

<ol>
<li>
Simplify and save the assembly in SolidWorks as a .stp file

1. Fasteners can be removed as we will approximate them with preloaded beam connections
2. Parts that are not structural and parts that are placeholders in CAD and can be removed and will be approximated using point masses.
   1. Examples include reaction wheels, magnetorquers, QEYNET module.
   2. PCB stack has also been removed and replaced with a point mass in previous simulations, as the boards in the assembly are placeholders.
</li>
<li>
Start a new Workbench project. Load or create the required materials in Engineering Data.

1. Typically, we keep track of our simulation setup and results in a report like [this](../Reports/Iteration%203.0%20%28Unified%29.md). Here, you can find and keep track of the required materials, boundary conditions, and mesh controls. Be sure to start your own version of a report if you are leading a new simulation.
</li>
<li>
Open Geometry in SpaceClaim and load the .stp file. Once the model is loaded, you can close spaceclaim.
</li>
<li>
Open the model in Mechanical and apply the appropriate material to each part.
</li>
<li>
Add preloaded bolts.

<toggle>
Calculating Preload Force

The preload force can be calculated using the formula

$$
F_i=kA_tS_p
$$

Where $F_p $ is the proof load, $A_t$ is the tensile area of the fastener, and $S_p$ is the proof strength of the fastener material.

$k$ usually ranges from 0.75 to 0.9, with 0.75 beineg used for non-permanent connections where fasteners are intended to be reused, and 0.9 being for permanent connections.

<p>
The tensile area, $A_t$ is standardized based on the fastener size. 
</p>
</toggle>
</li>
<li>
Select the appropriate contact types. <mention url="https://app.notion.com/p/c3502d5b3f9440e2bb85aeb5214e2ba9#3598a26d767780a28986ddde0bf6a06b">özgün Ansys Contact Types and Explanations - Mechead.com</mention> 
</li>
<li>
Mesh. For parts with simpler geometry, you can use a hex dominant mesh. Parts with more complex geometry will require a tetrahedral mesh. Generally, a tetrahedral mesh can model complex geometry better, but requires more elements to achieve the same accuracy as a hex mesh. For some parts, you will need to play around with both the mesh type and element sizing to find settings that mesh successfully.
</li>
<li>
Add boundary conditions.

1. Fixed supports: you will need to consider how the satellite is secured when inside the deployment pod. For our 3U designs, we fix the corner rails where the CubeSat touches the deployment pod as shown [here](../Reports/Iteration%203.0%20%28Unified%29.md#3fc8a26d7677801a89d5fabb0d75654d).
2. Loads: you will need to consider what loads the CubeSat is subject to during launch. In the past, the CSDC specified the loads, however, since CSDC probably doesn’t exist anymore, the loads applied will depend on the latest competition we are desiging for.
   1. For random vibration, we used to use the profile provided for CSDC. Since CSDC does not exist anymore (probably), the NASA GEVS profile will be used going forward.
</li>
<li>
Solve
</li>
<li>
Results and post-processing

<ol>
<li>
Use von-Mises yield criterion for ductile materials 
</li>
<li>
Check that expected stresses occur where preloaded bolts are used
</li>
<li>
Check that parts are not deforming into each other (clipping/interfering). This could indicate an issue with the contacts used.
</li>
</ol>
</li>
</ol>

<p />

### For Leads

- The licenses need to be renewed every year. You can do it at the link here.
  - [Free Software for Student Design Teams \| Ansys Partnership](https://ansys.synopsys.com/academic/students/student-teams)
  - For STK, email the Ansys contact (Vishal Ganore)

<p />