---
title: "CAD Drawing Guidelines"
notion_id: "7c7d779678024e6fa703a7744bb26021"
notion_url: "https://app.notion.com/p/uworbital/7c7d779678024e6fa703a7744bb26021"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/CAD Drawing Guidelines.md"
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
Setup
</h1>

<p>
First, follow the instructions here to set up the UW Orbital template and part properties

<unknown url="https://app.notion.com/p/7c7d779678024e6fa703a7744bb26021#d65b3849aeb94600a5e1fbcf40e6625b" alt="alias" />
</p>

<p>
Download the following sldprt, to follow along with this tutorial:

<file source="notion-file-block://69e241ce-5fe4-430f-9b75-6a085de2d2f3/39dbf258-c080-4b82-9dba-52ad9353406e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=M-CA1-6A0.sldprt" />
</p>

<h1 color="pink_bg">
Starting a Drawing
</h1>

<toggle>
When prompted for a drawing template, A4Landscape\_ANSI\_PRT\_UWOrbital should be an option, select that. The drawings should look as shown below

<columns>
<column ratio="50">
<image source="notion-file-block://ada68bdf-b89b-4552-b261-0c3e1d0cea62/a80ecb2b-12ae-42e5-96b4-ff03c6b4a1a2?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</column>
<column ratio="50">
<image source="notion-file-block://df03bbd5-60b0-47cd-a12f-a25243c6072d/5dc87b36-2092-45b6-90be-1d8db278b062?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</column>
</columns>
</toggle>

<toggle>
The title block should be filled in and show the Orbital logo, if properties were configured correctly. If not, click on “Sheet Format” Under the feature tree and manually enter text box fields.

<image source="notion-file-block://715c0c19-7f37-4629-b3df-93ac6dc7be59/e044b637-e48e-4a40-a70f-b6b8e1657ce9?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Click on “View Palette” on the right hand toolbar. Various views of the current options will pop up for selection. In this case, the top view is not in the orientation we want, which is why we will take advantage of the “current” view option

<image source="notion-file-block://58b59da0-d630-4969-bf19-25e7942dfd72/9911ca7f-9692-4aaa-bcb6-dafdc5f38963?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Open the part file, and rotate the part as shown, you will notice that when you switch back to the drawing, this view will have updated to reflect how the sldprt was oriented.

<columns>
<column ratio="50">
<image source="notion-file-block://17dc820b-81d8-42d5-bdbc-0184c6dd61cb/a1ab27ce-e293-4b71-a095-63c3ae04fccf?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

<p />
</column>
<column ratio="50">
<image source="notion-file-block://f747c174-5886-405d-9ac9-6c5b5e029519/ebc138d7-5816-4c96-a66a-9e692e280a9d?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</column>
</columns>
</toggle>

<toggle>
Drag this view onto the sheet

<image source="notion-file-block://38782154-f939-4d60-b243-96b9de8b0c46/939d84c0-2643-45ad-a56f-11a92fdbf0e0?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Since the part is being displayed on a 1:1 scale, it is relatively small. We can change the scale on the ribbon on the bottom left. In this case, 3:2 works well. The scale field in the title block will automatically update. Also double check the drawing is using MMGS units

<image source="notion-file-block://21313bc8-854f-4fba-b4ea-7d323f2d6716/4a0d17be-3599-4f61-8a43-86b2207ed0f4?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<h1 color="blue_bg">
Laying out the Drawing
</h1>

<toggle>
Create a projected view and select the front view included previously. Add a view of both the right and left sides

<image source="notion-file-block://0190bfad-99ef-4377-b079-8bcd74aeb50d/6e06e8e0-6767-4754-9ae1-52d78cb2264e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<callout icon="💡" color="gray_bg">
Projected views should conform to third angle projection<br />This means that a right side view of a part should be located to the right of a front view. <br />This is what the frustrum signifies in the title block:

<image source="notion-file-block://0ede596f-736e-4954-ad7e-3253446a50b0/80637aea-c44f-4f23-85fe-6100c17877e1?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

