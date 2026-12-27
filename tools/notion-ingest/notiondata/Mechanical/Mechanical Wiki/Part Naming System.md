---
title: "Part Naming System"
notion_id: "7b22516ea873433392fb5229ae906ab3"
notion_url: "https://app.notion.com/p/uworbital/7b22516ea873433392fb5229ae906ab3"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Part Naming System.md"
---

<span color="orange">By: Edwin Giang, Kevin Deng</span>

<span color="orange">Date: 08/22/2022</span>

<callout icon="❗" color="gray_bg">
Please make sure you have access to the OnShape before reading the documentation. Contact one of the leads if you do not have access to the team folder.
</callout>

Link to OnShape: [https://cad.onshape.com/documents/t/63c5fb5ac42ed879ab266adb](https://cad.onshape.com/documents/t/63c5fb5ac42ed879ab266adb)

---

<table-of-contents color="gray" />

---

<h1 color="green_bg">
Introduction
</h1>

This documentation is used to serve as a Guide/Instruction Manual on how to navigate the OnShape naming system conventions, how to name your own parts when uploading, and where you should upload files within OnShape. All this information should be provided within the details of the task you’re assigned, but the naming system is clarified here to further your understanding. Please refer to the last section of this document as to how to properly upload files to OnShape.

<h1 color="blue_bg">
The Folder System
</h1>

We’ll get into the naming system in the next section, but in order to understand some parts of the naming system, it is important to understand how the folders work, and where to place files.

### The General System:

---

The OnShape repository is split up into 3 major sections: the Working, Review, and Released folders. The Working and Released folders are then further divided into parts and assemblies folders, with the parts folder split into sections for each subteam and the assemblies folder split into sections for each main subassembly. When uploading a file for a task the appropriate folder for it should be specified within the task’s details, but if this information is missing then please ask a lead for confirmation before you submit. More information about the folder types are listed below.

### Review Folder:

---

All members will be working under the ‘Review’ folder. This folder is meant to the be the first place where any new parts get placed. Members can upload any updated components, where a lead will approve the changes and naming of the file. Once approved, a lead will place it into the appropriate directory in the working folder.

### Working Folder:

---

<p>
All members will be working under the ‘Working’ folder. This folder stores the most updated version of the current chassis iteration, and any modified parts will be moved into this folder once the changes are approved. All the folders in the ‘Working’ folder are denoted by a ‘-W’ at the end. 
</p>

<p>
The naming scheme for the ‘Working’ parts is listed further in this document, but we want to provide some context first. 
</p>

### Released Folder:

---

The ‘Released’ folder is for official releases and is meant for Mech Lead/Admin upload. It serves as an archive of fully developed chassis iterations, and any parts and assemblies uploaded in this folder will no longer be modified. All the folders in the ‘Released’ folders are identical to the ‘Working’ folders, except they are denoted by a ‘-R’ at the end<b>. </b>

### Simulations Folder

---

This folder stores the files specifically used for FEA or thermals simulations. For example, for the latter, the chassis model needs to be simplified to reduce the time required for simulations.

<h1 color="orange_bg">
The Naming System
</h1>

In order to understand how we organize our parts, let’s first break down how the naming system works. Each part in the system is given a unique alphanumeric ID code that looks similar to as follows: <b><u>A-AA0-0A0.</u></b> The following sub-headers break down what each section corresponds.

### <u>A</u>-AA0-0A0

---

This letter denotes which subteam this part belongs to, represented with a single letter. The following table summarizes the designated options for this section.

<table>
<colgroup>
<col width="80" />
<col width="621" />
</colgroup>
<tr>
<td>
Letter
</td>
<td>
Corresponding subteam
</td>
</tr>
<tr>
<td>
E
</td>
<td>
Electrical
</td>
</tr>
<tr>
<td>
F
</td>
<td>
Firmware
</td>
</tr>
<tr>
<td>
G
</td>
<td>
Guidance, Navigation and Controls (GNC)
</td>
</tr>
<tr>
<td>
M
</td>
<td>
Mechanical
</td>
</tr>
<tr>
<td>
P
</td>
<td>
Payload
</td>
</tr>
</table>

### A-<u>AA</u>0-0A0

---

This section denotes the major subassembly that a part belongs to, using two letters to give a rough representation of its name (ex. Reaction Wheels → RW). If a part doesn’t belong to any assembly, these letters are used to show what that part is. A table of the available options is listed below.

<table>
<colgroup>
<col width="99" />
<col width="600" />
</colgroup>
<tr>
<td>
Abbreviation
</td>
<td>
Corresponding Assembly
</td>
</tr>
<tr>
<td>
AN
</td>
<td>
Antenna
</td>
</tr>
<tr>
<td>
CH
</td>
<td>
Chassis
</td>
</tr>
<tr>
<td>
PS
</td>
<td>
PCB stack
</td>
</tr>
<tr>
<td>
RW
</td>
<td>
Reaction Wheels
</td>
</tr>
<tr>
<td>
CA
</td>
<td>
Camera Payload
</td>
</tr>
<tr>
<td>
MT
</td>
<td>
Magnetorquers
</td>
</tr>
<tr>
<td>
DS
</td>
<td>
Deployment Switch
</td>
</tr>
<tr>
<td>
SN
</td>
<td>
Sensors
</td>
</tr>
<tr>
<td>
SP
</td>
<td>
Solar Panels
</td>
</tr>
<tr>
<td>
QE
</td>
<td>
QEYnet (deprecated for CSDC-7)
</td>
</tr>
</table>

### <b>A</b>-AA<u>0</u>-0A0

---

<p>
This digit differentiates specific parts of the subassembly, with no particular guideline as to the hierarchy of parts within an assembly, though please note that all parts should have a digit of one or greater as 0 is reserved for assemblies. If a new part needs to be added, increment the current largest number by one. 
</p>

### A-AA0-<u>0</u>A0

---

<p>
This digit represents the major chassis version that the part belongs to. 
</p>

### A-AA0-0<u>A0</u>

---

<p>
This section represents the revision status of the part in question. The letter represents the major release version of the part, and the digit represents any iterative updates made to the part. 
</p>

For example, the first release of a part will have the end ID tag of <u>A0.</u> If a minor change (for example, changing the position of a hole) is made to the part, the tag is updated to <u>A1.</u> However, if a major change were to be made after that, such as a complete overhaul of the part’s design, then its end ID would be updated to <u>B1</u><b><u>.</u></b>

<h3>
Example 
</h3>

---

Say we have a part named G-RW3-6B2. From our knowledge of the naming convention, we can see that the part belongs to the GNC subteam, and is a part of the reaction wheel assembly. It also belongs to the V6 chassis version, and has undergone one major change and two minor changes since its major change, as seen from the B2 annotation.

<h1 color="green_bg">
Uploading to OnShape
</h1>

1. Compress the file/folder you wish to upload
2. Open to OnShape and navigate to the “Review” folder
3. Under “create”, select “import files“ and select the .zip file
   <image source="notion-file-block://39412b87-9f14-4ef0-99bf-bcf878ca86fc/e461b69d-585b-43fc-b669-b83e3e0ef791?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

   <callout icon="‼️" color="gray_bg">
   it is very important to upload the .zip, not the SolidWorks files! <br />This will prevent any issues when someone downloads files from OnShape
   </callout>
4. Select the following preferences when uploading:
   <image source="notion-file-block://754b27b7-23ef-4b5d-9c90-c7c9b93b431d/1bf71289-cfdd-4a7c-b0a2-2c1cef127018?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

<h1 color="pink_bg">
Summary
</h1>

A task should always explicitly explain what to name an item, whether you are creating a new model, or updating a pre-existing one. The task should also always specifically state where the part should be located. If both these things are not present, please ask a Mech Lead for help. If you are confused and do not know where to place an item or how to name it, the worst thing that can be done is not asking for help. A Google sheet will be made detailing and compiling all the parts in OnShape.

<p />

<page url="https://app.notion.com/p/69947f13202645b0a3cbd0b09e4f57e2">
Part Naming System (Old version)
</page>