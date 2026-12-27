---
title: "Materials (Rubbers, Steels, Adhesives)"
notion_id: "70ba29a59d9742989e2e0c84b1e38922"
notion_url: "https://app.notion.com/p/uworbital/70ba29a59d9742989e2e0c84b1e38922"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Materials (Rubbers, Steels, Adhesives).md"
---

<span color="orange">By: Om Patel, Rijin Muralidharan, Alibaba5352</span>

<span color="orange">Date: August 31, 2021</span>

<callout icon="❗" color="gray_bg">
\<Any warnings can be put here!>
</callout>

---

<table-of-contents color="gray" />

---

<h1 color="blue_bg">
Executive Summary
</h1>

Due to the unique conditions of space, additional considerations must be made when selecting materials for a CubeSat, compared to those that would otherwise be made for terrestrial uses. This paper aims to explore the topic of steels, rubbers and adhesives, and their respective properties in space, evaluations of their viabilities as well as provide recommendations for their use.

<h1 color="green_bg">
Introduction
</h1>

<p>
The material being used in any device is undoubtedly one of the most important aspects that must be thoroughly evaluated. When it comes to the CubeSat and its journey to space, materials that are used should be able to fully adapt to space conditions. The following is an explanation of these conditions when selecting the ideal materials. 
</p>

---

### Factors to Consider when Selecting Materials

A variety of factors must be considered in order to evaluate the viability of materials in the unique environment of space. The following is a list of these factors and a brief explanation: \[1\]

<toggle>
Radiation:

<p>
Materials in space must be able to withstand radiation, which can come from places such as radiation belts, solar emissions, and cosmic radiation. Radiation can remove structural material, but this effect is minimal on a short-term mission such as that of CubeSats. 
</p>

One method employed by larger satellites to reduce the effect of radiation is using solar cells to hide the deployment structure from the sun
</toggle>

<toggle>
Magnetic Influences:

Since the Earth produces a magnetic field, a <u>non-magnetic material is best used for most of the structure. </u>

A ferromagnetic material would be susceptible to orientation changes due to the magnetic dipole moment induced by motion through the magnetic field, in which case attitude-control boosters would have to be used.
</toggle>

<toggle>
Plasma Fields:

Plasma fields are the result of interactions between solar wind and the Earth's magnetic field. Hot plasma charges the surface of spacecraft in geostationary Earth orbit (GEO). This surface charging can exceed breakdown voltages, produce static discharges, and disrupt electronic components

<u>An electrically conductive material should be used for the structure, allowing it to act as a ground plane, thus mineralizing the charging effects.</u>
</toggle>

<toggle>
Thermal Differentials:

Thermal differentials are caused by uneven heating of the spacecraft. While space has a temperature of 168°C (-270 °F), only the side facing the sun is heated. Materials with high thermal expansion coefficients are not preferred, as uneven expansion can cause thermal and structural stresses.

<u>It would be beneficial to use a single material throughout the structure, or materials with similar thermal expansion coefficients- preferably low.</u>

A net coefficient of zero for a structure is theoretically possible within the temperature limits. Composites such as Kevlar, are currently being utilized in this manner.
</toggle>

<toggle>
Net Zero Atmospheric Pressure:

<p>
The near zero atmospheric pressure (1.3\*10\^-12 kPa) in the space environment results in two main processes: Sublimation and Outgassing. 
</p>

Sublimation is state change of a material from solid to a vapor without becoming a liquid. This can cause whiskers and deposits to form as the material reverts back to the solid state. Sublimation rate is directly proportional to the vapor pressure of materials. <u>Therefore, materials with higher vapor pressures like many composites should be avoided. </u>

Outgassing is the release of foreign materials previously absorbed in the structural material. <u>Outgassing databases should be consulted when selecting materials.</u> An example of one is available at link \[2\]
</toggle>

<toggle>
Travelling Debris:

Although much space-debris is destroyed upon reentry of the Earth's atmosphere, much more debris is appearing in orbit due to human space activities. Initial origins of orbital debris include explosions, solid rocket motor firings, hypervelocity collisions, and the degradation of orbiting spacecraft structures. Meteoroids and micrometeroids are other sources of space debris. Meteoroids originate from the breakup of asteroids and comets. Micrometeroids consist of small particles and dust that travel through space high velocities. These particles are in the range of microns and travel at velocities 20 to 30 times the speed of a bullet.

Despite efforts to track space debris, there is still a high level of uncertainty in the understanding of the debris population.

<p>
The probability that debris will collide with a spacecraft is dependent on the spacecraft's size and debris flux through the orbital region, therefore this is not a large threat to cubesats. 
</p>

The cataloged space object flux in the GEO region varies as a function of altitude above and below GEO. Going 50 km above and below the exact geostationary orbit causes the flux to drop by almost a factor of ten. However, the viability of selecting an altitude higher or lower than GEO should be considered with the launching company and the rules.
</toggle>

<toggle>
Structural Support:

<p>
Any material must supply the required amount of structural support to prevent the structure from folding or buckling. Specifically, the structure must keep the array planar and pointed continuously at the sun. The structure must also be able to withstand gravitational forces from the sun, Earth, and moon. These gravitational forces acting on the structure were calculated to be\[1\]:

Fsun = 0.00581 N (0.001306 lbf)

Fearth = 0.3172 N (0.0713 lbf)

Fmoon = 0.000009 N (0.0000064 lbf)
</p>
</toggle>

---

<p>
With respect to the factors listed above, this paper first discusses the viability of steel as it explores its properties along with the precautions necessary with each type of steel being used. Similarly, this paper also discusses the viability of rubber and adhesives whilst explaining their specific properties and limitations. 
</p>

<h1 color="orange_bg">
Body
</h1>

## Steels

Steels are an alloy of iron and carbon used to create a tougher, harder, and more resilient upgrade from plain iron. The most basic steels, often called plain-carbon steels, only have carbon and iron as their main constituents, with a little bit of manganese, the carbon by weight constituents 0.05-2.0 %wt. \[8\]

<p>
Alloying additions to plain carbon steels produce a wide range of alloy steels with improved performance. Alloying effects can be microstructure-related: for example, control of transformation effects, control of grain size, carbide precipitation; process-related: workability, heat-treatment, hardenability and weldability; corrosion-related: forming adherent oxide films on the surface. Depending on the level of additions, some elements have an effect on all of these.\[3\] 
</p>

<p />

Steels are used in structural items (e.g. rocket motor casings) and within engineering components (e.g. bearings and springs) in a variety of subsystems and devices. This is due to the high tensile strength, high ductility and weldability of steel. \[3\]

<p />

<p>
When it comes to steels the varying amounts of carbon often increase the tensile strength of the material at the cost of ductility and increases the brittleness of the material. 
</p>

<p />

They are two main types of steel: High alloy and low alloy steel.\[8\]

<toggle>
<b>Carbon Steel ( Low Alloy Steel )</b>

<p>
This steel is makes up 90 % of steel production, and is known to exceptionally strong. It is divided into three subtypes which correspond to the varying carbon amount found within the steel type. \<0.25 wt%, 0.25-1.5 wt%, and \<1.5 wt% in low, medium, and high carbon steel, respectively. 
</p>

<toggle>
Low Carbon Steel \[ Mild Steel \] ( \<0.25 wt% C)

Low carbon steel is further divided into: Plain Low-carbon steel, and High strength, low alloy steel.

<p>
Plain Low-carbon steel has only carbon as it main alloying element it is softer and weaker , but is more ductile and tougher making it easier to machine and weld. Also is the cheapest steel to produce. 
</p>

<u>Applications: </u>buildings, pipelines, bridges, and tin cans

<u>Applications:</u> pipelines, buildings, bridges and tin cans \[3\]