Third Angle Projection is the standard in North America. Some European applications may use First Angle Projection, where a right side view would be put on the left.
</callout>

<toggle>
Using the View Palette, insert an isometric view of the part. “Current View” may need to be used, in order to correctly orient the part

<image source="notion-file-block://f61eae62-1aeb-4a75-b14b-868e4cedf2b5/1e440c39-ed07-4a52-97da-271bcf8d5e9d?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Click on the view, scroll down under it’s properties and change the scale to 1:2, move it to the bottom right corner of the drawing

<image source="notion-file-block://ef9da893-b089-4874-9b91-7cbdaae3d740/d9290aef-5658-4d0a-9671-876b2ac5ac70?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<callout icon="💡" color="gray_bg">
Generally, we try to modify views’ scales using the sheet scale, so they stay consistent. In this case, we only include the isometric view so a machinist can better orient themselves to the part, which is why this rule can be broken here.
</callout>

<toggle>
Insert another front view, this time in 1:1 scale. Under Annotations, select “Note” To add text boxes. Label all views, any views not on the standard sheet scale (3:2) should also be indicated.

<image source="notion-file-block://3ef8cdd6-2b70-4ca2-bbe0-d93c2c37c66b/c99e80c6-d50e-4e29-8ec2-35a7c277b68c?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<callout icon="💡" color="gray_bg">
In some cases, it may be more appropriate to the same view duplicated in order to keep information more organized. In this case, one view will have hole locations annotated, while another will dimension milling cuts.
</callout>

<h1 color="brown_bg">
Dimensioning and Annotation
</h1>

<toggle>
First, add center marks to any holes that are to be dimensioned/called out

<image source="notion-file-block://eebb07b4-b037-474d-af10-4c15196d423a/af3919f2-fc3e-4f6f-b2b8-f9ffabbbb4df?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Holes that are located on the same X or Y coordinate should have a centerline through them, if it simplifies the drawing. Select “Center Mark” Again, under “Manual Insert Options” Select the linear option, then click on the 4 holes arranged in a rectangle.

<image source="notion-file-block://122ba17a-1a62-4035-b0f8-35cb561d5bc7/828535d6-3878-4db7-877a-c2ae8999b7cd?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Click the dropdown under smart dimensions and select “Ordinate Dimensions”

<image source="notion-file-block://431a712d-1db9-4d04-b9ce-ba0a1eb69a99/a02e147d-aedd-4df3-ab18-409c54ed2e98?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Select a point or surface to act as the “zero point” for x dimensions. In this case, the right edge is chosen. Click on all the hole features along the length of the part, to drop their dimensions on the drawing

<image source="notion-file-block://2b0c9b2f-9f83-4483-9740-8ff3031334ac/07b6476c-1ce7-4ffc-9a04-aa1d3de13e97?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Similarly, choose a surface to act as the Y reference edge and label Y coordinates of holes. Generally, the back edge is usually chosen as it makes machining easier. In this case, some dimensions may need to be moved around. To do this, right click on them and choose “Break Alignment”. Also do the same for the two side views.

<image source="notion-file-block://ca746931-f66b-4bfd-a849-ce77ef45a438/110a2088-1277-4a13-a0f6-8536eece4de5?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<callout icon="💡" color="gray_bg">
Ordinate dimensions are preferred, since they are the easiest for a machinist to follow<br />It is good practice to label overall dimensions, even if not needed to locate features
</callout>

<toggle>
Dimensions that are only specified for convenience (and don’t need to be machined) are marked “REF”<br />In this case, the thickness of the stock is denoted this way. This can be done by smart dimensioning the thickness, then scrolling down to “Dimension Text” And manually typing in REF

<image source="notion-file-block://308c5fea-e57f-4179-9dc4-3bc76cb82e62/e7366fd5-3fcc-4d89-a00f-d2612837f9c4?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Select “Hole Callout”, and annotate the various holes in the part. If hole wizard was used correctly, annotations should appear automatically.

