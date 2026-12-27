---

<table-of-contents color="gray" />

---

<h1 color="blue_bg">
Executive Summary
</h1>

A summary of the things learned from the design and machining of the 1st iteration. Advice for future design iterations in terms of drawings, chassis design and machining that will improve the practicality as well as ease of manufacturing.

<h1 color="green_bg">
Drawings
</h1>

<ul>
<li>
Use ordinate dimensions in ANSI

- Can use a mix, but only if it will be helpful
</li>
<li>
Use REF dimensions for plate thickness or constraining dimensions
</li>
<li>
Ensure proper implementation of hole callouts in drawings

- Include the type of fastener it is meant for (6 x dia 2.5 thru all M3X0.5)
- Use proper depth convention (blind hole → number, up to next → THRU, through all → THRU ALL)
</li>
<li>
Try to use breakouts instead of hidden lines to promote clarity
</li>
<li>
Make sure notes are all in the same location
</li>
<li>
Use centreline feature when dimensioning 
</li>
</ul>

<h1 color="orange_bg">
Chassis Design
</h1>

- Include machining consideration (dog bone cutouts, locations that .dxf files can reference for parts longer than 30cm) in designs and drawings
  - Incorporate venting holes either co-axial (along the centre-line of axis) or perpendicular to centre-line
- Use nominal thicknesses
- Make sure that there is good mounting capabilities on anything attached (≥ 2 points per face)

<h1 color="pink_bg">
Machining
</h1>

<ul>
<li>
Tapping M2 holes are difficult if not deep enough (causes bottoming out and tap breaks) or big enough; encountered with end panels

<ul>
<li>
Suggested to try to use M3 (enough spacing for M3 with nominal thicknesses) 
</li>
<li>
Suggested to tap deeper than needed to avoid bottoming out
</li>
<li>
Depth ≥ 2x nominal diameter
</li>
</ul>
</li>
<li>
Deburr after subtractive machining 
</li>
<li>
Split parts longer than 30cm into two in .dxf files 
</li>
<li>
Ensure you are not damaging tool by applying lubricant, performing pecking motion and by not forcing tool to move (tap will naturally come out by following threads)
</li>
<li>
Try to mill all the holes

<ul>
<li>
More accurate 
</li>
<li>
M2 flathead can be 2.5 easily (Brian)
</li>
</ul>
</li>
<li>
Bring holes in by \~1/8 inch to avoid machining through parallels (used to raise from the from and flatten part)
</li>
<li>
Use x-stop for easy zero-ing along x direction
</li>
<li>
Diagonal trusses are weak against clamping 

- Squished frame such that machining holes made in a previous can will be difficult
</li>
<li>
Give notice to shop in terms of session and parts to increase efficiency, come in with groups

- same parts try to group together
</li>
<li>
Give the fasteners to test the fit
</li>
<li>
Y is prolly best to be on the top left since mill base moves towards machinist 
</li>
</ul>

<p />