<p>
High Strength, low alloy steel has other elements as alloying elements such as Cu( Copper), V (Vanadium), Ni (Nickel), and Mo(Molybdenum) ( could be as high as 10 wt%). These steels are more resistant to corrision, have more strength. 
</p>

<u>Applications:</u> bridges, towers, support columns in skyscrapers, pressure vessels\[3\]

<u>Applications: </u>bridges, towers, support columns in skyscrapers, pressure vessels
</toggle>

<toggle>
Medium Carbon Steel ( 0.25 - 1.5 wt% C )

Medium Carbon Steel is stronger but is less tough and ductile than mild steel.

Heat treatable medium carbon steels are often alloyed with Cr, Ni, and Mo

These steels are used in high strength, tough, and wearing resistance situations

<u>Applications:</u> railway, wheels, tracks, gears, crankshafts, machine parts

Stronger than low-carbon steel but less ductile and lower in toughness.

Used in high strength, wear resistance and toughness situations

Heat treatable-alloying with Chromium(Cr),Nickel (Ni), Molybdenum (Mo)

<u>Applications: </u>railway wheels and tracks, gears, crankshafts, machine parts
</toggle>

<toggle>
High Carbon Steel ( >1.5 wt% C )

Are the hardest and strongest steel, but least ductile

They also wear resistant.

Almost always used in harderned and tempered form.

Tool steel is famous for being hard and both heat and scrape resistant. The name is derived from the fact that they are very commonly used to make metal tools, like hammers. For these, they are made up of things like cobalt, molybdenum, and tungsten, and that is the underlying reason why tool steel has such advanced durability and heat resistance features. \[9\]

<p />

<u>Applications</u>:cutting tools and dies for forming shapes of materials, knives, razors, hacksaw blades, springs, high-strength wire

<p />
</toggle>
</toggle>

<toggle>
<b>Stainless Steel ( High Alloy Steel)</b>

Known for its shiny exterior due to the high chromium content ( 10-20%) found within stainless steel. It is highly resistant to corrosion and is also less prone to ferromagnetism, at least in the 300 series. It is also easily shapable into a variety of shapes due to high flexibilty, and manipulation. They also exhibit a number of other properties making them useful engineering materials (oxidation resistance, creep resistance, toughness at low temperature, magnetic or thermal characteristics).  There are three main types each defined by their crytsalline structure and chromium content: Martensitic, Ferritic, and Austenitic.

<p />

Types and Applications

<b>Martensitic( harder, higher tensile strength, less ductile, wear resistant, more prone to corrosion)</b> – rifle barrels, cutlery, jet engine parts,<br /><b>Ferritic ( magnetic, not as prone to corrosion as Martensitic) </b>– automotive exhaust, high temperature valves,glass molds, combustion chambers<br /><b>Austenitic ( least prone to corroison due to more Chromium, more ductile, and not magnetic) </b>– chemical and food processing equipment,cryogenic vessels, welding construction
</toggle>

<toggle>
<b>Precautions for Steels</b>

Depending on the alloy, some steels exhibit poor weldability. This is linked to the carbon content (or carbon-equivalent value) and can produce brittleness in the weld affected zone. \[3\]

Steels are prone to corrosion in atmospheric and acidic aqueous solutions. Some strong acids can be handled by low-carbon steels (mild steel), although a careful evaluation of the concentration ranges is needed. Alkaline solutions have a slow corrosion rate (owing to a passivation-effect), but corrosion rates are fairly high in hot, high alkali concentrations. Low-alloy steels, depending on the composition, tend to have better resistance to atmospheric corrosion. High-alloy steels with nickel contents >3 % show improved resistance to atmospheric and marine environments, although Cr-levels can promote pitting in some conditions. Stress corrosion cracking occurs in steels in hot (>40 ºC approx.) caustic solutions and in some other chemical solutions (ammonia, nitrate, hydrogen-sulphide containing).

