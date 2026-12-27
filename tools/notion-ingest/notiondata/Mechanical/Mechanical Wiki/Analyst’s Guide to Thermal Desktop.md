---
title: "Analyst’s Guide to Thermal Desktop"
notion_id: "37e8a26d767780e78241e34578c356ee"
notion_url: "https://app.notion.com/p/uworbital/37e8a26d767780e78241e34578c356ee"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Analyst’s Guide to Thermal Desktop.md"
---

<table-of-contents color="gray" />

# Overview

<p>
Welcome to the Analyst’s Guide to Thermal Desktop! This software is basically the standard thermal analysis software for space applications, and it is powerful enough for general applications beyond the aerospace industry, so it’s a great tool to have. Here you will find guides on how to use all of the software’s basic features, plus some bonus stuff like custom user scripts for data processing and additional functionality. As a teaser, this is what we will be working towards: 
</p>

<toggle>
Thermal Desktop model of our CubeSat!

<image source="notion-file-block://3dd8a26d-7677-80b2-bdc5-f9c46c11b02c/31d14645-a951-4dd2-b1c8-7986ead0210b?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</toggle>

Thermal Desktop is an FEA (finite element analysis) software. What that means is it can break down geometry into a mesh consisting of a finite number of elements connected at nodes, and solve equations at each node to perform thermal analysis of the overall system. This guide will walk through the process of setting up a mesh, defining material parameters, simulation parameters, and finally, how to process the results. We hope you enjoy reading through this! If you have any questions, please don’t hesitate to reach out to our lovely thermals leads :)

Note that the following tutorial is also presented in a series of video workshops. The content is not exactly the same, but it covers the same important fundamental features of Thermal Desktop. If you’d prefer watching or to follow along, feel free to check them out as well!

