---
title: "Spacecraft Thermal Control"
notion_id: "28a8a26d76778030b540cd53280eb989"
notion_url: "https://app.notion.com/p/uworbital/28a8a26d76778030b540cd53280eb989"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Spacecraft Thermal Control.md"
---

<p>
This page covers the basic knowledge in spacecraft thermal control, including orbital environments, available technologies, and more.  
</p>

<h2>
Spacecraft thermal environments 
</h2>

A spacecraft in low Earth orbit can essentially be analyzed as an energy balance of a number of heat loads, namely:

<ul>
<li>
Solar flux from sunlight 

- Min = 1316 W/m\^2
- Mean = 1367 W/m\^2
- Max = 1420 W/m\^2 \[3\]
</li>
<li>
Albedo, or sunlight reflected from the Earth’s surface 

- \~0.25 - 0.35 \[3\]
</li>
<li>
IR radiation from the Earth

- \~214 - 266 W/m\^2 \[3\]
</li>
<li>
Internal heat generation 
</li>
</ul>

These loads contribute to the heat stored within the satellite, as well as any heat radiated away \[1\].

<image source="notion-file-block://28b8a26d-7677-8073-8e29-dd2af3d166f1/a6ad3177-33ca-440f-895e-d92e0937afb6?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

## Orbital Parameters

To work with Earth orbits, we need to define some terms.

<columns>
<column ratio="56.25">
<image source="notion-file-block://28b8a26d-7677-80b3-8af2-e9b5dcad4311/352844fe-4e79-4bff-a93a-47195c15a7ae?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</column>
<column ratio="43.75">
<image source="notion-file-block://28b8a26d-7677-8052-800c-e1508b781dd4/695f880c-1307-4e09-939e-dfedd79441e8?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</column>
</columns>

<ul>
<li>
Equatorial plane = plane of the Earth’s equator.
</li>
<li>
Ecliptic plane = plane of the Earth’s orbit around the sun.
</li>
<li>
Orbit inclination = angle of the orbital plane relative to the equatorial plane. 
</li>
<li>
Apogee/perigee = highest/lowest points of the orbit, respectively.
</li>
<li>
Ascending/descending node = where the orbit crosses the Earth’s equator when going from the southern → northern hemisphere or vice versa, respectively. 
</li>
<li>
Right ascension and declination = celestial coordinate system, right ascension is measured counterclockwise from the vernal equinox, and declination is measured from the equatorial plane. 
</li>
<li>
Argument of apogee = angle between the ascending node and apogee, measured in the direction of satellite motion.
</li>
<li>
Beta angle = minimum angle between the solar vector and the orbital plane \[2\].

<image source="notion-file-block://28b8a26d-7677-800f-92d5-e5296ba47e56/4d56a4c2-92bc-4c14-9ded-cb5f8cb2e35c?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

Note: for a beta angle of 0, the satellite’s orbit appears to be a line to the sun, and it experiences maximum albedo but also the maximum eclipse duration. At 90 degrees, the satellite experiences no eclipse but also no albedo. The angle is defined to be positive if the satellite is seen to orbit counterclockwise as seen from the sun.
</li>
</ul>

## General Temperature Constraints \[3\]

<image source="notion-file-block://28b8a26d-7677-8050-b247-e3d137e0b0aa/7a4b915f-cf8c-4cc8-a2db-53a3e4b0b1a0?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image source="notion-file-block://28b8a26d-7677-8058-9511-c574c0ec56e9/4ae0559c-ea68-45e8-9eb5-ca1fa23ee82a?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

## Sources List

\[1\]: [7.0 Thermal Control](https://www.nasa.gov/smallsat-institute/sst-soa/thermal-control/)

\[2\]: Spacecraft Thermal Control Handbook - David Gilmore

<span color="yellow_bg">\[3\]: </span>[<span color="yellow_bg">ntrs.nasa.gov</span>](https://ntrs.nasa.gov/api/citations/20230003714/downloads/Thermal%20Design%20for%20Spaceflight.pptx.pdf)