Higher strength steels are also prone to SCC( stress corrosion cracking) in seawater and other chloride solutions. High-strength steels are susceptible to hydrogen embrittlement resulting from hydrogen pick-up during plating and pickling processes (or excessive cathodic protection). Such problems in parts are normally alleviated by a post-process baking procedure.
</toggle>

<toggle>
<b>Precautions for Stainless Steels</b>

Austenitic stainless steels can suffer stress corrosion cracking in chloride environments and they can be prone to pitting, crevice corrosion and weld decay unless composition, heat-treatment and service conditions are carefully controlled.\[3\]

Austenitic stainless steels of the 300-series are generally resistant to stress corrosion cracking. Martensitic stainless steels of the 400-series are more or less susceptible, depending on composition and heat treatment. Precipitation hardening stainless steels vary in susceptibility from extremely high to extremely low, depending on composition and heat treatment. The susceptibility of these materials is particularly sensitive to heat treatment, and special vigilance is required to avoid problems due to SCC.\[3\]

Stainless steel parts and fabrications shall be cleaned carefully prior to operation in service. Heat treatment can thicken the oxide film to produce scale or deplete the subscale metal of chromium. Welding spatter and flux residues can promote localized corrosion. Embedded carbon-rich materials from machining can react with chromium at high temperatures. Cleaning processes are normally chemical pickling using various combinations of acids, the residues of which also have to be removed thoroughly. Some grades can be susceptible to hydrogen embrittlement resulting from hydrogen pick-up during pickling processes.
</toggle>

<toggle>
<b>Music Wire</b>

This High carbon steel is the best steel for small springs due to high fatigue properties, and high uniform ulitmate tensile strength. \[3\] <i><b><u>Note</u></b></i> not all the info, such as prices can from source three, please look into google doc, as it shows the link for the information not found in source 3. Same goes for the other tables

<p />

<database url="https://app.notion.com/p/90223c5c4eee47fe885e20b45ce1a474" data-source-url="collection://efd9e081-d656-42ce-a3d2-c3bbb845b22f" inline="true">
Music Wire Mechanical Properties
</database>
</toggle>

<toggle>
<b>AISI 304</b>

This is great Stainless steel type due to high Ultimate tensile strength, resistance to corrosion, and most importantly it is non-ferromagnetic for structural components such as rocket motor casings. Would be a great candidate for the base structure of cubesat, as well. As compared to aluminum, it is harder, has a much greater elastic modulus, and is less prone to thermal expansion.

<database url="https://app.notion.com/p/829ae7fd73704985bd8beba72a5aaa66" data-source-url="collection://3771a08a-61ff-432e-a6fa-e19c734cd6f3" inline="true">
Mechanical Characteristics of AISI 304 vs AA 7075-t6 ( Aluminum)
</database>
</toggle>

<toggle>
<b>AISI 440C</b>

This Stainless Steel known for the ball bearings and races due to excellent hardness, and corrosion resistance

<database url="https://app.notion.com/p/5caaf87fd6bd459cab17dff2fcfd7947" data-source-url="collection://e5de2a76-8d3d-4bdd-a552-5417baf38d53" inline="true">
Mechanical Characteristics of AISI 440C
</database>
</toggle>

<toggle>
<b>A 286</b>

This super alloy is can be used at temperatures up to 700 C. Its main uses are highly loaded fasteners.\[3\]

<database url="https://app.notion.com/p/e90326c4c8a64c36a01ef64cbcba93b6" data-source-url="collection://baa942a7-4501-46b9-ba3b-adcfc31ea380" inline="true">
A 286 Mechanical Properties
</database>
</toggle>

Here is the link to my research on comparing Titanium, steel, stainless steel, aluminum, and Kevlar

<unknown url="https://app.notion.com/p/70ba29a59d9742989e2e0c84b1e38922#6c44159ab0104e00806f53a022369206" alt="drive" />

## Rubbers

