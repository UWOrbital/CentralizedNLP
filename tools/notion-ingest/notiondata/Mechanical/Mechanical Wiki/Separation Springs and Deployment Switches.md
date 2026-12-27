---
title: "Separation Springs and Deployment Switches"
notion_id: "c554a0f9ef3c45cc8b9b87dc0d7bd782"
notion_url: "https://app.notion.com/p/uworbital/c554a0f9ef3c45cc8b9b87dc0d7bd782"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Separation Springs and Deployment Switches.md"
---

<span color="orange">By: Matthew Ong</span>

<span color="orange">Date: February 25, 2022</span>

---

<table-of-contents color="gray" />

---

<h1 color="green_bg">
Introduction
</h1>

For a CubeSat to be deployed, two important mechanisms must be present in the design: separation springs and deployment switches. Both mechanisms have an integral role in the deployment of the CubeSat in both the process of ejection and turning on electrical systems. Separation springs are generally mechanical plungers that, when released from a compressed state, exerts enough force to eject the CubeSat from the launch provider. The compressed state of the spring-like mechanism stores an amount of energy, which can then be transformed into kinetic energy with a certain velocity \[1\]. Deployment switches are important to the onboard electrical systems, as the switches will turn on the systems when the CubeSat is at a safe distance from the launch provider.

<p />

The CSDC mandates that the 3U CubeSat must have a minimum of three deployment switches and two separation springs that exert no more than 6.67N in total \[2\]. Further, each deployment switch cannot extert a force greater than 3N when applicable \[2\]. The CSDC outlines two common configurations (Figure 1).

<image source="notion-file-block://d093bdf2-8682-4cd1-bdb8-f8ffde145719/9d6b9277-3362-4d71-a63e-f3eed6f3b939?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2022-02-25_at_2.08.12_AM.png" />

<h1 color="green_bg">
Proposed Locations
</h1>

## Separation Springs

<p>
With the CSDC mandate of two separation springs, it is <span color="blue">highly recommended that either option 1 or 2 is chosen</span>. Diametrically opposed springs, under the given requirement, gives the best stability. 
</p>

## Deployment Switches

Following the CSDC recommendation, <b>two</b> of the three required deployment switches will be placed on the remaining corners. These <span color="red">deployment switch will require a pin (non-actuated or pushers)</span> that will open and close the switch. These pins will be different from the separation springs and will not have the functional purpose of providing a separation force; the pins are the mechanical interface to open and close the deployment switch. This deployment switch is found in  PumpkinSpace designs (Figure 2).

<image source="notion-file-block://c3a45ea9-f183-4c0c-9590-b30b265abada/b476c6c2-ef34-48d7-b8da-c5ba71708780?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2022-02-25_at_2.32.21_AM.png">
\[3\]
</image>

<p />

The third deployment switch (alternatively, this design can be applied to the two switches or all) is of the roller variety that remains closed while it is in contact with the deployment rails (Figure 3). For this variety, along with the maximum force of 3N, the switch must be “centred with respect to the rail” and “At least 75% of the spacecraft rails shall be in contact with the dispenser rails” \[2\]. These switches will require different spatial requirements from the plunger/pin switches. <span color="red">This is recommended if the third deployment switch is required to be mechanically triggered</span>.

<image source="notion-file-block://e1ab0681-bc10-4594-aea6-586c81b9dfce/f18cf9cb-c2ab-4786-845b-102672f0849d?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2022-02-25_at_2.47.05_AM.png">
\[4\]
</image>

However, the third final deployment switch only needs to meet the criteria that it is a mechanical switch that “\[corresponds\] to \[an\] inhibit in the main electrical system” \[2\]. A Project team had two deployment switches that “deactivated by connecting \[a specific\] jumper pin” \[5\]. These deployment switches were not necessarily mechanically inhibits, but were based on electrical surges: “\[the switches\] disconnect the battery from the electrical load and act like a protection system against over-discharging” \[5\]. This is consistent with CSDC requirements in that it corresponds to an inhibit, but further clarification is needed. <span color="red">This is recommended if the third deployment switch if a mechanical switch triggered with electrical surges.</span>

<h1 color="purple_bg">
References
</h1>

\[1\] [https://scholarworks.wmich.edu/cgi/viewcontent.cgi?article=3795&context=honors\_theses](https://scholarworks.wmich.edu/cgi/viewcontent.cgi?article=3795&context=honors_theses)

\[2\] [https://www.csdcms.ca/documents/CubeSat\_DC/CSDC\_DIETR\_6a.pdf](https://www.csdcms.ca/documents/CubeSat_DC/CSDC_DIETR_6a.pdf)

<columns>
<column ratio="6.25">
<p>
\[3\] 
</p>
</column>
<column ratio="93.75">
<file source="notion-file-block://fbdba637-5560-4e44-8a2b-f021746dc354/ed19f1ec-a0b2-4c82-b1b4-3c0f84f01ef6?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=NAG-1204-Design-and-Analysis-for-a-CubeSat-Mission.pdf" />
</column>
</columns>

\[4\] [http://nanoracks.com/wp-content/uploads/Current\_edition\_of\_Interface\_Document\_for\_NanoRacks\_Smallsat\_Customers.pdf](http://nanoracks.com/wp-content/uploads/Current_edition_of_Interface_Document_for_NanoRacks_Smallsat_Customers.pdf)

\[5\] [https://jossonline.com/storage/2021/07/Final-Kim-BIRDS-BUS-A-Standard-CubeSat-BUS-for-an-Annual-Educational-Satellite-Project-Pub-History.pdf](https://jossonline.com/storage/2021/07/Final-Kim-BIRDS-BUS-A-Standard-CubeSat-BUS-for-an-Annual-Educational-Satellite-Project-Pub-History.pdf)

<p>
Other 
</p>

- [https://present5.com/2001-university-of-tokyo-cubesat-project-university-of/](https://present5.com/2001-university-of-tokyo-cubesat-project-university-of/)