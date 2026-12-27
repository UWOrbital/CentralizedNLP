---
title: "Deorbiting"
notion_id: "1ae8a26d767780a19ca4fa12ae5015c2"
notion_url: "https://app.notion.com/p/uworbital/1ae8a26d767780a19ca4fa12ae5015c2"
section: "Mechanical"
path: "Mechanical/Project Repository/Deorbiting.md"
---

<b>Objective: </b>Implement a design to accelerate the deorbit process in comparison to natural deorbiting.

<p>
<b>Current Practices:</b> 
</p>

- Electrodynamic tether
- Terminator Tape

<b><u>Terminator Tape</u></b>

<p>
Useful Resource: 
</p>

[https://digitalcommons.usu.edu/cgi/viewcontent.cgi?article=5080&context=smallsat#:\~:text=The Terminator Tape™ is,time of approximately thirty months](https://digitalcommons.usu.edu/cgi/viewcontent.cgi?article=5080&context=smallsat#:~:text=The%20Terminator%20Tape%E2%84%A2%20is,time%20of%20approximately%20thirty%20months).

<b><u>Summary of Above Resource</u></b>

<ul>
<li>
Can be used to avoid collisions during deorbiting
</li>
<li>
Box-shaped structure that is fastened to the side of the satellite 
</li>
<li>
An electrical signal will activate the release mechanism which removes the cover plate from the ‘box’. This results in an unravelling of the tape.
</li>
<li>
The deorbit mechanisms are:

- Electrodynamic drag - dominant at altitudes above 700 km
- Aerodynamic drag - dominant at lower altitudes
</li>
</ul>

Electrodynamic Effects

- The tape, being conductive, generates a voltage as it orbits in the Earth’s magnetic field. The difference in voltage between the two ends of the tape cause current to flow along the tape.
- This flow of current in the presence of the Earth’s magnetic field creates a force along the tape that opposes the velocity of the satellite.

Aerodynamic Effects

- The aerodynamic drag, like the electrodynamic drag, opposes the satellite’s motion and acts on the tape’s (frontal) area

For maximum effectiveness, it is best to have the tape stabilized with respects to its vertical orientation. This is typically only an issue at lower altitudes as the aerodynamic drag causes a ‘twisting’ of the tape. However, since the flight duration at lower altitudes is much shorter that at higher altitudes, this reduced effectiveness doesn’t have a major impact on the overall deorbit time.

\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_\_

Brainstorming Designs:

<ul>
<li>
Orientate solar panels normal to the velocity vector to increase the cubsat’s area
</li>
<li>
Have sail bunched up in the bottom of the cubesat and release it
</li>
<li>
Combine solar panels with the sails (have the sails extend from the ends)

- It allows us to dynamically orientate the sail in this design
- Consider vibrations so that solar panel does not unlatch during take-off or random vibration test
</li>
<li>
One idea may be to use a burn wire, where the panels are spring loaded but secured by a wire on the ground, and once in orbit a lot of current is passed through this wire to melt it, thus releasing the panels. 
</li>
</ul>