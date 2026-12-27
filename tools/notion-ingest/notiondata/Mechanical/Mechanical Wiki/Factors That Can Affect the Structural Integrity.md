---
title: "Factors That Can Affect the Structural Integrity"
notion_id: "db33674c37cb4a319a41d1d7c1e7fd17"
notion_url: "https://app.notion.com/p/uworbital/db33674c37cb4a319a41d1d7c1e7fd17"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Factors That Can Affect the Structural Integrity.md"
---

<span color="orange">By: Charlie Bell</span>

<span color="orange">Date: September 12th, 2021</span>

<callout icon="❗" color="gray_bg">
A broad overview of potential risks of long-duration flight of the CubeSat, specific data is available in reports but I do not currently understand all of the math involved. Note there may be more effects not listed, such as the interference of electronics and the magnetometer but these are less of a concern to the structure and more a concern to those involved with electronics to compensate.
</callout>

---

<table-of-contents color="gray" />

---

<h1 color="blue_bg">
Executive Summary
</h1>

- This report is an overview of some known effects of long-duration space flight on CubeSats, allowing us to be diligent in preventing any from compromising the mission.

<h1 color="green_bg">
Introduction
</h1>

- Some effects found include Atomic Oxygen, impacts of exposure of radiation on electronics, impacts of radiation exposure on the structure, thermal changes, and outgassing.

<h1 color="orange_bg">
Body
</h1>

# Radiation Exposure:

There are 3 types of radiation that may affect a CubeSat in LEO. Those are solar radiation, cosmic radiation and radiation belts(1). Solar radiation consists of solar winds, solar flares, and Coronal Mass Ejections. Solar winds are the safest of these with low energy particles at lower speeds, whereas solar flares contain high energy particles that travel near light speed. CME’s are slower but contain higher energy as well (coronal material).

Only very high-energy cosmic rays make it past the heliosphere, and the higher the energy the less likely it will occur.

The radiation belts converge and cause higher radiation in some areas, including the SAA (South Atlantic Anomaly), a radiation danger zone.

<p>
Consistent exposure slowly leads satellites to break. 
</p>

## Concerns:

<b>Total Ionizing Dose</b> is a concern for non-conducting surfaces as conductive/semi-conductive surfaces do not build up charges(they dissipate). Insulators are quickly affected by this type of radiation.

<b>Displacement Damage</b> (DD) occurs when ions hit atomic structures and displace them from their typical crystals. This impacts the performance of the semiconductor, and over time these effects build up to cause visible issues.

Ions striking satellites can reach electronics and cause situations such as Single Event Transient or Single Even Upsets, possibly changing the memory or impacting output. Basically, particles can cause a lot of system malfunctions in the electronics if not detected and dealt with.

Unfortunately, shielding is not really an option for small CubeSats, but some solutions such as redundancy in memory are highly effective.

Configuration can also help (similar to redundancy) such as larger components that are not as affected by the ions. Also, many space-grade electronics come with systems to watch for errors and compensate, or to reset when an error occurs.

Testing (by dosing CubeSats with radiation and observing the effects) is one way of confirming how a satellite will respond in space.

# Atomic Oxygen

Formed by radiation splitting oxygen atoms that are unable to recombine in the high atmosphere. Spacecraft hit these particles at high speeds causing erosion of materials.

Most metals (including Aluminum) show very little reaction to these particles and thus are generally safe. Organic materials are what tend to show larger damage from AO.

It is important to consider how materials react to atomic oxygen in the atmosphere before being used.

# Thermals

Uneven heating of satellites can cause imprecision on measurement devices, although the degree of inaccuracy is tiny compared to the goals of the selfie stick requirements. Still, heat dissipation is important as there is no atmosphere and thus radiation is the only method of heat dissipation. According to NASA ‘Multi-Layer Insulation (MLI), thermal coatings/surface finishes, heat pipes, sunshades, thermal straps and louvers are some examples of passive methods to achieve thermal control’ that should be considered.

# Outgassing

Outgassing is another environmental impact that should be considered. Sublimated materials in a vacuum can make their way into sensitive areas of the CubeSat, and thus low-outgassing materials and/or thermal vacuum bakeout should be performed.

<h1 color="pink_bg">
Conclusion
</h1>

<p>
Although there are a lot of concerns with long-duration space exposure, most materials and electronics are highly resilient to such effects. This does not mean they can be ignored though, and must at least be kept in mind when deciding on which materials to use on the CubeSat. 
</p>

<h1 color="purple_bg">
<span color="purple_bg">References</span>
</h1>

- [https://hackaday.com/2018/03/12/lost-in-space-how-materials-degrade-in-space/](https://hackaday.com/2018/03/12/lost-in-space-how-materials-degrade-in-space/)
- [https://www.nasa.gov/sites/default/files/atoms/files/nasa\_csli\_cubesat\_101\_508.pdf](https://www.nasa.gov/sites/default/files/atoms/files/nasa_csli_cubesat_101_508.pdf)
- [https://www.esa.int/Education/CubeSats\_-\_Fly\_Your\_Satellite/Students\_CubeSat\_undergoes\_intense\_radiation\_tests](https://www.esa.int/Education/CubeSats_-_Fly_Your_Satellite/Students_CubeSat_undergoes_intense_radiation_tests)

<p />