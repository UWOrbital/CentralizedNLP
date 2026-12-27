---
title: "Geometric Dimensioning and Tolerancing Conventions"
notion_id: "1b77685746bc45eb999b31e35b31a946"
notion_url: "https://app.notion.com/p/uworbital/1b77685746bc45eb999b31e35b31a946"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Geometric Dimensioning and Tolerancing Conventions.md"
---

<span color="orange">By: Matthew Ong</span>

<span color="orange">Date: October 26, 2021</span>

<callout icon="❗" color="gray_bg">
This document is to introduce GD&T practices in engineering drawings
</callout>

---

<table-of-contents color="gray" />

---

<h2 color="green_bg">
Definitions
</h2>

- Datum: Theoretical reference location for a dimension (point, centre line/line, plane) \[1\]
- Feature: A physical portion of a part
- Datum Feature: Physical reference location (surface, holes, faces, slots) where a theoretical datum exists \[1\]
- Maximum Material Condition (MMC): The condition using corresponding size with minimum material reduction (largest size of an external feature or smallest size of an interal feature) \[1\]
- Least/Minimum Material Condition (LMC): The condition using corresponding size with maximum material reduction (smallest size of an external feature or largest size of an interal feature) \[1\]
- Regardless of Feature Size (RFC): The default condition that dictates a cotrol not being defined by feature size; overriden by MMC and/or LMC modifiers \[2\]
- Size Tolerance: Numeric values/bounds that define the size of the feature
- Geometric Tolerance: Numeric values/bounds that define the allowable form deviation of the part
- +- Tolerance: Upper and lower bounds on size (lenghts, widths, diameters) and position deviations
- Features of Size (FOS): Features that can be measured across opposing points (holes, shafts)
- Tolerance Zone (TZ): The space of allowable deviation defined by GD&T controls

<h2 color="purple_bg">
Basic Conventions
</h2>

<ol>
<li>
Rule #1 of GD&T (Envelope Principle) → Size tolerances (+- values) can indirectly control geometric and size variations \[2\]

→ A shaft with a nominal diameter of 10mm and a tolerance of +-0.5 has an allowable <b>size variation of 1mm </b>and a <b>circularity tolerance of 1mm (must fit inside a 10.5mm diameter circle or at MMC)</b>
</li>
<li>
Decimal values that have a leading zero (0.XX) are defined in millimeters and without (.XX) are in inches
</li>
<li>
Bonus tolerances/Virtual condition of a external feature can be calculated with MMC + geo tol; internal feature with MMC - geo tol \[1\]
</li>
<li>
Control frames beneath size dimensions indicate it controls a centre-line
</li>
<li>
Datums are perpendicular to one another 
</li>
<li>
Basic dimensions (perfect value target) are denoted in boxes and tolerances are referred to associated control frame
</li>
</ol>

<h2 color="blue_bg">
GD&T Symbols Table and Defintions
</h2>

<image source="notion-file-block://496b7544-69d6-48f9-866d-d20c2d5a8f4f/0fdf3c5c-e8f1-4b08-a553-04940d0f7a27?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-26_at_7.29.35_PM.png">
\[3\] GD&T Table
</image>

<columns>
<column ratio="50">
1. Form controls the shape of features and refine size
   <toggle>
   Flatness

   → Tolerance cannot be modified and no datum

   <p color="pink">
   Def. Two parallel planes at specified distance apart that the entire feature must lie \[2\]
   </p>

   <image source="notion-file-block://060f1c3d-7857-4c44-86cb-b8b35a7d4fc2/a0e7431e-9dc1-4f14-a6ac-c0e859f8e44e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-31_at_12.44.48_AM.png" />
   </toggle>

   <toggle>
   Straightness

   → Tolerance of centre-lines/axes can only be modified and no datum

   <p color="pink">
   Def. Two parallel lines at specified distance apart that the entire line feature must lie \[2\]
   </p>

   <image source="notion-file-block://0ef11ae1-3459-45eb-80c3-caa832e85c87/0fe90ef2-5ca0-4284-b80a-c9031244c5cc?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-31_at_12.48.01_AM.png" />
   </toggle>

   <toggle>
   Cylindricity

   → Tolerance cannot be modified and no datum

   <p color="pink">
   Def. Two cocentric cylinders at specified distance apart that the entire feature must lie \[2\]
   </p>

   <image source="notion-file-block://ee8c8eeb-fc30-43a7-857d-e4ca742b84fe/aa320d86-8d65-422a-b9f6-47c494012b0b?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-31_at_12.49.48_AM.png" />
   </toggle>

   <toggle>
   Circularity

   → Tolerance cannot be modified and no datum

   <p color="pink">
   Def. Two cocentric circles, perpendicular to centre-axis, at specified distance apart that the surface feature must lie \[2\]
   </p>

   <image source="notion-file-block://7142ede9-5add-4b5e-a794-3353d005e3c9/4b8bb8a9-692a-4847-bae6-1f3885a136c0?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-31_at_12.55.29_AM.png" />

   <p />
   </toggle>
