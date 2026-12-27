---
title: "Burn Wire Mechanisms"
notion_id: "2ee8a26d7677806fb1c7ecf9bf3ce568"
notion_url: "https://app.notion.com/p/uworbital/2ee8a26d7677806fb1c7ecf9bf3ce568"
section: "Mechanical"
path: "Mechanical/Project Repository/Burn Wire Mechanisms.md"
---

Source: [www.esmats.eu](https://www.esmats.eu/amspapers/pastpapers/pdfs/2012/thurn.pdf)

<ul>
<li>
One approach is to use a spring loaded cutting mechanism, as shown below. The mechanism is initially kept in place by the nichrome wire looped around the Vectran cable. When current is passed through the nichrome, it heats up, and the compressed spring applies a force to make sure it cuts through the entire Vectran cable. 
</li>
</ul>

<image source="notion-file-block://2ee8a26d-7677-8019-bdf5-e4c5c5fdc203/4860fb2b-7ec2-4bf0-9c24-3466b6e33b83?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image source="notion-file-block://2ee8a26d-7677-80a9-95e8-c36a992433f7/76c7c5a6-0caf-4aac-b3b1-26677bb71e60?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<p />

Source: [Development of 6 U CubeSat’s Deployable Solar Panel with Burn Wire Triggering Holding and Release Mechanism](https://onlinelibrary.wiley.com/doi/10.1155/2019/7346436)

- Another approach is to have some sort of guide clamp that a wire can be wrapped around, with the burn resistor integrated as well. The advantage to this is that the wire would be much easier to install, and only requires one wire (this design used nylon) and doesn’t require a wire to heat and cut.

<image source="notion-file-block://2ee8a26d-7677-80c7-82b4-d41704d5862a/b11a2779-b71b-4fce-8823-7adb3e8fe61f?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<columns>
<column ratio="50">
<image source="notion-file-block://2ee8a26d-7677-8004-a4a6-e8b76598744b/044642b7-575c-4f02-8103-76825f221dd2?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
<column ratio="50">
<image source="notion-file-block://2ee8a26d-7677-80ad-b4a4-dd94aab00b42/b79adda2-cc9c-4e1d-89a4-07c67928db15?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</column>
</columns>

<p>
Source: 
</p>

<ul>
<li>
Similar to the above design, but another thing that we could integrate is the use of pogo pins in powering the burn resistor, so current is automatically cut off when the panel deploys? 
</li>
</ul>

<image source="notion-file-block://2ee8a26d-7677-802a-9282-dbbd1f9b269f/0554a7c5-1e98-4347-b659-875791994c39?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image source="notion-file-block://2ee8a26d-7677-80cb-bbc3-de86b6695f03/31f1b5e6-7177-4bb1-b209-762bbb7fc164?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<p />

<p>
Source: StarLab UofM 
</p>

- Similar to above design but simpler
  <ul>
  <li>
  Burn wire is tied and tightened to a nut and bolt
  </li>
  <li>
  Clamp is a rectangular piece that bolts into wing frame and has 2 through holes that burn wire is fed through
  </li>
  <li>
  wire is wrapped over resistor and fed through clamp on other wing and then tightened with nut/bolt
  </li>
  <li>
  freezer tested and approved 
  </li>
  </ul>
- 1 burn wire for top of wings and 1 for bottom (2 burn wires total)
- blue = resistor and red = burnwire

<image source="notion-file-block://2ef8a26d-7677-80b7-91cf-dadf89c0c0fc/2468e12d-e2e1-4693-a5b1-349ee3d96818?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image source="notion-file-block://2ef8a26d-7677-808d-beae-d887da07c7a5/9a583b64-6541-41f0-bceb-18e1f500089c?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image source="notion-file-block://2ef8a26d-7677-807f-a373-db3243a403f9/ac6ca5ae-fb38-4438-b561-2341d6d4aa3b?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<p />

<p>
Notes from Keiran:<br />- Target current: \~1.6 A (1.4A seems to be minimum, most other designs run 1.6A). 
</p>

\- On-time: 2-10 seconds, tunable (a 555 timer or equivalent, not a fixed hardcoded value).

\- Retriggerable: circuit must be able to fire again on a second command if the first attempt fails, not a one-shot-only design.

\- Isolate power draw after firing - don't let the regulators silently drain the battery between deployment attempts.

\- Expect to need voltage regulation (step-up/step-down) between raw battery voltage and what the nichrome actually sees, rather than wiring the nichrome straight across the battery rail. (Im not sure on this one by sources say so, let elec decide ig)

<p />