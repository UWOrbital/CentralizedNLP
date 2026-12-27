---
title: "FEA"
notion_id: "33c74cd5df034dd1976c1f709f568ee0"
notion_url: "https://app.notion.com/p/uworbital/33c74cd5df034dd1976c1f709f568ee0"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/FEA.md"
---

<span color="orange">By: Ana Cincarevic and Matthew Ong</span>

<span color="orange">Date: November 11, 2021</span>

<callout icon="❗" color="gray_bg">
Will be updated for more theory (such as principal stresses, transformed stresses)
</callout>

---

<table-of-contents color="gray" />

---

<h2 color="brown_bg">
Background Information
</h2>

Factors that affect the structure of the CubeSat are <span color="blue">mass, stiffness, and strength</span> of the material chosen. Different materials contain different properties, which is why it’s important to choose the right material for the CubeSat structure based on its properties. Performing FEA on the structure will dispute near-accurate results while avoiding the challenges of building and testing different CubeSats based on structure and materials.

How does FEA work? It breaks down a structure into a finite number of elements, a large number of sections that will each be analyzed by doing advanced math calculations to predict the behaviour of each element. Then, all the calculated behaviours of each element, or section, are added together, using a computer, to determine how the structure as a whole will behave under the same conditions. FEM is very different and requires an advanced background in math. This is why FEA can now be calculated entirely using a computer. It is possible to test these properties on a structure without having to do advanced calculations.

FEM involves the use of partial differential equations. An approximation of these equations can be made based on different types of discretization methods that approximate the Partial Differential Equations using numerical methods. The <span color="blue">solution to the PDEs is represented by dependent variables, such as structural displacements</span>. The first step of FEM is weak formulation of the PDE. This form can be obtained from pointwise PDEs by introducing test functions, multiplying the PDEs with these test functions, and then integrating them over the modelled domain.

As stated already, the design of space structural systems is dictated by mass, stiffness, and strength requirements. For the FEA of the CubeSat, three launch loading scenarios must be considered: quasi static analysis, modal analysis, and vibrations analysis.

<span color="blue">Quasi-static events are where the loads are independent of time of vary slowly, so the dynamic effect is very small</span>. The system is assumed to be static even though it’s not. This form of analysis <span color="blue">ignores the effect of inertia, damping, and frequency</span>. The quasi static loads are normally calculated by <span color="blue">combining both static and dynamic load contributions</span>. The maximum amplitude of these loads is generally determined at the end of the first stage burn because of the weaker mass of the launcher for the same amount of thrust. A high stress concentration occurs at the mount area with the satellite launch pad. To perform this analysis, four corners of the CubeSat are used as boundaries and a mesh is created. The point of inertia is set to the centre of the circle. For the load, the boundary conditions are at the top and bottom faces of the corners. This is set using boundary condition manager. The application of loads can be adjusted using the load manager.

<toggle>
More information

Mode analysis evaluates natural frequency and mode shape. It uses technical data to choose which eigenfrequency to test and to understand the launch pod’s resonance frequency. For example, if the CubeSat structure is more stiff and bulky, the resonance frequency will show a higher frequency level. The first step in this analysis is to determine the natural frequency (eigenfrequencies) and mode shapes of structure, also ignoring damping.

Random vibrations occur during the spacecraft launch, which are considered to be pretty severe loads for the integrity of the CubeSat internally and externally. Random vibration analysis verifies the strength and structural integrity of the satellite by introducing random vibrations through the mechanical interface. This analysis is usually performed over 20-2000Hz.

Structural analysis in ANSYS is done by choosing what kind of analysis, entering the engineering data (material), importing geometry from SolidWorks or creating a model using design modeller in ANSYS, and meshing. Boundary conditions, a fixed support, and loads (such as forces) must be added as well. It’s also a good idea to do multiple trials at different mesh densities (experimenting with the mesh parameters). Before running the FEA simulation, it is important to double check the mesh to make sure it is free of hanging nodes (this relates to the 3D surface being “water-tight”).
</toggle>