</column>
<column ratio="50">
3. Location controls position of feature
   <toggle>
   Position (Most common and prefer over +-)

   → Can be modified and needs datum

   → Can specify centre position (2 datums) or position (3 datums) with appropriate basic dimensions

   <p color="pink">
   Def. A TZ defined by the specifed diameter that the feature's true centre must lie \[2\]
   </p>

   <image source="notion-file-block://eefe98ca-5e15-442c-bfb0-d80981837431/0ae1e08a-5edf-4b79-8c51-57267048ad88?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-31_at_1.14.21_AM.png" />

   Note: Actual centre distance must be less than tolerance value
   </toggle>

   <toggle>
   Profile

   → Cannot be modified and can have datum

   <p color="pink">
   Def. Two parallel planes/lines, following feature contours, at specified distance apart that the feature must lie \[2\]
   </p>

   <image source="notion-file-block://b626b820-ff7a-4bc7-ba64-be2535a7a165/464c2c8c-f11f-4210-a7d8-17a742a3c7fa?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-31_at_1.16.58_AM.png" />

   <image source="notion-file-block://7cea82c0-72fe-4a23-97f6-b3d8adfa3868/c2e28907-2ba9-4ba5-bbb0-3fb801b7bff9?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-31_at_1.17.08_AM.png" />
   </toggle>

   <toggle>
   Symmetry (Not recommended)

   → Cannot be modified and needs datum

   <p color="pink">
   Def. Two parallel planes, relative to datum, at specified distance apart that all median points (midpoints between opposing surfaces) must lie \[2\]
   </p>

   <image source="notion-file-block://61639567-de17-4e4d-a69d-37ba10081c76/5fc559e4-9c41-4f14-a9dd-eaea8ec6c9e5?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-31_at_1.20.51_AM.png" />
   </toggle>

   <toggle>
   Cocentricity (Not recommended)

   → Cannot be modified and needs datum

   <p color="pink">
   Def. Two cocentric cylinders at specified diameter that all median points (based on cross section) must lie \[2\]
   </p>

   <image source="notion-file-block://3c53f01c-48d9-40af-aed3-574b6693b114/f3f2255e-d605-45a0-bebf-51b342695017?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-31_at_1.24.57_AM.png" />
   </toggle>
</column>
</columns>

<columns>
<column ratio="50">
2. Orientation controls the tilt of features and refine location
   <toggle>
   Parallelism

   → Can be modified and needs datum

   → Can control surfaces and lines

   <p color="pink">
   Def. Two parallel planes/lines, parallel to datum, at specified distance apart that the feature must lie \[2\]
   </p>

   <image source="notion-file-block://1a1d7c1e-3666-40b9-8375-cab97a08a1ff/a0e7431e-9dc1-4f14-a6ac-c0e859f8e44e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-31_at_12.44.48_AM.png" />
   </toggle>

   <toggle>
   Perpendicularity

   → Can be modified and needs datum

   → Can control surfaces and lines

   <p color="pink">
   Def. Two parallel planes/lines, perpendicular to datum relative to feature, at specified distance apart or diameter that the feature must lie \[2\]
   </p>

   <image source="notion-file-block://60e4b657-ac8a-4cab-b5d6-881d625b13a1/d0b155bc-2a43-456d-93d6-92559e8cad0d?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-31_at_1.01.46_AM.png" />

   <image source="notion-file-block://e36000e1-2f7c-4659-8d5e-df19e3c3662e/d90b68f5-e64b-4810-a113-0a87cab2a373?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-31_at_1.01.53_AM.png">
   at M modifier refers to MMC virtual condition
   </image>
   </toggle>

   <toggle>
   Angularity

   → Can be modified and needs datum and basic angle dimension

   → Can control surfaces

   <p color="pink">
   Def. Two parallel planes, at the feature's angle relative to datum, at specified distance apart that the feature must lie \[2\]
   </p>

   <image source="notion-file-block://ad73400c-49aa-468a-a828-d8144792fbb4/7f8b7152-86b9-412f-bd61-37de04d0019c?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-31_at_1.04.54_AM.png" />
   </toggle>
</column>
<column ratio="50">
4. Runout controls the smoothness of feature

<toggle>
Circular

→ Cannot be modified and needs datum

<p color="pink">
Def. A TZ defined by two cocentric circles at specified distance apart, relative to the datum that the cross-section feature must not surpass \[2\]
</p>

<image source="notion-file-block://ff327843-1f7e-4acf-be6b-15b003e25546/731c2c13-ef09-42d2-9284-c743b09e9388?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-31_at_1.26.47_AM.png" />
</toggle>

<toggle>
Total

→ Cannot be modified and needs datum

<p color="pink">
Def. The same as circular, but refers to entire length of feature \[2\]
</p>

<image source="notion-file-block://16925187-e6ed-4efb-ab33-68c64fb6f8f2/d052a562-6f75-4086-b461-ee24fab511dc?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-31_at_1.31.32_AM.png" />
</toggle>
</column>
</columns>

## References

\[1\] ME100 Engineering Graphics & Design Course Notes - 2019 Edition by J. R. Baleshta

\[2\] [https://www.gdandtbasics.com/gdt-symbols/](https://www.gdandtbasics.com/gdt-symbols/)

\[3\] [https://2l2cay2y05fl2aba9x29f5xj-wpengine.netdna-ssl.com/wp-content/uploads/2021/01/gdt-symbols-chart.jpg](https://2l2cay2y05fl2aba9x29f5xj-wpengine.netdna-ssl.com/wp-content/uploads/2021/01/gdt-symbols-chart.jpg)

<p />