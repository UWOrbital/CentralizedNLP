---
title: "Thermal Management Options"
notion_id: "c1cc38b850f54685abdbc6cbb5620694"
notion_url: "https://app.notion.com/p/uworbital/c1cc38b850f54685abdbc6cbb5620694"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Thermal Management Options.md"
---

<span color="orange">By: Edwin Giang and Matthew Ong</span>

<span color="orange">Date: March 6, 2022</span>

---

<table-of-contents color="gray" />

---

<h1 color="green_bg">
Introduction
</h1>

Due the extreme temperature range that CubeSats are subjected to, it is integral to the planning and design of the project that the CubeSat can regulate its thermal environment to be compliant to the operational ranges of internal electrical components as well as minimize thermal cycling. Thermal Management is the specialized field that manages heat transfer modes between CubeSat sub-components and monitors temperatures. In CubeSats, thermal management systems generally fall into one of two categories: <span color="blue">passive, or non-powered components and active, or powered components</span>. Systems under either category aims to improve the thermals of the CubeSat itself and its components by preventing overheating or undercooling during operation. In addition to managing thermal states, the Thermal Management system includes the <span color="green">monitoring of temperatures of sub-components with sensors as an important input peripheral</span>, particularly relating to batteries, to <span color="green">indicate when certain thermal systems need to be engaged</span>. Together, management and monitoring systems must ensure the CubeSat maintains temperatures that the electrical systems need to properly function under the extreme operating conditions.

<h1 color="red_bg">
Thermal Management 
</h1>

## Passive Systems

Passive Systems are non-powered solutions that help with the thermal management system of a CubeSat. These systems either leverage the limited modes of heat transfer (ie conduction and radiation) or use the thermal implications of reflectivity/absorptivity. Generally, passive systems are either electrical or additive in design in that they are added to the system after major system planning to mitigate or control thermals:

<toggle color="gray_bg">
Paint, Coating and Thermal Tape selection can help alter solar absorptivity and infrared emissivity of a surface to suit needs

→ Matte black “has a high solar absorptivity and high IR emissivity” to absorb most of the solar heating incident upon the craft, and emit a high degree of spacecraft heat relative to other solutions

→ Matte white “has a low solar absorptivity and high IR emissivity” to absorb less of solar heating and emit more of the craft’s heat

→ Second-surface silver Fluorinated Ethylene Propylene tape offers low absorptivity and high emissivity at the cost of special handling with tapes

→ MIST used first surface mirrors with a metallic coating and a fluorinated ethylene propylene substrate, in that order, for low solar absorptivity and low emissivity

<image source="notion-file-block://8349eb6e-5483-41e2-b640-36fb00da5101/76d58830-ba25-4e80-a647-32a78758fa77?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2022-03-06_at_1.12.41_AM.png">
First Surface Mirrors (Metal First)
</image>

→ MIST used second surface mirrors with a fluorinated ethylene propylene substrate for high emissivity and metallic coating  for low absorptivity

<image source="notion-file-block://bc2970f6-c775-4832-a9a7-d5de1454d4f2/dc423168-e389-4389-8cbf-8024b3b00afa?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2022-03-06_at_1.12.44_AM.png">
Second Surface Mirrors (Metal Second)
</image>
</toggle>

<toggle color="brown_bg">
Thermal Straps selection can best help with offering a low resistance path for conduction from source to sink

→ Often used to directly couple high dissipating electrical components (source) to a chassis wall or other radiator surface (sink) to provide a path conductive heat dissipation

<image source="notion-file-block://c1aedf96-37cb-470a-a664-0420387f4f43/98b3c4ee-b197-4284-835b-a958286f3c94?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png">
Common thermal strap materials and associated thermal properties
</image>
</toggle>

<toggle color="orange_bg">
Insulation offers thermal radiation protection and prevent radiative heat dissapation 

<p>
→Multi-layer Insulation is most common in aerospace and uses multiple thin layers of low IR emisitivty materials and a durable outer layer

→ The low IR emissivity layers are either made with holes or alternated with thin netting to limit conductive heat transfer

→ Compression can cause the low IR emissivity layers to couple for conduction and reduce the insulation effectiveness
</p>

→ Multi-layer Insulation solutions “generally does not perform as well on small spacecraft”
</toggle>

<toggle color="yellow_bg">
Sunshields reduces incident solar flux

<p>
→ Are often deployable and made of reflective material 
</p>

→ Sierra Lobo used a deployable sunshield as a thermal control solution

