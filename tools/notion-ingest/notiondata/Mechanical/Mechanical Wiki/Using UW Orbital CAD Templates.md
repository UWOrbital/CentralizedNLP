---
title: "Using UW Orbital CAD Templates"
notion_id: "37f6ad3101ac4e83b3113541719543c5"
notion_url: "https://app.notion.com/p/uworbital/37f6ad3101ac4e83b3113541719543c5"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Using UW Orbital CAD Templates.md"
---

<span color="orange">By: Matthew Ong</span>

<span color="orange">Date: 25/05/2022</span>

<callout icon="❗" color="gray_bg">
Please make sure that you are familar with the GrabCAD naming convention ([https://docs.google.com/document/d/1dz0H3i\_BEBAgOpC\_4MohtG1qMevqqdwkElQmqLh4kmw/edit?usp=sharing](https://docs.google.com/document/d/1dz0H3i_BEBAgOpC_4MohtG1qMevqqdwkElQmqLh4kmw/edit?usp=sharing))
</callout>

---

<table-of-contents color="gray" />

---

<h1 color="blue_bg">
Configuration
</h1>

<ol>
<li>
Download the Part Properties file (.prtprp) and SolidWorks Part Drawing Template file (.slddrt) 

<file source="notion-file-block://02b733d7-b27e-42c1-8c8f-61ddbaf5a87a/ac57b6f0-8a37-4537-bda7-2c46e62b9aea?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=A4Landscape_ANSI_PRT_UWOrbital.slddrt" />

<file source="notion-file-block://1aec4d9b-9abf-4c83-a8c8-55cb9f3f95e9/1c5cd0a0-d86c-48c4-89b1-1a16fd4eeca6?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=A4Landscape_ISO_PRT_UWOrbital.slddrt" />

<file source="notion-file-block://a5c25d26-f73a-4c2a-9bbd-c21fa41f6c64/278d995e-4cb1-4798-b510-2676bb75ee3d?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=UWOrbital_PRTProperties.prtprp" />
</li>
<li>
Open a SolidWork part (.prt) 
</li>
<li>
Navigate to the Options (Gear Icon) > System Options > File Locations
</li>
<li>
Select the <i>Show folder for</i> dropdown and select “Custom Property FIles”

<image source="notion-file-block://c9f52657-0666-4b19-93a1-bd127030d115/7b414cab-b8ce-4629-b755-628bda07dcec?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=p1.png" />
</li>
<li>
Open the Run Terminal (Window + R) and navigate to the path shown in SolidWorks

<image source="notion-file-block://7a9e7b51-a48a-4320-826f-a1fe09a850c1/c6408e7f-0b78-423a-b4bd-fdcc603defc5?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=p2.png" />

Note: If the location cannot be found, make sure that the appropriate SolidWorks year is in the path (eg it says SOLIDWORKS 2019 but you are running SOLIDWORKS 2021). You can simply edit the path in SolidWorks to have the correct year or value
</li>
<li>
Drop the .prtprp file in …\\lang\\english folder or where the properties.txt file is found

<image source="notion-file-block://19ddcf39-151d-4dee-ae66-f788ba114bb8/29a56d66-48b1-4bfc-a943-b772cbead183?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=p3.png" />
</li>
<li>
Drop the .slddrt file to the sheetformat folder in …\\lang\\english folder 

<image source="notion-file-block://c65d4ad8-6e69-43a3-b6f5-bd3ef12dec1e/405c82a2-6701-41ce-8e3b-88ca66adf485?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=p4.png" />

Note: If the sheetformat folder cannot be found, open a new SolidWorks drawing and select <i>Browse…</i> when presented with available sheet templates. Drop the .slddrt file in the pop-up (image above)

<image source="notion-file-block://063e51fe-3a23-4805-bee3-4056278c38e2/b09779ea-1753-4923-b81d-69a933508a0c?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=p5.png" />
</li>
</ol>

<p />

<p color="gray_bg">
<b>You are now configured</b>
</p>

<h1 color="green_bg">
Properties Setup
</h1>

1. Open a SolidWorks part (.prt) and select the “Custom Properties” tab on the right pane
   <image source="notion-file-block://ea85d1d6-ad9d-4852-915c-71a92d18a10f/be8e1a29-a4d4-4ac1-82cb-838df2aca116?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=s1.png" />

   <p>
   Note: You should have the form shown in the photo. <span color="red">If not, revisit configuration section or refresh (F5)</span>
   </p>
2. Enter relevant values on the form
   1. Part Name: Description of Part
   2. Author
   3. Date Created: Date of Drawing (<b>not of CAD Model</b>)
   4. Revision Number: Revision Number ID used the Onshape Filename.
   5. Approved by Lead (check if approved) → Enter provided Drawing Number
   6. Quantity
   7. Material: RMB on “Material \<Not Specified>” found on the left pane or select the dropdown > Add/Edit Material > Select Material > Click Apply and exit
   8. Mass (Automatically calculated)
      <image source="notion-file-block://494cab12-7995-4c5f-ab7a-6b42bc17aa97/689e40ee-0523-4ec2-8e3d-c3c1eb495157?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=s2.png" />
3. Click Apply
4. Can verify if properties were properly set by clicking on Properties (Checklist icon beside gear) > Configuration Specific
   <image source="notion-file-block://d46d178c-d61f-402b-ac41-e2c7b3e16468/a923196c-97ae-47d4-ba7b-810e733265e5?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=s3.png" />
5. Create a new drawing from part (Expand Menu beside SolidWorks logo > File > Create drawing from part)
6. Title block should be populated
   <image source="notion-file-block://8cf95965-83c1-4f79-b9e6-9b900efa820a/61b55a3b-49b9-4179-acbc-fb7625f9b2a7?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=s4.png" />

<p />

<p color="gray_bg">
<b>You can now dimension the part</b>
</p>

<h1 color="orange_bg">
How to Dimension in SolidWorks Drawings
</h1>

- We are using third angle projection
  - Ensure proper orthogonal views and in proper orientation
- Ensure that the part has enough information for a machinist to machine or a person to CAD the model
  - Include useful views with relevant/useful dimensions
- Ensure the proper number of decimals on dimensions → Check implicit tolerance block
  - No decimal places → +- 1mm; One decimal place → +-0.5mm; etc.
  - Unless specified +-5 deg on angles
- Ensure that all hole features have centremarks & centrelines (found in Annotation)
- Click on Smart Dimension to dimension a feature
  - Click the dropdown under Smart Dimension to access different dimensioning styles
- Ensure drawing shows hidden lines
  - Hover over view and click > Under <i>Display Options</i> select Show Hidden Lines (left of default)
- Change the scale of the document using the Sheet Properties not the drawings
- You can override the value shown by a dimension line by right-clicking and changing the value under Displayed Text on the left pane

---

For more information on different dimensioning styles, visit [https://gtu.ge/Arch/Faculty/Multimedia/Resources/Revit/Help/filesUsersGuide/WS1a9193826455f5ff-68bf0692116121b4410-7568.htm](https://gtu.ge/Arch/Faculty/Multimedia/Resources/Revit/Help/filesUsersGuide/WS1a9193826455f5ff-68bf0692116121b4410-7568.htm)

For more information on SolidWorks dimensioning or drawings visit [https://files.solidworks.com/partners/pdfs/solidworksdrawinganddetailingbook.pdf](https://files.solidworks.com/partners/pdfs/solidworksdrawinganddetailingbook.pdf)

<p />