<image source="notion-file-block://d70a5bfa-9795-46c1-ad9f-b896b828b850/c2a49121-0c02-4344-90b3-fb19a926d50d?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<callout icon="💡" color="gray_bg">
If needed, scale can be changed if the sheet gets too crowded. <br />Here, the drawing’s scale was changed to 5:4
</callout>

<toggle>
Annotate the remaining front view with milling dimensions

<image source="notion-file-block://1bf595b3-da69-4abe-89fb-ca82fdc21a9f/9c919b29-6e49-4850-bd61-9f609383baa6?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Fillets can be Smart Dimension’d. A “TYP” marker can be used to denote a typical dimension, implying that unmarked dimensions are of that size. <br />In this case, a \[1/4\] is also added. The square brackets denote a dimension in inches, since this radius is 0.25”

<p />

<image source="notion-file-block://75ac71ed-c361-4813-a266-32c1e8f2532a/7b5df579-aedf-4e97-bf20-80391ee652ae?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<callout icon="‼️" color="gray_bg">
At this point, the drawing has enough information to machine based off. The following exercises are so we can explore the other tools we can use in drawings
</callout>

<h1 color="pink_bg">
Adding Sheets + Alternate Views
</h1>

<toggle>
To add a sheet to the drawing, right click on “Sheet 1” and select “Add Sheet”

<image source="notion-file-block://f5410403-2e77-4788-ad74-8e7ab56ac2ad/ba38ed22-03d2-497c-8198-5a77eaab6590?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
 Drag a front view of the part here, and set scale to 3:2

<image source="notion-file-block://0bbb3530-a867-426a-9f41-d9911f094fab/ad0e1e52-79a5-4543-ac64-a194fe2bba52?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

There are multiple additional views we can use to add information to the drawing, they can all be defined from the “Drawing” tab. Here are some of the most commonly used ones:

<toggle>
Detail View:

Most often used for features that are small, or very close together. Prompts you to defina a circle which will be shown larger. You can then do things like dimension items in that view as normal

<image source="notion-file-block://05023768-0116-4526-b8c8-0dbe815eec32/ae3df64b-d079-4c36-9465-b85e524955f4?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Section View:

Section views can be used to show that a part looks like when cut, this can be useful for indicating milling depths or internal features.

<image source="notion-file-block://3fc057af-6cbc-472e-bc67-6b2788d06c9d/dc3a3212-51d8-4aa8-b903-1eaf7530bf77?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Broken out View:

In some cases, a broken out view can be used instead of a section view, to show what the inside of a piece looks like. It is important to ensure it does not obscure any information in the view, however.

Solidworks asks you for a spline, and a depth to cut to. Here, we can use one to show how the vent hole intersects the screw hole.

<columns>
<column ratio="50">
<image source="notion-file-block://5a2be613-a728-49fe-884f-38bb54fdfda2/76166a67-7f75-4592-9b0c-1c2e4defc47e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

<p />
</column>
<column ratio="50">
<image source="notion-file-block://cbed118e-f338-4c37-8e64-7bfae420183d/bebf0e70-aa80-42eb-aac1-4ffdee37a11f?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</column>
</columns>
</toggle>

<toggle>
Auxiliary View:

Auxiliary views allow you to select a face and add a view normal to it. This is useful when dealing with parts that have non-perpendicular faces, such as the reaction wheel mount shown below:

<image source="notion-file-block://2ac84090-65a2-4dd2-8600-01a646b92702/32d6567c-efba-45f6-8619-1c34f9dc3ce7?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<h1 color="red_bg">
Conclusion
</h1>

As a summary, the following best practices are good to keep in mind when creating a drawing:

<p />

- We are using third angle projection, following the ASME template in mm
  - Ensure proper orthogonal views and in proper orientation
- Ensure that the part has enough information for a machinist to machine or a person to CAD the model
  - Include useful views with relevant/useful dimensions
- Ensure that all hole features have centremarks & centrelines (found in Annotation)
- Ordinate dimensions are preferred when dimensioning a feature
- Try to indicate overall dimensions, even if not necessary for locating features
- Try to set the scale of the document using the Sheet Properties not the drawings
- You can override the value shown by a dimension line by right-clicking and changing the value under Displayed Text on the left pane