- Workshop 1: [https://drive.google.com/file/d/1qKpRQT4bxyxmN0XqP2O7iMzdhPDllh5I/view?usp=sharing](https://drive.google.com/file/d/1qKpRQT4bxyxmN0XqP2O7iMzdhPDllh5I/view?usp=sharing)
- Workshop 2: [https://drive.google.com/file/d/1nk1o0oOpgPHr5Qi\_eV8fwpWpJLnli6hg/view?usp=sharing](https://drive.google.com/file/d/1nk1o0oOpgPHr5Qi_eV8fwpWpJLnli6hg/view?usp=sharing)
- Workshop 3: [https://drive.google.com/file/d/1gigtJVUpnQmwf330RPG-LlKqjr64hVQz/view?usp=sharing](https://drive.google.com/file/d/1gigtJVUpnQmwf330RPG-LlKqjr64hVQz/view?usp=sharing)

# Installation

Please find the installers here: [Ansys Download Center](https://download.ansys.com/thermalDesktop)

The team currently uses <b><u>Thermal Desktop 2025 R2</u></b>.

Note that you may need to make an Ansys account with your UW email. For the year you’d like to download, there should be a download guide containing detailed instructions. You will need to install Thermal Desktop, AutoCAD, Ansys SpaceClaim, and a variety of tools to support the SINDA/Fluint solver. If you already have some of the software installed, you may be able to reuse it. The AutoCAD version shouldn’t be critical, although it is recommended to have the same version for Thermal Desktop and SpaceClaim.

<image source="notion-file-block://3dd8a26d-7677-8011-8b58-c8efba5b3c30/d8827479-d796-4666-9cb1-1e0e5f95b339?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<p>
Please also make sure your computer is added to the team’s Ansys license! For further details, check out this page: <mention url="https://app.notion.com/p/18c8a26d767780368640cdddab7b9a99">Ansys Setup</mention> 
</p>

# SpaceClaim

<p>
SpaceClaim serves as a preprocessor for parts we want to model in Thermal Desktop. It allows us to simplify geometry, define mesh geometry, and model parameters such as a part’s material and optical properties. A SpaceClaim file can be linked to a Thermal Desktop file so that changes in one are reflected in the other to further assist with the simulation setup process. 
</p>

## Importing Parts

To begin the analysis process, we must first export our CAD file as a STEP file. Select the parts you’d like to export in the model tree, then save as a STEP AP214 file. Make sure to choose the appropriate coordinate system from the dropdown when saving so the part is oriented correctly in Thermal Desktop. UW Orbital follows a coordinate system that is located in the geometric center of the satellite, with the Z axis pointing towards the Earth facing side (i.e. the side with the cameras), and the X axis pointing towards the top where the antenna is located (i.e. the direction of travel of the satellite).

<columns>
<column ratio="50">
<image source="notion-file-block://37e8a26d-7677-80f6-8b7d-d5593d91b6de/2e7a614a-7f7d-4e37-87ef-401628588069?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
<column ratio="50">
<image source="notion-file-block://37e8a26d-7677-8012-a50d-f69447c641a7/ee5e07f5-b6ff-4174-8923-f58588e9867f?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<p />
</column>
</columns>

Once we have the step file, we can import it into SpaceClaim! You may have to change the file filter type at the bottom right of the import window to either filter for STEP files or allow all types to find your desired file. (Note that only the chassis parts of the satellite assembly were imported for this simple simulation. We can also do this by only highlighting the parts of the assembly we want to export, and when saving there should be a pop-up asking if we only want to save the selected components)

<image source="notion-file-block://37e8a26d-7677-80f0-87ce-fe6181a5eb5a/36a68e3e-939d-4f8d-aeba-e5c1e33139a2?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

## Part Simplification

<p>
To avoid unnecessary complexity in our simulation, we can remove model features that won’t impact our results such as fastener holes, fillets, and small cutouts. The specific features we get rid of will depend on the nature of the simulation. For example, in the context of the whole satellite assembly, removing small holes and cutouts won’t really change much. The actual thermal conductance pathways and overall heat capacity of the part will be different, but the difference is negligible and the computation time we save is much more valuable. 
</p>

The fastest way to do so is to select a feature we want to remove, going to the Selection tab on the left, choosing a filter that would select all similar features (ex. holes with the same diameter, faces with the same area, etc.), and pressing the Delete key. A useful trick could be to start with the larger holes on the model, so that using the select filter for holes ≤ to that large hole will select more holes and make the process quicker.

<columns>
<column ratio="50">
<image source="notion-file-block://37e8a26d-7677-803c-9b52-f3198aa30e8e/9eef9d4f-4d72-4bfd-a8b6-f3385c5ddf47?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
<column ratio="50">
<image source="notion-file-block://37e8a26d-7677-804e-80a3-e5b66bc037f9/a5061c75-1aea-4ad2-84c2-250fba78bc1d?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
</columns>

The Pull tool in the Design tab can help remove cutouts by selecting a flat face, and dragging in a direction to fill the cutout until it disappears.

<columns>
<column ratio="50">
<image source="notion-file-block://37e8a26d-7677-80b3-8864-f83a4b6bcd37/e3bb60a3-48c3-466c-adac-96045d1ca543?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
<column ratio="50">
<image source="notion-file-block://37e8a26d-7677-8049-8d36-de6bef891e6a/f2d6c409-643e-4112-ac8b-4649fb598f8b?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
</columns>

If needed, the Add option can be selected in the left tab to force the pull tool to add material if the program assumes we want to remove material by default.

<image source="notion-file-block://37e8a26d-7677-80f3-a31d-c7259c7b4a79/ab22f557-f9a8-407c-aa71-d1890667bc02?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

## Surface Creation

For structural components, we typically use a 2D mesh to model their thin geometry instead of having a 3D mesh. For external surfaces like the outside of the side panels, we can select the face of the part and press Ctrl + C followed by Ctrl + V to create a surface, making sure we capture the external envelope of the satellite and that there are no gaps where there shouldn’t be, ex. at the connecting edges of the chassis. For internal braces, we can use the Midsurface option instead, found in the Prepare tab at the top and created by selecting two opposing faces. All the surfaces and solid bodies are shown in the Structures tab in the left window, and we can toggle the solid bodies to be invisible. Note that midsurfaces are embedded in an auto-generated folder.

For some surfaces, we may have to use the pull tool again to repair gaps left by 3D geometry. To do so, select an edge of the surface, then choose the Full Pull option at the top left of the viewing window to pull that edge up to the next surface. The Up To option to the left of Full Pull is also useful, especially if the latter fails for some reason.

<columns>
<column ratio="50">
<image source="notion-file-block://37e8a26d-7677-80d1-a1dc-e360314a8987/9ce0b951-dffa-46fb-b94f-ff9b65626cb8?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png">
Creating a midsurface for internal braces.
</image>
</column>
<column ratio="50">
<image source="notion-file-block://37e8a26d-7677-8087-8086-d7944f70dc75/88471c08-3ab7-401e-9b8d-5dd97542f340?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png">
Using Full Pull to pull the edges of surfaces to repair gaps left by 3D geometry.
</image>
</column>
</columns>

<p>
Finally, we can merge surfaces to make the organization easier. This can be done using the Combine feature, choosing a surface and then holding down Ctrl while clicking surfaces we want to merge with the initial surface. 
</p>

<image source="notion-file-block://37e8a26d-7677-8015-a3dc-d0ef995651cd/0b10298f-e059-4762-bcc8-92fece8e4bf2?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

We can edit the names of surfaces in the Structures tab to make life a bit easier. It is also a good idea to group surfaces by layer for organization sake. We can view layers in the corresponding tab (to the right of Structures), and create new layers by right clicking in the blank space. To move objects to a layer, select them in the window, right click on the layer name, and choose Assign to Layer. If we want to view the proper layer colour on the surfaces, select them in the window again, go to the colour box at the bottom left, and then choose Remove Colour Override.

<image source="notion-file-block://37e8a26d-7677-80de-9004-ea5301652518/058b5e92-9837-41a5-bd57-00e9dfe4842e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

At the end, it can be a good idea to run through the different options in the Repair tab to check for things like Split Edges or Duplicate Edges. This can sometimes help prevent meshing issues later down the road.

## Mesh Parameters

Now that we finally have our surfaces, we can start working on our mesh! Go to the Thermal tab at the top and then select the Mesh Ctrl option. From there, choose the mesh to be Quad Dominant at the bottom of the Mesh Size/Type tab, and in the Advanced Default tab change the Mesh Type for Contacting Geometry to be Independent. We can tune the relative mesh size as needed later on.

<image source="notion-file-block://37e8a26d-7677-803b-97c0-d4e43a8e150f/12142a41-ed6d-47ec-b8ad-3ffb5b8fae47?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

## Thermal Parameters

<p>
Life will be a lot easier if we [import properties](/p/37e8a26d767780e78241e34578c356ee?pvs=25#37e8a26d767780f1891af50a97897aa7) and [establish a link to Thermal Desktop](/p/37e8a26d767780e78241e34578c356ee?pvs=25#37e8a26d767780698f22c324ec6a05a9) first. Open up Thermal Desktop, create a new dwg in its own folder, and import the material & optical databases. Then, import the SpaceClaim file into Thermal Desktop. Once those two steps are done, we should be able to access Thermal Desktop’s material and optical property databases from SpaceClaim. Click on a surface, then click on the Thermal button at the top. 
</p>

<p>
There are four tabs: 
</p>

<ul>
<li>
Conductance/Capacitance: define a submodel (bascially the group that an object belongs to, useful for organization and post processing. The submodel and domain names shouldn’t contain spaces), the material, and the thickness of the part.
</li>
<li>
Surface Treatment: defines the optical properties of the top and bottom surfaces of the part. To know which direction the top surface is, go to the Measure tab, click the Normal button and then select surface(s) to visualize their normal direction. 
</li>
<li>
Radiation Analysis Group: as the name suggests, defines the radiation analysis groups that the faces of a surface belong to. This can be helpful to help the software optimize calculations. For example, if we have an internal and external radiation analysis group, and we change the surface property of one of the external faces, Thermal Desktop knows it only needs to recalculate surfaces in the external radiation analysis group, because nothing internally changed. These groups and domains are easily created in SpaceClaim and can then be imported into Thermal Desktop.
</li>
<li>
Domains: domains are tags we assign to geometry, either surfaces or edges, to make it easier to define thermal connections in the Thermal Desktop. One way to think of it is that we should define domains for every surface that something is connected to, ex. inner brace faces that the components are mounted to, or the edges of the side panels that are connected. 
</li>
</ul>

<image source="notion-file-block://37e8a26d-7677-8031-a80a-cc8b3aaf105b/252214c1-3347-4b3f-87ef-06b9a25f70a1?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png">
Assigning basic material properties.
</image>

<columns>
<column ratio="50">
<image source="notion-file-block://37e8a26d-7677-8088-b209-de520b62bb54/dac1a972-9536-4752-879f-1d130f9ee8f5?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png">
Edge domains for side panels.
</image>
</column>
<column ratio="50">
<image source="notion-file-block://37e8a26d-7677-803b-947e-edc73b30667d/c88cff91-983e-44ac-b6f3-54764cea3dde?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png">
Face domain for reaction wheel brace. 
</image>
</column>
</columns>

Whenever we make any changes in SpaceClaim, we have to update the corresponding importer in Thermal Desktop for changes to be implemented in Thermal Desktop as well! Again, please reference [this section](/p/37e8a26d767780e78241e34578c356ee?pvs=25#37e8a26d767780f1891af50a97897aa7) on how to do so.

## Useful Tricks

- Double clicking an edge will select a loop, triple clicking will select a whole body.
- Holding control and scrolling will let you select the next, “further in” surface where your cursor is.

# Thermal Desktop

When you first open Thermal Desktop, it should look like AutoCAD but with buttons on steroids. It may look a bit intimidating, but don’t worry! Most of the buttons are advanced features or redundant commands, so even though it looks like a lot, we only have to focus on a few key areas as shown in the following sections. Thermal Desktop serves to set up additional simulation parameters, such as connections between mesh elements, heat loads, and the spacecraft’s orbit. It also allows us to run simulations and post process results.

## Importing Properties & Symbols

A quick way to set up material & optical properties and symbols is to import them from existing databases. Material properties are stored in .tdp files, optical properties in .rco files, and symbols in the .dwg itself. We can go to the corresponding buttons in the Common section in the Thermal tab, and choose the Import option on the window that opens up. The files are located in [this page](/p/5f1fd459179f46fda5216577f00a399f?pvs=25#5f61383877e1408692939cf130c0b70f).

<columns>
<column ratio="50">
<image source="notion-file-block://37e8a26d-7677-80fa-8382-c1d8914fa6cb/22775b39-9a5c-4188-a2ba-0273f04da6c7?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
<column ratio="50">
<image source="notion-file-block://37e8a26d-7677-8033-9db1-c156e79c473d/5ffb3790-a461-420b-98a6-232be91c66ac?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
</columns>

<p>
Like materials, we can also import meshes by linking the SpaceClaim file we created previously. Make sure to go to the Structures tab in SpaceClaim, select all the 3D objects, then right click and choose Suppress for Physics to avoid the software also trying to generate a mesh for the 3D geometry instead of the 2D surfaces. 
</p>

Then, navigate to the creatively named Thermal 2 tab at the top, and choose the Import option. This should open up a dialogue to choose a SpaceClaim file to import. Then, depending on whether we are creating a mesh or simply importing reference geometry, we can choose the corresponding option (Generate Finite Element Mesh or Import CAD Geometry, respectively). The mesh should be generated at the origin, but you might have to zoom in a good bit to actually see it! It’s also recommended to go to the top left of the viewport and change from 2D Wireframe to Thermal instead for the view style.

<columns>
<column ratio="50">
<image source="notion-file-block://37e8a26d-7677-806a-8801-d5f0539e98df/9255b242-00c2-4b4a-98c9-a6e09496e6e8?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
<column ratio="50">
<image source="notion-file-block://37e8a26d-7677-80a8-8bc5-df92efdea351/c98d4326-e24d-42ce-a552-d2f4cc37fec0?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
</columns>

Performing this operation creates a link between the Thermal Desktop and SpaceClaim files. If a change is made in one, it will be reflected in the other when the Synchronize feature is run. Note that if only material properties need to be updated, we can run Reuse Mesh instead of Synchronize to save a bit of time. To find the importer again, go to the Model Browser in the Thermal tab and filter for TD Direct Importers.

<image source="notion-file-block://37e8a26d-7677-80f6-af31-e779142464cb/65d60a0d-b1ef-4db2-84c3-3a9f85ed2fd6?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

## Creating Primitives

Aside from meshes generated from planes in SpaceClaim, another important tool is the built in primitives within Thermal Desktop itself. They consist of simple geometry like planes, rectangular prisms, and cylinders, which can be useful for modelling simple components like reaction wheels, batteries and payloads in an even simpler fashion and gives us more control over specific properties. They can be found at the top left of the Thermal tab. Note that the solid cylinder primitive is hiddne in the dropdown for additional options.

<p>
A helpful trick is to import 3D geometry from SpaceClaim to use as a stencil that we can snap our cursor to when creating primitives to ensure that they are in the correct position. When possible, it is recommended to create the primitive such that its coordinate system aligns with that of the overall assembly. 
</p>

<columns>
<column ratio="50">
<image source="notion-file-block://37e8a26d-7677-8059-a531-c17f159375bc/488e5db2-0b2a-4b4d-9d97-b00279fd22ef?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png">
Using the vertices of the imported 3D geometry to help with snapping when defining the boundaries of a primitive.
</image>
</column>
<column ratio="50">
<image source="notion-file-block://37f8a26d-7677-8041-aedb-c73d84aefcc1/4ee06c52-eb09-4d7e-ae62-44fb183dd973?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png">
The created primitive overlapping with the stencil geometry!
</image>
</column>
</columns>

Note that regular AutoCAD commands still work! For example, the copy command can be useful to copy and paste one primitive to multiple locations, such as for the reaction wheels, instead of having to restart the definition for each one. Once we’re done with using the stencil, we can hide the layer it’s on (usually called TDFEM\_PRT something).

We can edit a primitive by double clicking on it. (Fun fact: if you want to edit multiple at once, select them all, then type: rceditany) A window with several tabs pops up:

<ul>
<li>
Subdivision: controls the number of nodes in the three coordinate directions. 
</li>
<li>
Numbering: defines the submodel the primitive belongs to. Don’t worry too much about start ID. 
</li>
<li>
Cond/Cap: defines the submodel that the conductance connections belong to, which should be set to the same as the Numbering submodel. It also controls the material. We can apply a density multiplier as well to get more accurate heat capacity, ex. if we model the reaction wheels with a solid block of aluminum, but we know its actual mass from the vendor’s datasheet, we can adjust its modelled mass accordingly. 

<ul>
<li>
To find the mass of a primitive, select it and type the command: rccalcmass. This will provide the mass of the current primitive, and we can divide the actual mass by this value to get the density multiplier. 
</li>
</ul>
</li>
</ul>

<image source="notion-file-block://37f8a26d-7677-8040-a87a-f8e6157ffc05/361a39fc-a68b-4f57-85f5-593620974730?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png">
Adding all of the six outside faces of a rectangular prism to the Rad\_Internal radiation group. 
</image>

## Contactors

<p>
Contactors are how we define conductive pathways between parts. We will need to define a “From” feature and a “To” feature, and this is where domains come in handy. After clicking on the Contactor button in the Network section, we can type “D” and hit enter to bring up the domain browser, and select the from feature. If working with a primitive, we can just select the whole body and then specify which faces to use later. 
</p>

Note that although the direction doesn’t matter in theory, we should always go from the smaller to the larger feature. For instance, when connecting components mounted to a plate, a face of the part should be used as the “From” feature, and the corresponding face of the plate in contact with the part will be the “To” feature. In other cases, such as connecting the edges of the side panels together, it doesn’t matter as much. Make sure to hit enter after we’ve selected the “From” feature, and we can choose the “To” feature. If we want to swap between the “From” and “To” surfaces just to see what changes, the double sided arrow in the bottom middle of the window should do the trick.

<image source="notion-file-block://37f8a26d-7677-8063-9a8e-fc86e8b8e363/1986514b-680c-42d3-9076-79c836fad6f4?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<p>
Once the “From” and “To” features are selected, we can then define the conductance of this contactor. Double clicking on the conductance value input box opens up the expression editor, where we can enter an equation and/or right click to access the symbols stored in this current drawing. Note that symbols are basically stored variables that we can use for a variety of applications.  
</p>

<p>
The conductance will usually take the form of the total number of fasteners connecting the two parts together \* joint conductance. The symbols stored in the G\_standard group should correspond to joint resistance for different fastener sizes, and for small stiff vs. large thin connections. Note that if we were establishing multiple connections at once, ex. having only one contactor between all the reaction wheels and its mounting brace, we should use the total number of fasteners, and the software will distribute this evenly amongst all the reaction wheels. Where the connection is not as standardized, we will have to make an assumption and tune this value later on with actual test data. 
</p>

<image source="notion-file-block://37f8a26d-7677-8032-a44a-ecba9233fd1a/b4959bbb-213c-473c-a2c0-ed6e6ef1d3dd?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

After creating the expression, make sure to change the Input/Value Type to be Absolute - (Total conductance output equals input value). This ensures the software applies 100% of our specified value. A warning window will likely pop up, and we can choose to keep the expression and adjust the units accordingly.

<p>
For organization sake, it is good practice to put the contactor in a submodel that makes sense. By convention, we should label each contactor in the format of: “FROM (from feature) TO (to feature) THRU (details of connection)”. For example, FROM side panel with rail edges TO side panel edges THRU 8x M2 bolts. 
</p>

When either the “From” or “To” feature involves a primitive, we can control which of its faces are in contact. If the primitive’s coordinate axes is aligned with that of the overall assembly, this task should be trivial; if not, we will have to guess and check to see what’s right. But how can we check? This can be done with the Show Calcs button at the bottom right of the window, which will visualize what features are conductively connected. If your laptop screen is on the smaller side, the button may not be super visible, but trust me—it’s there.

<columns>
<column ratio="50">
<image source="notion-file-block://37f8a26d-7677-80b0-9fb5-e4ee1bf85988/8fdb5d33-5dbc-4855-a7ab-b82ed042ac1e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png">
Choosing which faces of the primitive to use for the contactor.
</image>
</column>
<column ratio="50">
<image source="notion-file-block://37f8a26d-7677-801b-b08e-f2331ee53642/c22cef71-3e02-4c1c-a337-75705749c334?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png">
The middle reaction wheel is properly connected, the other two have incorrect faces trying to connect with their mounting plate. 
</image>
</column>
</columns>

If we want to go back and edit anything at any point, we can double click the contactor visual (green and brown arrows along the connecting features), or go to the Model Browser and filter to find contactors. If we want to just try swapping the FROM and TO surfaces to see if it improves anything, a quick way to do so is to click the double side arrow between the two input boxes.

## Conductors

<p>
Conductors are similar to contactors, with some subtle differences. Conductors are a bit simpler and allow us to directly connect to a single node, and they also lose the connection if the mesh they are attached to is updated. However, they are very useful for defining a boundary condition. 
</p>

<p>
Following that example, say we wanted to create a boundary condition. We would first need to define a node, place it somewhere, and set it to be a boundary node at some fixed temperature. In this case, we can use a Node to Surface conductor also in the Network section, choose the boundary node, then define the surface(s) we want to connect to. Remember that domains can still be used and are strongly recommended! Finally, we can define a conductance, much like a contactor. 
</p>

<columns>
<column ratio="50">
<image source="notion-file-block://37f8a26d-7677-80e7-97a5-f304ad8cb7fc/21617301-1ea5-4a2c-bdf0-be3bf93ae675?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
<column ratio="50">
<image source="notion-file-block://37f8a26d-7677-8014-a4db-d10d783475d1/aac54ddf-2800-42cb-a7cb-3ae743a5dfbb?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
</columns>

## Heat Loads

Heat loads can be defined by going to the corresponding option in the Network section at the top left. Depending on the application, the heat load is usually applied to a surface or a solid. After all the destination features are selected, we can hit enter and input the total flux into those features.

## Case Setup

<p>
Before we can run a case, we first need to set up an orbit. This can be done by going to the Orbit Manager in the top right Environment section. To define a basic orbit, we need to: 
</p>

1. Specify altitude and beta angle
2. Specify which axis is pointing towards Nadir (i.e. the point on Earth below the satellite), and which axis is the satellite’s velocity vector
3. The number of positions to calculate
4. Solar flux
5. Albedo
6. Planetary IR as a flux

<p>
We can choose the Display Orbit option at the bottom left of the Orbit Manager to visualize our orbit. There are also buttons just to the right of the Orbit Manager to increment the satellite through various points of its orbit. Again, check out the Thermal Sims Info page for setup values: <mention url="https://app.notion.com/p/5f1fd459179f46fda5216577f00a399f#8aea95f35ab241709ab0281d3ff9f233">Orbital parameters for basic orbit</mention> 
</p>

<image source="notion-file-block://37f8a26d-7677-8047-a6a1-cf4082a70119/7bb4c5d7-a7ca-4b3f-b3ad-e95d8c85a319?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<p>
Once an orbit is defined, we can go to the green circular Case Set Manager button in the Common section and work through its tabs. 
</p>

- Calculations: mainly for specifying whether the simulation is steady state or transient. Even for a transient simulation, we can perform a steady state simulation to initialize the transient case from to help with convergence. For transient simulations, the end time can be defined to be a deisred number of orbits, i.e. a multiple of the hrPeriodSec symbol which is the orbital period in seconds.

<image source="notion-file-block://37f8a26d-7677-8062-b66a-c0cb7cb39516/7662b52a-bd5d-4621-9a5e-03a3e4ee85a8?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

- Radiation Tasks: here, we can mainly create two types of tasks: Radks and Heating Rates. Radks are thermal radiation resistances that dictate how much two surfaces exchange heat via radiation, and thus a Radk calculation must be defined for each radiation analysis group. We can also go to the Radk Output tab to specify whether we only want surface to surface connections for internal radiation groups, or only surface to space connections for external groups. Heating rates, on the other hand, accounts for incoming energy from sunlight, albedo, and IR radiation from the Earth. We only need to define a task for the external radiation analysis group, and also give it the desired orbit.

<columns>
<column ratio="50">
<image source="notion-file-block://37f8a26d-7677-801e-9318-c996238a781e/e4873049-679a-422f-9164-c60f35a1af9a?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
<column ratio="50">
<image source="notion-file-block://37f8a26d-7677-80a8-9320-e5c2739ed0bb/4cada05d-d17b-49db-8099-264aa86c0183?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
</columns>

- Output: set the output interval of the results.
- Initialize: optional if we want to continue a simulation based on some pre-existing save file.
- Advanced: can choose a specific folder to save results in.
- Symbols: allows us to override symbol values for this specific case by selecting it from the list and pressing the right → arrow to bring it into the override list. This can be helpful if we are tuning a parameter across various simulations, where we can set up a different override for each, run the batch of cases and wait for results.

<p>
When ready, we can select all the files we want to run, and choose Run # Selected Cases at the bottom left, and we’re good to go! If a case is running successfully, we should eventually see a progress monitor pop up as shown below. Note that it may take some time for Thermal Desktop to start solving if it first needs to recalculate the Radks or Heating Rates, which tend to be time consuming operations. 
</p>

<image source="notion-file-block://37f8a26d-7677-809c-8ca0-f28b7397c0d2/5798bbb0-cad4-487a-a2f0-1bac0ac110ee?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

## Post Processing

Once we have a solution file loaded, we can switch to it by going from Model to Layout 1 at the bottom of the view window. The useful post processing tools are, funnily enough, located in the Post Processing section at the top of the screen. The Time++ and Time-- buttons will advance time forwards and backwards to show the simulation results at different times. Alternatively, the XY Plot button allows us to display temperature plots over time for selected nodes.

<columns>
<column ratio="50">
<image source="notion-file-block://37f8a26d-7677-8094-b81f-c03847afd4d1/d194b33b-b6dc-42b4-8886-75513287bf02?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
<column ratio="50">
<image source="notion-file-block://37f8a26d-7677-80da-930a-ffefc648e467/0dd5451e-285c-4550-866e-ca70bbb9737c?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
</columns>

### <span color="red">Matlab Scripts (COMING SOON)</span>

<p />

## Useful Tricks

- We can check the properties of our mesh and the radiation analysis group that the elements belong to, to ensure we set up everything correctly. To check material/optical properties, we can go to the topmost Thermal tab → Model Checks → Colour by Property Value, and then checking things like conductivity, emissivity, absorptivity, etc.

<image source="notion-file-block://37f8a26d-7677-80bd-aef3-d94126044bd0/44bbb637-f920-436b-af06-9c6acf55e231?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

- Alternatively, we can use the Plot Active Sides function, also under Model Checks, using Active Display Preferences to set what we want to view like radiation groups, domains, etc. To return to the normal view, press the green Reset button in the Common section.

<image source="notion-file-block://37f8a26d-7677-80b3-a57e-f24301011b6c/b4bde55a-61b3-4f25-b20c-b131220b1bd2?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<h2 color="red">
Advanced Topics (COMING SOON)
</h2>

<h3 color="red">
QFLOW 
</h3>

<p color="red" />

<h3 color="red">
Heaters
</h3>

<p color="red" />

<h3 color="red">
TECs
</h3>

<p />