<h2 color="purple_bg">
Setting up a problem and simulation
</h2>

<p>
Stress analyses for relatively simple strcutures (trusess, beams) can have idealizations applied to make numerical analyses easier, but are approximate solutions

<ol type="i">
<li>
Mass is concrentrated at the center of gravity (Centre of Mass)
</li>
<li>
Structures can be simplified to basic geometry (lines, planes or solids) that can further be broken into smaller elements (triangles, squares, prisms, pyramids, etc.)
</li>
<li>
Safety factors (ratio of ultimate/allowable stress to actual stress) must be large (1.5-3)
</li>
</ol>
</p>

To model a body, it is best to divide it into an equivalent system of smaller bodies interconnected at two or more nodes/points and/or boundaries. You will also need to have a complete static model wherein all external forces and moments in all directions are balanced, unless a forcing function has been applied

<toggle color="brown_bg">
Slides for QS FEA Simulation on SW

→ You can do FEA analysis on bracket1 and bracket2 on our GrabCAD space. Send your results to the Leads for validation

<p />

1. Click on Simulation tab at top and select New Study at the top and static on the left

<image source="notion-file-block://bbc50c93-4064-4325-83c2-f7b643f35e83/9ebaac0d-bb98-412e-bcf2-d19c83edfc02?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Fixtures-and-Loads-Image-6.jpg" />

<image source="notion-file-block://3c9ba854-6cc3-4090-8d72-c231d5a0a34d/fe42faad-5d9c-4f4c-aeb2-470deeb455ba?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=IMG_0444.heic" />

- Parts includes all parts in window
- Connection constrains what kind of connection two interfaces make (weld/bolt/spring/rigid etc).
- Fixtures dictates fixed/roller/pin points
- External loads include a variety of load types to act on a selected feature (torque, force)
- Mesh controls how fine/coarse (translating to accuracy and resolution) the elements are

---

2. Select all parts, right click to show menu and select “Apply/Edit Material”

<image source="notion-file-block://7a10e7dd-4e34-46dc-bd63-25dccebbd40a/9693674e-b73a-44e9-b02c-edecd3db1666?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=IMG_0442.heic" />

3. Select material in materials menu and exit. Make sure all parts now have the material added to the parts name as shown above

---

4. Right click on “Mesh” to open menu and select “Create Mesh”

<image source="notion-file-block://90f7a62b-9c33-40ff-bb06-53733bbe09de/7739c5b7-eeab-4d27-8df3-81df50c27783?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=IMG_0445.heic" />

5. Choose coarseness of mesh then press the green check

Note: You can have specific mesh parameters (element width, height) in advanced

---

6. Right click on “Fixture” to open menu and select relevant faces and corresponding fixture type
   <image source="notion-file-block://90a06e5b-84a9-4814-afb3-b2c33a54b574/6c6198cc-822a-466d-b762-7fcaa0fa2d3f?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=IMG_0446.heic" />

   <image source="notion-file-block://727b2a59-1d4a-4da3-ae06-d80cd1c56740/ae36af70-ac98-4091-aa68-3f28a4b54857?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=IMG_0447.heic" />

Note: You can define unique fixtures under advanced (etc a hole feature being radially and axially fixed)

<image source="notion-file-block://7a629ec5-de9c-4e85-aab5-edbc37c7d78a/050c4df0-a1f1-4139-bb26-e162e3d1ca1b?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=IMG_0453.heic" />

---

<image source="notion-file-block://5f049a80-31ce-49d4-9fb2-a01374cc5d47/bff332fb-c35c-4567-a037-d2a55b086a00?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=IMG_0448.heic" />