<image source="notion-file-block://ab155dda-3bf7-4a46-ac3f-28025745198e/c24472be-eff5-4400-8b9e-8eb8a68e827e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png">
Deployed (left) and stowed (right) sunshield
</image>
</toggle>

<toggle color="green_bg">
Thermal Louvers regulate how much heat can be dissipated by exposing and covering certain parts of the surface

→ Louvers are thermally activated shutters that, when opened or closed, change the average IR emissivity of the overall surface. This limits or increases emissivity

→ Active louvers are common, but NASA GSFC “developed a passive thermal louver that uses bimetallic springs to control the position of the flaps,” that expand or contract with temperature changes around the specific thermal needs. A temperature rise can expand the springs to open the louvers that changes emissivity properties and a temperature drop will revert back to the original thermal properties
</toggle>

<toggle color="blue_bg">
Heat Pipes can best help with directing heat transfer through a certain path

→ Comprised of a metal pipe containing pressurized liquid and a porous wick that induces capillary reaction of the condensed liquid

<p>
→ The hot end vapourizes the liquid into gas that moves to the cooler end to condense, which the wick brings back to the hot end 
</p>

<image source="notion-file-block://b3348bcc-1b90-4b0d-8231-5644950690e7/a95ad34f-1551-4102-a407-56a3fdb88ec1?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png">
Schematic of a heat pipe \[[3](https://www.researchgate.net/profile/Chandrakishor-Ladekar/publication/338237018/figure/fig1/AS:841921387847680@1577741109416/Schematic-of-operation-of-Heat-pipe-4.jpg)\]
</image>

→ More complicated active heat pipes can be used
</toggle>

<toggle color="purple_bg">
Thermal Switches controls temperatures of heat producing components by controlling the path of heat flow

→ Typically connects a heat producing component to a low temperature sink or insulation

→ The switch changes a heat conduction path between either a strong thermal coupling or weak thermal coupling to better control the temperature of the electrical component

→ Different from themostats since the switch modulates thermal coupling whereas a thermostat modulates heater circuits
</toggle>

<toggle color="pink_bg">
Thermal Interface Materials increase conductivity between two materials

<p>
→ Thermal Interfaces, from mounting to inserts, can isolate or couple components for conduction 
</p>

→ Reduced conduction by mounting a component through multiple layers of material with low thermal conductivity

→ Increased conduction by mounting with more metal fasteners or by mounting with thermal interfaces
</toggle>

<toggle color="red_bg">
Phase Change Materials can store excess heat

→ Attached to the housing is a heat source such that the phase change material absorbs the energy by changing states. The stored energy is then released back to the heat source when its temperature drops by reverting to the original state

→ The phase changing material generally has low thermal conductivity and the housing (typically metal) has high thermal conductivity as to conduct heat into the material

→ Challenging for CubeSats due to extra mass and space, along with the complexity of transporting liquids
</toggle>

<toggle>
Deployable Radiators (NOT RECOMMENDED)

According to NASA, a radiatior is “dedicated surface for dissipating excess heat via radiative heat transfer and has a high IR emissivity and low solar absorptivity” \[1\]. In a CubeSat, it is deployed when excess heat is desired to be dissipated away from the system through radiative heat transfer. Due to spatial limitations, this control method may not be suitable for CubeSats, but technological innovation from Thermal Management Technologies may soon allow for its introduction to small spacecrafts \[1\].
</toggle>

<p />

Beyond electrical or additive design, structural and spatial design can also be considered a passive system.

- Material Selection of a low/high thermal conductivity to affect rate of conduction
- Spacecraft Orientation can be changed to help balance or maintain temperatures
- Circuit Board Design can implement copper layers or be mounted with more fasteners to increase conductivity away from components

## Active Systems

Active systems are powered solutions that help with thermal management. These systems offer more reliability and impact in adding or removing heat in a CubeSat at the cost of  a power draw compared to passive alternatives. Active system components also add complexity to the system (both mechanically and electrically), but in essence operate in the same fashion as passive systems.

<toggle color="gray_bg">
Heaters add heat to components under low temperature conditions

→ Heaters are typically used in cold environments to maintain battery temperature, which is usually the component with the narrowest temperature limits, and are controlled by a thermostat or temperature sensor.

<p color="red">
Note: Minco battery heaters are expected to be used by EPS team
</p>
</toggle>

<toggle color="brown_bg">
Cryocoolers remove heat from componenets under high temperature conditions

→ Cryocoolers are designed to cool components at “around 100K and below,” which “improves the dynamic range and extends the wavelength coverage” \[1\].

→ Cryocoolers are also associated “with longer instrument lifetimes, low vibration, high thermodynamic efficiency, low mass, and supply cooling temperatures less than 50K” \[1\]

<image source="notion-file-block://9a2f4255-86a0-426a-a969-c30064c6d877/f06a8967-c092-4d92-ad4d-2ee01ced4c4a?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png">
Cryocooler schematics from different companies
</image>
</toggle>

<toggle color="yellow_bg">
Other devices

- Thermoelectric coolers
- Fluid loops
- Active thermal architecture
</toggle>

## Monitoring Devices

<toggle color="red_bg">
Thermistor

By definition, a thermistor is a sensitive resistor affected by thermal conditions that exhibits predictable changes in electrical resistances under temperature changes \[4\].

<p />

<p>
→ IRIS implemented thermistors in their design in mechanical interfaces with electrical components. Thermistors were integrated in part mount and board mount designs \[5\]

→ Part mount places thermistors on the back plate of electrical components and are attached with Stycast 2850 thermal epoxy; the main function depends on the electrical component, but for IRIS it was a requirement of the payload

→ Board mount solders thermistors onto the boards with Stycast 2850 thermal epoxy used only if electrical conductance needs to be increase; the  main function of these thermistors is the control the power usage of electrical components (eg on battery saddles) or for testing (eg on solar panels)
</p>
</toggle>

<toggle color="green_bg">
Thermostat

<p>
A thermostat is used to monitor temperatures. In CubeSats, they are placed strategically in locations that have sensitive operational ranges, such as batteries. 
</p>

→ IRIS used thermostats on their battery modules only, but used a total of three: one thermostat is used “to control redundant heater in low power modes,” and is placed on the module; a primary thermostat is mounted on the bottom of the module; and a redundant thermostat is mounted directly on the module.

<p />

The underlying function is to control the power usage of the battery heaters to continually maintain battery temperatures

<image source="notion-file-block://7b424135-be08-47a2-8b3d-56023274783c/de4efa33-2ecd-4398-b595-4285d566883c?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

### Pros and cons of thermistors vs. thermostats

<b>Thermistors </b>

<table header-row="true">
<colgroup>
<col width="534" />
<col width="534" />
</colgroup>
<tr>
<td>
<b>Pros</b>
</td>
<td>
<b>Cons</b>
</td>
</tr>
<tr>
<td>
Small size \[1, 2\]
</td>
<td>
May be affected by self heating errors due to applied current. \[2\]
</td>
</tr>
<tr>
<td>
Low cost \[1, 2\]
</td>
<td>
Temperature measurements are nonlinear, especially at higher temperatures (i.e. >100 ℃) and could be difficult to work with. \[2\]
</td>
</tr>
<tr>
<td>
Higher temperature sensitivity (+/ .2 °C if within 0-70°C) relative to other sensors \[2, 3\]
</td>
<td>
There have been various cases of external satellite thermistor failures such as welding failure due to frequent thermal expansion and contraction. \[4\]
</td>
</tr>
<tr>
<td></td>
<td>
Operation range around -55°C - 90°C \[3\]
</td>
</tr>
</table>

[https://www.variohm.com/news-media/technical-blog-archive/the-advantages-of-thermistors](https://www.variohm.com/news-media/technical-blog-archive/the-advantages-of-thermistors) \[1\]

[http://www.electricalterminology.com/advantages-and-disadvantages-of-thermistor/](http://www.electricalterminology.com/advantages-and-disadvantages-of-thermistor/) \[2\]

[https://www.te.com/usa-en/product-CAT-NTC0069.datasheet.pdf](https://www.te.com/usa-en/product-CAT-NTC0069.datasheet.pdf) \[3\]

[https://iopscience.iop.org/article/10.1088/1757-899X/608/1/012036/pdf](https://iopscience.iop.org/article/10.1088/1757-899X/608/1/012036/pdf) \[4\]

<b>Thermostats </b>

<table header-row="true">
<colgroup>
<col width="534" />
<col width="534" />
</colgroup>
<tr>
<td>
Pros
</td>
<td>
<b>Cons</b>
</td>
</tr>
<tr>
<td>
Higher operation range (ex. -51 °C to 162.8 °C). \[1\]
</td>
<td>
Appears to be more sizeable than a thermistor
</td>
</tr>
<tr>
<td>
Able to withstand harsh conditions and vibrations (ex. 20G acceleration and 50G vibration). \[2\]
</td>
<td></td>
</tr>
</table>

[https://sps.honeywell.com/ca/en/products/advanced-sensing-technologies/industrial-sensing/industrial-sensors/temperature-sensors/thermostats/3200-series](https://sps.honeywell.com/ca/en/products/advanced-sensing-technologies/industrial-sensing/industrial-sensors/temperature-sensors/thermostats/3200-series) \[1\]

[https://prod-edam.honeywell.com/content/dam/honeywell-edam/sps/siot/en-ca/products/sensors/temperature-sensors/precision-high-reliability-thermostats/documents/3200-series/sps-ast-3200-series-thermostats-satellite-applications-009045.pdf](https://prod-edam.honeywell.com/content/dam/honeywell-edam/sps/siot/en-ca/products/sensors/temperature-sensors/precision-high-reliability-thermostats/documents/3200-series/sps-ast-3200-series-thermostats-satellite-applications-009045.pdf) \[2\]

Additional resources:

[https://prod-edam.honeywell.com/content/dam/honeywell-edam/sps/siot/en-ca/products/sensors/humidity-with-temperature-sensors/common/documents/sps-siot-precision-high-reliability-thermostats-datasheet-009048-3-en-ciid-49658.pdf?download=false](https://prod-edam.honeywell.com/content/dam/honeywell-edam/sps/siot/en-ca/products/sensors/humidity-with-temperature-sensors/common/documents/sps-siot-precision-high-reliability-thermostats-datasheet-009048-3-en-ciid-49658.pdf?download=false) (pages 24-25)

### Existing designs

- UTexas designed a CubeSat with an LM 135 thermistor, which had a detection range of -55 to 150℃ with an accuracy of +/-1℃. Several thermistors were placed inside the CubeSat to monitor the status of different components, as well as one placed outside to measure ambient atmospheric temperature \[1\].
- Thermistors were recommended by a research paper published on the IRJET, as they are “cheap and effective” \[2\].
- The OSIRIS satellite also implemented thermistors \[3\].

<b>References</b>

<p>
\[1\] [http://www.ae.utexas.edu/courses/ase463q/design\_pages/spring03/cubesat/web/Paper Sections/3.0 Payload Sensors Subsystems.pdf](http://www.ae.utexas.edu/courses/ase463q/design_pages/spring03/cubesat/web/Paper%20Sections/3.0%20Payload%20Sensors%20Subsystems.pdf) 
</p>

\[2\] Thermal Control Subsystem (pdf linked below)

<file source="notion-file-block://c8ce504d-9ef5-480c-8b30-9a2a64c333c8/2babdc58-cffe-454a-8c1d-4efe2bec5ca4?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Thermal_Control_Subsystem_for_Cubesat_in_LEO.pdf" />

\[3\] OSIRIS thermal analysis (pdf linked below).

<file source="notion-file-block://32a25aa6-7598-4774-893e-9adc1a6b8e21/213b0ac6-ad8c-4b31-8d81-a13f03f796f8?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=OSIRIS_thermal_analysis.pdf" />

<h1 color="purple_bg">
References
</h1>

\[1\] [https://www.nasa.gov/smallsat-institute/sst-soa/thermal-control](https://www.nasa.gov/smallsat-institute/sst-soa/thermal-control)

\[2\] [http://www.diva-portal.org/smash/get/diva2:1071655/FULLTEXT02](http://www.diva-portal.org/smash/get/diva2:1071655/FULLTEXT02)

\[3\] [https://www.researchgate.net/profile/Chandrakishor-Ladekar/publication/338237018/figure/fig1/AS:841921387847680@1577741109416/Schematic-of-operation-of-Heat-pipe-4.jpg](https://www.researchgate.net/profile/Chandrakishor-Ladekar/publication/338237018/figure/fig1/AS:841921387847680@1577741109416/Schematic-of-operation-of-Heat-pipe-4.jpg)

\[4\] [https://www.littelfuse.com/technical-resources/technical-centers/temperature-sensors/thermistor-info/what-is-a-thermistor.aspx](https://www.littelfuse.com/technical-resources/technical-centers/temperature-sensors/thermistor-info/what-is-a-thermistor.aspx)

\[5\] [https://sites.google.com/site/manitobasat1/subsystems/thermal/thermal-icd?authuser=0](https://sites.google.com/site/manitobasat1/subsystems/thermal/thermal-icd?authuser=0)