Rubber materials are largely described as polymers, a long chain of molecules that results in them having high tear and tensile strength (Since the molecules are loosely connected, they can stretch). Due to their molecular nature, these materials are very elastic and resistant to friction, abrasion and extreme temperatures. These unique characteristics make them suitable for many industrial applications such as when making tires, “anti-vibration mounts, drive couplings, springs, bearings, rubber bands, and adhesives.” \[4\]

In a spacecraft, however, rubbers are used for “mechanical damping systems, seals and gaskets, electrical insulation, membranes, and bladders for fluids.” \[3\]

<p>
The following is a list of rubbers and their relevant properties that may be considered for the CubeSat. This list also discusses the limitations of each type of rubber along with its cost range as these are crucial factors that must be taken into account to evaluate its overall viability. 
</p>

<toggle>
Types of Rubber

<toggle>
Cho-Seal 1215

This is a “conductive silver-plated copper filler in silicone binder.” A type of elastomer that is able to withstand high levels of EMP-induced current (EMI Shielding). \[5\] Not only it provides EMI shielding but it can also provide an environmental seal as well. \[6\]
</toggle>

<toggle>
Eccoshield SV-R

This material is a “highly conductive silver filled sheet material based on silicone rubber.” \[7\]

<ul>
<li>
During RF and hermetic sealing, this could be used as a gasket material 
</li>
<li>
Can play a large role in current-carrying devices
</li>
</ul>
</toggle>

<toggle>
VHDS
</toggle>

<toggle>
Viton B910
</toggle>
</toggle>

<toggle>
Physical and Chemical Properties

<database url="https://app.notion.com/p/544e681f336540a5bc349973270898d9" data-source-url="collection://2ae9e121-b730-4dd1-ab78-0eca8287b95d" inline="true">
Physical and Chemical Properties of Rubber (From SpacematDB) \[3\] 
</database>
</toggle>

<toggle>
Specific Limitations

According to SpaceMatdb, it is important to understand that polysulphide rubbers are not fairly stable in space. It should also be noted that chlorinated rubbers do not cause a lot of outgassing. Also, silicons must not be used for low gas permeability. Rubbers that also contain plasticisers and fluids are also unstable in a vacuum. \[3\]
</toggle>

<toggle>
Cost of Rubber

<database url="https://app.notion.com/p/5aa779cfe86e4445abc19255539c23ef" data-source-url="collection://4b30fe0a-11b8-4056-bf67-5b51b4c852db" inline="true">
Rubber vs Cost Range \[3\]
</database>
</toggle>

## Adhesives

Adhesives can be used to secure structural elements of the spacecraft and provide reinforcement, or to secure otherwise loose components such as wires. Due to the wide range of applications and demands of adhesives, they exist in many forms, major groups of which will be explored in this section.<br />The majority of adhesives can be separated into two categories: films, or coatings. The former consists of tapes, while the latter consists of substances such as epoxies and liquid-form glues.<br />The following is a list of adhesives, along with their relevant properties for use in a CubeSat, which will be used to assess viabilities and provide recommendations in the conclusion. This list provides a general overview of materials that can be used for space purposes. Links to the manufacturer's data sheets for each material are also provided for additional data.

<toggle>
Tape/Film type

### Considerations: \[3\]

<ul>
<li>
Most polymer backings are sensitive to UV and their solar absorptivity increases rapidly under irradiation. The best choice for UV resistance is polyimide or fluorinated resins. <br />When the backing is metallized on the side of the incident light, optical properties are quite stable. 
</li>
<li>
Polyimide, silicone and PTFE tapes with suitable adhesives (silicone) are generally suited for higher temperatures. 
</li>
<li>
Low temperatures stiffen the adhesive and backing. Polyimide and Teflon based tapes can still be used as well as metal in such conditions.
</li>
<li>
Thermal cycling is in general not a problem since the pressure-sensitive adhesives are quite flexible except at extremely low temperatures.<br />Atomic oxygen in low orbit can attack polymer tapes. This may be a factor worth looking into, depending on the intended orbit level of the cubesat.
</li>
<li>
When applying tapes, it is important to avoid air bubbles as they can affect the adhesion in space. Tape can be perforated to allow for bubbles of air to escape in space, given the detriment to strength is evaluated and within an acceptable range.
</li>
</ul>

