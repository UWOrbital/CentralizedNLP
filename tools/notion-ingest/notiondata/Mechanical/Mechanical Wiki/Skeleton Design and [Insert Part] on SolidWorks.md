---
title: "Skeleton Design and [Insert Part] on SolidWorks"
notion_id: "3ee8a26d767780a585c5e70928b57d8e"
notion_url: "https://app.notion.com/p/uworbital/3ee8a26d767780a585c5e70928b57d8e"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Skeleton Design and [Insert Part] on SolidWorks.md"
---

<span color="orange">By: </span><span color="orange"><mention url="user://f195cd05-9f4e-4209-af39-d136192c212b/briankimbk2006@gmail.com">Brian Kim</mention></span><span color="orange"> </span>

<span color="orange">Date: </span><span color="orange"><date start="2026-10-03" /></span><span color="orange"> </span>

---

<table-of-contents color="gray" />

---

<h1 color="red_bg">
TL;DR
</h1>

<p>
Skeleton/Top-Bottom design is a design strategy used to avoid common problems (lack of room, overlapping objects) in the larger assembly. 
</p>

<h1 color="blue_bg">
Prerequisites
</h1>

### Download SolidWorks:

<p>
<mention url="https://app.notion.com/p/653a775c89c5439290d0bbc474deaae4">Downloading 2026 SolidWorks Student Premium Edition</mention> 
</p>

<h1 color="green_bg">
Background
</h1>

### Skeleton Modelling:

<p>
The skeleton (also known as top-to-bottom) modelling is a CAD approach used often in industries dealing with complex assemblies. The idea is to assign space budgets to subsystems, and define common geometries (hole locations, cutouts, mating surfaces, datums) in a master file. This prevents interferences and assembly errors you might find on an assembly made with a bottom-to-top approach (V6 💀). 
</p>

<p>
Orbital’s motivation behind Skeleton Modelling was to stop meshing errors that were occurring when FEA & Thermal Sims were attempted. And of course to teach you about this approach!   
</p>

<image source="notion-file-block://3ee8a26d-7677-80db-bde7-f8d087dc2af5/0ed1c59b-2e47-406f-bd39-8dc6cec5d092?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png">
Skeleton wireframe of a truss (above) and resultant part (below). Taken from AutoDesk
</image>

<p>
Skeleton modelling begins from the brainstorming phase, where subsystems are and allocating space budgets. Once the scope and layout of the CAD is well-defined, a “Skeleton File” is created, containing planes, axes, points, and sketches that define master geometry!  
</p>

<h1 color="orange_bg">
Implementation & Tutorial
</h1>

### “Mise en Place”

<ol>
<li>
Make a project folder for your files. This will prevent the file links from breaking when you export the files.
</li>
<li>
Place your Skeleton into the project folder. 
</li>
</ol>

<image source="notion-file-block://3ee8a26d-7677-8036-8216-c999384e2efb/e66921b4-f771-4d44-ae8f-929077b62bec?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<callout icon="💡" color="gray_bg">
The Updated Skeleton for the Chassis be Found on the team Onshape! For other projects and skeletons, be sure to ask a lead for help! 🙂
</callout>

1. When you make the new part on SolidWorks, be sure to <u>save the part in the same folder as the Skeleton</u>.

<image source="notion-file-block://3ee8a26d-7677-8086-8c48-fc1e1c5c16e1/07d1064a-fa40-46bb-a5bd-4af00c0920a8?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=bdecee9e-9d41-414a-a214-694223c5258c.png" />

### Adding the Skeleton

1. Navigate along the top taskbar and find the insert button

<image source="notion-file-block://3ee8a26d-7677-80f5-8dd7-d24a84af02ff/603decdd-9084-4664-a92b-168c149d9504?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

2. Navigate your mouse all the way down to Part

<image source="notion-file-block://3ee8a26d-7677-80e8-9bac-c31378c9f886/dd60f065-dc1a-48e3-98d6-f1b080422c7c?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

3. Insert the Skeleton into your part. Ensure Planes, Axes, and Sketches are checked.

<image source="notion-file-block://3ee8a26d-7677-806d-941c-ed7e04faa4f3/eb5c60c4-b299-4809-b453-3dde4170d9b9?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

4. YIPPEEEEEE

<image source="notion-file-block://3ee8a26d-7677-80b9-8da1-d188f9fc1eb2/bce35181-ebbe-4885-9286-7b8d953d4c4c?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

5. Make your sketches and features based on the skeleton geometry, DO NOT MODIFY THE SKELETON FILE UNLESS ADVISED TO DO SO

<h1 color="pink_bg">
FAQ
</h1>

- \[FAQ will be updated as time passes\]

<h1 color="purple_bg">
References
</h1>

1. [https://www.autodesk.com/autodesk-university/article/skeletons-in-the-closet](https://www.autodesk.com/autodesk-university/article/skeletons-in-the-closet)

<p />