7. Right click on “External Loads” and select appropriate load type
   <image source="notion-file-block://c0f950fb-418a-4215-924b-f9adf1e3bbed/3e70d09a-55a6-4413-ac15-ed252964345c?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=IMG_0449.heic" />
8. Select faces that load will act on and enter corresponding value

---

9. Either right click on “Static” and click run or click “Run this Study” at the top
10. Wait for simulation to run
    <image source="notion-file-block://81441638-32a7-4343-b171-59d878b18eb5/2626bbdc-9c6a-46cf-9f95-b51cbc2dddc3?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=IMG_0452.heic" />

Values based on worst case scenario from [paper](https://stumejournals.com/journals/mtm/2018/5/193.full.pdf)

Video instead: [https://www.youtube.com/watch?v=2LDSQMCeBBs](https://www.youtube.com/watch?v=2LDSQMCeBBs)
</toggle>

<toggle color="yellow_bg">
How to Random Vibration on SW

<ol>
<li>
Click on the Simulations tab on the top (if you cannot see this, enable it through settings)
</li>
<li>
Click new study 
</li>
<li>
Linear Dynamic > Random Vibration
</li>
<li>
Similar to QS simulation, set the material proprieties of the parts by right-clicking on Parts and Apply/Edit material
</li>
<li>
Similar to QS simulation, define fixtures
</li>
<li>
Right click on external-load and select Uniform Base Excitation. Ensure the vibration type is in acceleration (g\^2/Hz)

<ol>
<li>
For vibration tests, the vibration profile is applied in all directions one a time (select the boxes with arrows to indicate direction of vibration and put in a value of 1) 
</li>
<li>
Select curve under Vibration with Frequency and select edit
</li>
<li>
Add points (double click on point #) of the profile graph and press Save
</li>
<li>
Click view to verify if shape matches specified profile  
</li>
</ol>
</li>
<li>
Right click on the name of the study (eg Dynamic 1) and select Properties > Random Vibration Options and ensure that the bounds match the range of the profile (eg if profile starts at 20Hz, ensure lower bound is 20)
</li>
<li>
Right click damping and input damping ratio

<p>
Note: damping reduces oscillation through the loss of energy. Damping force is proportional to velocity and acts in the opposite direction similar to the spring force being proportional to displacement acting in the opposite direction 
</p>
</li>
<li>
Create mesh (may need to do interference checks or control mesh which can easily be accessed with Mesh Advisor)
</li>
<li>
Run study
</li>
<li>
Export by right clicking on results and Save as .jpg or .analysis.easm
</li>
</ol>
</toggle>

<h2 color="green_bg">
Stresses and Strains
</h2>

<p>
There are important mechanical properties and behaviour that bodies exhbit under any load. Taking a normal x-y-z coordinate space, there are (i) normal stresses and (ii) shear stresses 
</p>

<p />

<ul>
<li>
Normal stresses are considered positive when under tension  
</li>
</ul>

<image source="notion-file-block://3609611f-30ff-409e-a84c-dcc5a0c714b6/6cd0e751-3bae-4bde-b876-bb5dc19904bc?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png">
Sign convention of shear stresses when looking directly at element surface
</image>

<ol type="i">
<li>
Normal stresses act normal/perpendicular to the element surface and can create tensile or compressive forces

<ol type="i">
<li>
Pure <span color="blue">normal stress</span> is calculated by <span color="blue">$s = P/A = F/A$</span><span color="blue"> </span>where P is the normal force and A is the cross-sectional area (a) is tensile and (b) is compressive
</li>
</ol>

<image source="notion-file-block://d7d54ee7-ea2b-4a76-a3c6-0b7a4c971ddc/520ed060-e80f-4190-b342-78d04270d57a?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

1. <span color="blue">Bending normal stress</span> is calculated by<span color="blue"> </span><span color="blue">$s = Mc/I$</span> where M is the bending moment (moments that bend the object), c is the distance to the neutral-axis (no motion), and I is geometric value dependent on shape

<image source="notion-file-block://195906b5-1e1c-4a0b-b633-e58791820286/fb40aee9-ab30-4def-bf01-9bfc072a5964?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</li>
<li>
Shear stresses act along the surface and can also create tensile or compressive forces. 
</li>
</ol>

<image source="notion-file-block://3ee093af-8a24-4602-bf50-e14f3f69b89f/6f6c1e96-3e1f-46a9-8607-ed6a2bc0fd90?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

<ol>
<li>
<span color="green">Transverse shear stress, the bending load stress,</span> is calculated by <span color="green">$t = VQ/It$</span> where V is the shear force, Q is the second moment of area, I is geometric value dependent on shape and t is the thickness that V cuts. 
</li>
</ol>

<image source="notion-file-block://42cc100e-0507-409d-bb8f-68b2e1040292/725c7401-16be-4398-ab6d-4561df551f53?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

1. <span color="green">Torsion</span> is calculated by <span color="green">$t = Mc/J$</span> where M is the twisting moment (moment that twists the element), c is the distance from the centre and J is a geometric value. Think of twisting motion.

<p />

There are also two corresponding strain, or displacement from equilibrium, known as engineering strain (axial or thickness displacement) and shear strain (angular displacement) but are related to stresses

<ol type="i">
<li>
<span color="purple">$s = Ee$</span> where s is the normal stress and E is a material constant and $e = u/L = (L2-Lo)/Lo$ where L is original length and u is displacement (relative or absolute)
</li>
</ol>

<image source="notion-file-block://3dd0411e-07b9-48b4-a6e8-3c0464be4a0b/520ed060-e80f-4190-b342-78d04270d57a?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

1. <span color="pink">$t = Gc$</span><span color="green"> </span>where t is the shear stress and G is a material constant

Note: There are other factors that influence strain and therefore stress, such as Poisson's ratio which must be taken into consideration when loading in different directions.

Possion’s ratio basically tells us how a material changes not only in length if a tensile force is applied but also in diameter or in general cross-sectional area.

<image source="notion-file-block://3dc0fb8f-bd94-4bd4-bf94-175a895f4a9f/6a234454-9713-4550-b26d-708e5fe65c98?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

<p>
Above is a graph of Stress vs Strain for tensile stress. Important points to understand this graph. 
</p>

<p />

<p>
The point of 0 stress to Yield Strength stress is the region of Elastic Deformation. Basically in this region if you apply a stress and then remove that stress the object being studied returns back to its original shape, think of spring or an elastic band. In this region the Young Modulus is calculated which tells us how much stress is needed to produce a unit of strain. Stiff materials have a large Young’s Modulus like steel, whereas elastomer plastic does not. 
</p>

The region beyond Yield strength is known as plastic deformation, this is where the material will be forever changed even when the stress is removed. Ultimate Tensile Strength (UTS) is maximum stress a material can take. Necking is the point when the material begins to become very thin at the principal stress axis, occurs after UTS.

<image source="notion-file-block://1d9c1ec1-b6eb-4ac0-9818-1bc1a5523402/d4395dfc-d731-4492-8ebd-567c3637f349?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

<p color="red">
S.F. = $s_y/s_a$ (yield strength divided by applied)
</p>

<p />

Natural Frequency

<p>
Every object has a natural frequency at which it vibrates, think of a glass shattering at a certain frequency. 
</p>

<p />

We use random vibrational analysis to find the natural frequency of an object. However, as continue to vibrate an object you will find that it vibrates at multiple different frequencies. The first natural frequency is called the fundamental frequency.

<p />

## Example

<columns>
<column ratio="37.5">
<image source="notion-file-block://1ae06265-9a59-41cb-beff-da69eb4a07b7/542df2d1-1f9f-4d95-a023-3dc46082b7a1?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

<p />
</column>
<column ratio="62.5">
Solve for the dispacement/deflection of A either using statics or FEA Matrix outlined below. Note that this is one body (the line is just to demarque sections).

<p />

<p>
This value can then be used to find normal stresses, which is how FEA simulations are calculated. 
</p>

<p />

<p>
Submit your answers to <mention url="user://6d493668-823b-421e-9943-18a7934582a5/ml2ong@uwaterloo.ca">Matthew Ong</mention> 
</p>

<p />
</column>
</columns>

<h2 color="blue_bg">
Statics Calculations (can be used to verify results)
</h2>

<p color="red">
Note: If displacements <b>are not</b> directly needed, the recommended method
</p>

<ol type="i">
<li>
Determine where to cross-section
</li>
<li>
Determine reactionary forces and moments along all axes

<ol type="i">
<li>
Sum of forces = 0
</li>
<li>
Sum of Moments = Sum of (Force times lever arm) = 0
</li>
</ol>
</li>
<li>
Resolve internal forces by equilibrium

<ol type="i">
<li>
Obtain normal forces, shear forces and moments
</li>
</ol>
</li>
<li>
Calculate normal stress/strains and shear stress/strains
</li>
<li>
Verify
</li>
</ol>

<h2 color="pink_bg">
FEA Calculations (can also be used to verify results)
</h2>

<p color="red">
Note: If displacements <b>are</b> directly needed, recommended method
</p>

<ol type="i">
<li>
Determine elements to break part up (these are defined as nodes)
</li>
<li>
Resolve forces as a whole or as individual elements
</li>
<li>
Obtain a Force function in terms of displacement
</li>
<li>
Create global stiffness (combined) matrix and systems of equations \{F\} = \[K\]\{u\}

<toggle>
How to make the matrix and systems of equations

<image source="notion-file-block://35eb90f0-dc05-4daa-9999-b19f18f78913/e66b4d14-84c3-4404-9730-eb647addb36f?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png">
A solved solution with a simple one-element system
</image>

<image source="notion-file-block://daefb003-5bf4-428a-885b-4991415e2368/d1022007-8f5d-4809-9ad3-751f6efaaa0e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png">
A setup to solving a two-element system 
</image>
</toggle>

1. Create matrix with all Force functions of each node in terms of displacement

<p>
Note: If there are more unknowns than known (ie more columns than rows), you have a indeterminate system and will need to consider other equations of displacement (maximum displacement, zero displacement, displacement due to thermal loading) 
</p>
</li>
<li>
Solve simultaneously
</li>
<li>
Verify
</li>
</ol>

<h1 color="purple_bg">
<span color="purple_bg">References</span>
</h1>

[https://www.youtube.com/watch?v=vnpq5zzOS48](https://www.youtube.com/watch?v=vnpq5zzOS48)

<video source="https://www.youtube.com/watch?v=vnpq5zzOS48" />

[https://www.youtube.com/watch?v=E2-vszk4yq8](https://www.youtube.com/watch?v=E2-vszk4yq8)

<video source="https://www.youtube.com/watch?v=E2-vszk4yq8" />

[https://www.engr.uvic.ca/\~mech410/lectures/FEA\_Theory.pdf](https://www.engr.uvic.ca/~mech410/lectures/FEA_Theory.pdf)

<p />

<p>
For more information check out this Youtube channel 
</p>

<bookmark source="https://www.youtube.com/@TheEfficientEngineer" />

<p />

<h3 color="gray_bg">
Ansys and Preload Resources
</h3>

[Ansys Contact Types and Explanations - Mechead.com](https://www.mechead.com/contact-types-and-behaviours-in-ansys/)

[Bolted Joint Analysis \| MechaniCalc](https://mechanicalc.com/reference/bolted-joint-analysis#joint-stiffness)

<unknown url="https://app.notion.com/p/33c74cd5df034dd1976c1f709f568ee0#1c88a26d7677805ba8ffe4c3fc841e1b" alt="external_object_instance" />