### Materials:

- <b>3M Tape No.5</b>
  <image source="notion-file-block://60c2c1c8-95d5-425c-8ad5-664629e98e30/7dd3cf2e-8b34-47ba-a173-3c5de05dd3cf?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

  <p>
  Material: polyester backing, acrylic adhesive <br />Temperature range: 0-130° C<br />Cost Range: Low<br />Purpose: "general purpose insulating electrical tape"<br />Insulating Resistance: >10\^6 MΩ<br />[Manufacturer Link ](https://www.3m.com/3M/en_US/p/d/b00034610/?preselect=3293190522+4294921767)
  </p>
- <b>3M Tape No.60</b>
  <image source="notion-file-block://1c4a810b-209a-49ab-8946-d78d1b04861a/044ad4f1-a9c6-4174-a32a-650f8eb5c0f1?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

  <p>
  Material: PTFE backing, rubber resin adhesive<br />Temperature range: 0-180° C<br />Purpose: "suitable for use on high temperature coils, wire harnesses and capacitors where high dielectric and breaking strength are required"<br />Insulating Resistance: >10\^12 MΩ<br />[Manufacturer Link ](https://www.3m.com/3M/en_US/p/dc/v000099275/)
  </p>
- <b>3M Tape No.425</b>
  <image source="notion-file-block://9de2fd26-9b36-496c-8cac-70162e9b9996/32747398-40b8-4966-bc85-fc727eab0069?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

  <p>
  Material: Aluminum foil backing, acrylic adhesive<br />Temperature Range: -54-149 °C<br />Cost Range: Low<br />Purpose: "ideal for harsh, long-term outdoor environments", "excellent heat and light reflection to help protect against high temperatures and UV degradation. The foil also serves as an excellent barrier against moisture, dust, flame, and certain chemicals as used in aircraft paint stripping", aerospace purposes<br />[Manufacturer Link](https://www.3mcanada.ca/3M/en_CA/p/dc/v000056936/)
  </p>
- <b>3M Tape No.850 Silver</b>
  <image source="notion-file-block://91be6b66-9782-445f-a40b-aedb7cc75c97/5f5a03aa-5202-40a3-b7c0-dad3415384e7?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

  <p>
  Material: Polyester backing, acrylic adhesive<br />Temperature Range: -51-71 °C<br />Cost Range: Low<br />Purpose: "generally used for splicing and web applications. The backing is a thin, high-strength polyester which is abrasion resistant to help reduce splice failures while resisting breakdowns during rough handling and web processing"<br />[Manufacturer Link](https://www.3mcanada.ca/3M/en_CA/p/dc/v000089231/)
  </p>
- <b>3M Tape Y 966</b>
  <image source="notion-file-block://f38e973b-88ba-4432-94c2-9e68b236e410/5c34fbbc-15be-48e9-995a-e56b88ea8554?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

  <p>
  Material: acrylic adhesive<br />Temperature Range: 40°C to +150°C.<br />Cost Range: Low<br />Purpose: Transfer tape (double sided), pressure sensitive adhesive, "ideal for high temperature attachment and can be used for applications including flexible printed circuit (FPC) attachment, and Aerospace bonding applications"<br />[Manufacturer Link](https://www.3m.com/3M/en_US/p/d/b40072018/)
  </p>
</toggle>

<toggle>
Coating type

### Considerations: \[3\]

- in current use are epoxies, phenolics, "modified" epoxies, acrylates, polyurethanes, silicones, polyimides and cyano-acrylates.
- Particle radiation at the level encountered in space is not harmful for adhesives, which are in any case protected by the items they are bonding. Only coatings on satellite surfaces experience exposure to radiation.
- High temperature degrades adhesives and promotes outgassing For long-term exposure polyimide can be used up to more than 300 ºC; the best epoxies are normally limited to 170 ºC. Silicone-type coatings and varnishes are recommended for high temperatures. For very high temperatures, “ladder-polymers”, such as polyimide or polybenzimide, are the only possible candidates.
- Low temperature stiffens adhesives and causes brittle bonds. Some polyurethane adhesives are still useful at very low temperatures (cryogenic).
- Thermal cycling leads to failure of the adhesive bond when the expansion coefficients of the adherents and adhesives are not matched and when the adhesive is not flexible enough to cope with the strain. Thick layers of rigid adhesives are prone to high stresses.

### Materials:

- <b>Scotchweld EC 2216</b>
  <image source="notion-file-block://7c553bda-e9c0-4193-a053-46b052b4f9be/278a6568-e1b5-4c68-9dbd-fac0abef73b7?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

  <p>
  Type: 2 part structural adhesive<br />Material: epoxy<br />Temperature range: -50 to 80 °C<br />Cost Range: Medium<br />Purpose: "flexible, two-part, room-temperature curing epoxy adhesive that provides high shear and peel strength, making this an ideal adhesive for the most demanding aerospace applications", can be used at cryogenic temperatures<br />[Manufacturer Link ](https://www.3mcanada.ca/3M/en_CA/p/d/b40066499/)
  </p>
- <b>Henkel</b> <b>Loctite 620</b>
  <image source="notion-file-block://81cbb7ff-13ea-45fa-af06-8c9cfcaed28d/ac6d7bb6-0389-4f53-8bed-6eb96794497a?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

  <p>
  Type: retaining compound<br />Material: Acrylic (methacrylate ester)<br />Temperature range: "up to 200°C"<br />Cost Range: Medium<br />Purpose: used to fill gaps between metal parts 0.2mm, "bonding of cylindrical fitting parts. The product cures when confined in the absence of air between close-fitting metal surfaces and prevents loosening and leakage due to shock and vibration."<br />[Manufacturer Link ](https://www.henkel-adhesives.com/ca/en/product/retaining-compounds/loctite_620.html)
  </p>
- <b>Nusil CV-2640<br /></b>Type: electrically-conductive RTV silicone for EMI and RF shielding<br />Material: Phenyl silicone<br />Temperature range: -115°C to 260°C.<br />Cost Range: High<br />Purpose: "For applications requiring low outgassing and minimal volatile condensables under extreme operating conditions to avoid condensation in sensitive devices" "Use for (RFI) and electromagnetic influence (EMI) shielding in electronic and space applications"<br />[Manufacturer Link ](https://www.avantorsciences.com/nusil/en/product/CV-2640/controlled-volatility-electrically-conductive-rtv-silicone)
- <b>Emerson & Cumming Eccobond “Solder” 56C<br /></b>Type: Electrically-conductive adhesive paste.<br />Material: Epoxy – Silver-loaded.<br />Temperature range: -60°C to 175°C.<br />Cost Range: High<br />Purpose: "used to make electrical connections where hot soldering is impractical and for locations and substrates which cannot be subjected to high temperature"<br />[Manufacturer Link ](https://www.spacematdb.com/spacemat/manudatasheets/ECCOBOND56C.pdf)
</toggle>

<h1 color="pink_bg">
Conclusion
</h1>

- Summary of insights in the body section
- Provides recommendations to the team on what can be done
- You can add decision matrices, final evaluations, and other things to validate your conclusion (if not already done in the body section)

---

<toggle>
<b>Adhesives</b>

Based on the "considerations" sections of the adhesives sections in the body, here are some recommended uses for the example materials listed above, based on their composition.

<database url="https://app.notion.com/p/61ada469c0f740358717e55104616383" data-source-url="collection://c87040ac-0325-4dfe-9a73-33d6eb0f662f" inline="true">
Adhesives+ Suggested usage
</database>

The research included on this paper is intended as a general overview of adhesive use for space applications. The examples of materials serve as a sample of adhesives commonly in use for space applications, and further materials can be researched if necessary.
</toggle>

<toggle>
<b>Steels</b>

Music Wire would make great springs due to high fatigue toughness, and high UTS makes it able to handle the stresses of being a spring and avoid deforming that happen to springs.\[3\]

AISI 440C would make great bearings and races due to excellent hardness and corrosion resistance.\[3\]

AISI 304 would make a good contender for the base structure due to weldability, machinability, mechanical properties, and non-magnetic. Though it is heavier than aluminum.  It would be a good contender for other structural components such as rocket motor casings.\[3\]

A 286 would make for a good fastener material due to good mechanical properties as well as already being proven as a viable fasterner candidate for space travel.\[3\]

<p />
</toggle>

<toggle>
<b>Rubbers</b>

After researching the properties of different types of rubber, some general notes could be discussed about rubber under space conditions.

<p>
In a space environment, when rubber experiences a vacuum, it could undergo outgassing. This happens when the chain of molecules starts to break off in a process called depolymerization in which the main branch divides into its monomers. \[3\] These released gases could then condense onto significant internal/external components of the CubeSat hindering it from possibly functioning further. To add on, outgassing would also cause severe contamination around the CubeSat which is also not environmentally viable. \[3\] Hence, when using rubber materials, it should be directly compared with its contamination to then calculate how much rubber is acceptable/reasonable without violating the competition requirements. 
</p>

<p />

One of the key factors that were discussed earlier was radiation. All materials must be able to withstand the radiation in space without the molecular structure collapsing. In the case of rubber, radiation directly impacts rubber “by hardening (cross-linking) it or by softening it to form a viscous material” \[3\]. In most cases, if the ionizing radiation is higher than a few Mrad, rubber is not at all viable. Some rubbers like polyurethanes and fluorinated rubbers “can go up to 10 Mrad”. \[3\] These are some limitations of rubber being used internally, however, using rubber externally could further worsen these problems as there would be added cosmic radiation and solar radiation (UV).

<p />

Furthermore, temperature also has several impacts on rubber. At low temperatures, the rubber becomes hard, rigid and could be crushed under stress. If at high temperatures, it could result in the material decomposing. Great rubber properties go “from -100c to low-temperature silicons to 300 c for short exposure of fluorinated rubbers”. \[3\] Boron-based rubbers could withstand 400 c.
</toggle>

<h1 color="purple_bg">
<span color="purple_bg">References</span>
</h1>

\[1\] [http://www.tsgc.utexas.edu/tadp/1996/reports/tech/material.html](http://www.tsgc.utexas.edu/tadp/1996/reports/tech/material.html)

\[2\] [https://outgassing.nasa.gov/](https://outgassing.nasa.gov/)

\[3\] [https://www.spacematdb.com/spacemat/](https://www.spacematdb.com/spacemat/)

\[4\] [https://www.thomasnet.com/articles/plastics-rubber/all-about-natural-rubber-properties-applications-and-uses/](https://www.thomasnet.com/articles/plastics-rubber/all-about-natural-rubber-properties-applications-and-uses/)

\[5\] [https://www.sealingdevices.com/cho-seal-1215](https://www.sealingdevices.com/cho-seal-1215)

\[6\] [https://www.forind.it/images/Schede\_prodotti/lastreconduttivemateriaprima.pdf](https://www.forind.it/images/Schede_prodotti/lastreconduttivemateriaprima.pdf)

\[7\] [https://www.rfglobalnet.com/doc/eccoshield-svr-conductive-silicone-rubber-she-0002](https://www.rfglobalnet.com/doc/eccoshield-svr-conductive-silicone-rubber-she-0002)

\[8\] Syed, Taqvi “Lecture 21 – Metal Alloys: Applications and Processing” 8 March 2021 University of Waterloo, Class Lecture

\[9\] [https://www.weerg.com/en/global/blog/what-are-the-four-types-of-steel](https://www.weerg.com/en/global/blog/what-are-the-four-types-of-steel)