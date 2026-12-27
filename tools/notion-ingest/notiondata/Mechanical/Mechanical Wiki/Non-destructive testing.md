---
title: "Non-destructive testing"
notion_id: "8d5369d1252649c38e0b341567e7c54d"
notion_url: "https://app.notion.com/p/uworbital/8d5369d1252649c38e0b341567e7c54d"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Non-destructive testing.md"
---

<span color="orange">By: Matthew Ong</span>

<span color="orange">Date: October 10, 2021</span>

<callout icon="❗" color="gray_bg">
More non-destructive methods will be added depending on the scopes of needed test as well as how critical the tests will be in integration that is not afforded by current methods. \*\* denote useable methods and \* denote mandatory methods per the competition regulations
</callout>

---

<table-of-contents color="gray" />

---

<h1 color="blue_bg">
Executive Summary
</h1>

With physical products, testing is an important quality assessment to determine if it meets design specifications and will not cause damage or harm to the surroundings when under load. However, testing that involves the destruction of the part — such as tensile tests, collision tests and hardness tests — is often unviable for large structures, devices in use, or structures that are limited in quantity. Non-destructive testing aims to allow for various structures to be tested for certain parameters without putting the device into service or at risk or sacrificing testing quality, while preserving the object and lowering costs \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]. Beyond visual testing, infrared, liquid penetrant, vibrational and leak testing are examples that allows for the analysis of the part without sacrificing the part. This report aims to detail usable non-destructive testing as it pertains to the CubeSat chassis, what is required to adequately perform such tests and what can be extrapolated with the testing data.

<h1 color="orange_bg">
Non-destructive Testing Methods
</h1>

<h3 color="red">
\*\*Infrared/Thermal Testing (IT)
</h3>

<p>
This testing method is used to measure surface temperatures based on the emission of infrared (IR) radiation during heat conduction either to or from that object. Since every object with a temperature above absolute zero emits EM radiation with varying frequencies \[[2](https://lco.global/spacebook/light/black-body-radiation/)\], this testing can be applied in various scenarios. However, it is common to use a heat excitation source to control thermal conditions \[[3](https://www.sciencedirect.com/science/article/abs/pii/S1350449518307084?via%3Dihub)\]. From the thermal map, material properties and processes can be derived to assess specific parameters beyond how heat is managed by an object. 
</p>

<image source="notion-file-block://51846cbd-af7a-4f64-a85a-7a07189ace42/4897ba9b-cdda-4823-ba0c-0e2993e7ede2?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Electrical-Infrared-Thermography.jpg">
Figure 1.0: Thermal imaging of an electric switchboard \[2\]
</image>

<p />

For example, thermal testing can be used to detect corrosion damage. Since thermal conductivity is dependent on the thickness of material ($Q = KA(T_1-T_2)/Δx$), a plate with non-uniform thickness due to corrosion, will conduct more heat under a heat source. Therefore, the corroded sections, which will have a smaller material thickness, can be visualized as hot spots under this testing method (Figure 2.0). For quantitative data, certain numerical algorithms are needed.

<image source="notion-file-block://44526cb3-d9c1-4873-9944-bbd0a6d4d2c3/aa07b6a9-6d08-49b2-a39c-40d9a6720b66?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=1-s2.0-S1350449518307084-gr7.jpg">
Figure 2.0: Schematic of the correlation in heat response to part thickness \[[3](https://www.sciencedirect.com/science/article/abs/pii/S1350449518307084?via%3Dihub)\]
</image>

Beyond corrosion damage, this type of testing can be used to detect delaminations, disbonds, voids and inclusions \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]. In addition, under electrical loads, this testing method can determine if adequate heat management is present in the structure. This testing method requires the camera to have direct line of sight of the object of interest. This means that surrounding heat panels, heat sinks or other thermal conductive materials outside of what is being tested will need to be removed if possible \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]. Thermal testing is recommended to <span color="blue">testing direct thermal properties (heat flow from external and internal sources), as well as corrosion inspection of surfaces difficult to observe</span>; more research will need to be done if quantitative data is to be used. In terms of costs, thermal imaging will require a (1) dedicated thermal camera and (2) a heat excitation source. Thermal cameras can <span color="blue">range from 270 CAD to 800 CAD</span> \[[4](https://www.digitalcameraworld.com/buying-guides/best-thermal-imaging-camera)\] depending on brand type and if it is a dedicated camera. In addition, a heat excitation source can be simple as a direct spotlight.

<h3 color="green">
\*\*Leak Testing (LT)
</h3>

<p>
This method is primarily used to <span color="blue">detect leaks from a gas-pressurized or liquid-pressurized system</span>. Structurally, it can be extended to determine if there are any cracks or porous materials present in an object. This testing method uses pressure and a variety of indicators to visualize leaks. A bubble leak test, a relatively cheap leak testing technique, requires the object to be immersed in a liquid, or be sprayed with a soapy solution and pressurized \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\] in addition to the reference volume being pressurized for a pressure gradient wherein the fluid flows from positive/high to negative (atmospheric) pressure \[[5](https://www.tqc.co.uk/our-services/leak-testing/useful-information/leak-testing-basic-principles/)\]. If a steady stream of air bubbles are being emitted from the pressurized object, there is evidence of a leak. The <span color="blue">bubble leak method does not require any extensive costs beyond a pressurized tank or a vacuum box</span>. 
</p>

<columns>
<column ratio="62.5">
<video source="https://youtu.be/isK9m08YJHU" />
</column>
<column ratio="37.5">
<image source="notion-file-block://2f86976e-7765-47aa-8676-17125b18f7f3/df5a04b3-a215-49ca-a383-e733cf372af9?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=fig15.jpg">
Figure 3.0: Schematic of a bubble leak test \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]
</image>
</column>
</columns>

<h3 color="pink">
\*\*Liquid Penetrant Testing (PT)
</h3>

<columns>
<column ratio="68.75">
<p>
This method relies on the principle of low viscosity liquids penetrating into surface defects that will be trapped when excess penetrant is removed; the penetrant will remain in the fissures, leaving a marker for defects visible under different conditions, such as ambient light or fluorescent light \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]. This method can be safely done on magnetic and non-magnetic materials, but not porous materials \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]. 
</p>

<p />

For this method to work properly, the surface must be clean and void of any foreign objects that might interfere with the process. In addition, the penetrant must be left on the surface for an adequate time depending on the penetrant fluid, but generally takes 5 to 30 minutes \[[6](https://www.nde-ed.org/NDETechniques/PenetrantTest/MethodsTech/application.xhtml)\]. During the cleaning process, the operator must not remove fluids that have entered defects. During the developing process, a light coating of developer — which highlights the surface defects and makes it easier to view \[[7](https://www.nationalboard.org/index.aspx?pageID=164&ID=374)\] — must also be allowed to sit for an adequate time until penetrant is visible; developers are typically "fine-grained, white talcum-like powders" that give colour contrast under certain light conditions \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]. Additional measures, if applicable, are to use lint-free wipes and gloves.

Common types of penetrants are solvent removable penetrants, water-washable penetrants, and post-emulsifiable penetrants \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]. The main differences across the different types of penetrants are in how excess liquid is removed and the processes during cleaning. Though there are no clear recommendations for the type of penetrant to be used, common penetrants are generally <span color="blue">solvent removable since they are low cost (less than \$50) and very versatile</span> \[[7](https://www.nationalboard.org/index.aspx?pageID=164&ID=374)\]. It is recommended that this <span color="blue">process be the default testing method for surface defects, as it does not require extensive equipment or training</span>.
</column>
<column ratio="31.25">
<image source="notion-file-block://a6852193-3c4e-42db-a4d4-248dec8b448e/de587a6c-01f4-4669-98c3-8f792dedd74f?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=fig7.jpg">
Figure 4.0: Processes of a liquid penetrant test \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]
</image>
</column>
</columns>

<video source="https://www.youtube.com/watch?v=QpU5JyhNVgQ" />

<h3 color="brown">
\*Vibrational Testing (VA)
</h3>

This method of testing requires different precise sensors in order to monitor or detect vibrational signatures, by shaking the part at particular frequencies, of a part to determine the condition of the device under test (DUT). For the CSDC, it is mandated that all structures pass a vibration test in order to qualify \[[8](https://www.csdcms.ca/documents/CubeSat_DC/CSDC_DIETR_6a.pdf)\]. As such, it is imperative that simulations must be conducted that adheres to the principles of the vibration test specifications. This method of testing relies on displacement, velocity and acceleration sensors \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]:

<columns>
<column ratio="33.33">
Displacement sensors use eddy currents to detect x-y motion based on their location \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]
</column>
<column ratio="33.33">
Velocity sensors uses a spring-mounted magnet within a coil of wire. When the magnet moves, it produces an induced current that reflects velocity \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]
</column>
<column ratio="33.33">
Acceleration sensors (accelerometers) typically use a piezoelectric crystal that, when vibrates, generates low voltage current which is analyzed as acceleration \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]. Accelerometers are typically placed located as far as possible from the cubesat<i><b> </b></i>center of mass where the rotation axis passes \[[A](https://www.spiedigitallibrary.org/conference-proceedings-of-spie/10563/105633F/The-use-of-a-cubesat-to-validate-technological-bricks-in/10.1117/12.2304223.full?SSO=1)\]
</column>
</columns>

The frequency of vibrations (how many peaks the DUT will face over a given period) in Hertz and the amplitude (maximum amount of vibrational force exerted from its equilibrium position) in Hz \[[9](https://nts.com/services/testing/dynamics/vibration/)\] must be controlled for the test. For the method to be accurate to real life conditions, random motion must be applied (non-uniform vibration) to determine the condition of the structure. Both can be achieved with a shaker, a mechanical device that shakes the DUT. This method is a good way to determine of the CubeSat can withstand the random vibration specification profile in Figure 5.0, requiring the<span color="blue"> CubeSat to withstand accelerations (power spectral density) of up to 0.1g\^2/Hz in 10Hz - 2000Hz conditions in each axis </span>\[[8](https://www.csdcms.ca/documents/CubeSat_DC/CSDC_DIETR_6a.pdf)\]\*.

<image source="notion-file-block://b52db12b-9e52-44f2-903d-ab9fcc4576ff/76167b4d-2746-4290-aead-3d3e9e78d196?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screen_Shot_2021-10-10_at_1.51.46_AM.png">
Figure 5.0: CSDC-specified Random Vibration profile \[8\]
</image>

\*<i>PSD is the magnitude of the mean-square value of the analyzed signal (in this case from the accelerometers in g\^2) that is a function of frequency and is normalized to the Hertz scale \[</i>[<i>10</i>](https://vru.vibrationresearch.com/lesson/what-is-the-psd/)<i>\]</i>

### Other Testing Methods

- Acoustic Emission testing (AE) \[[11](https://www.nasa.gov/centers/johnson/pdf/584729main_Wings-ch4c-pgs200-225.pdf)\] used for bond strength
- Ultrasonic testing (UT) \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\] used to predict strength
- Radiographic testing (RT) \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\] used to predict discontinuities
- Magnetic Particle testing (MT) \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]
- Electromagnetic testing (ET) \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]
- Magnetic Flux Leakage (MFL) \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]
- Guided Wave (GW) \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]
- Neutron Radiographic Testing (NR) \[[1](https://www.asnt.org/MajorSiteSections/About/Introduction_to_Nondestructive_Testing.aspx)\]

<h1 color="pink_bg">
Conclusion
</h1>

Infrared testing (IR), Leak testing (LT), and Liquid Penetrant testing (PT) are three low-cost non-destructive testing that can be performed during the development of the FlatSat and CubeSat. While there are more methods of testing, such as vibrational and acoustic emissions, these methods often require specialized instruments in a lab environment. With IR, thermal properties as well as corrosion damage can be qualitatively analyzed; LT provides an insight into leaking, porous surfaces and cracks; PT provides an easy way to visualize surface defects, and vibrational can determine the strcutural integrity of the CubeSat under certain vibrational loads. <span color="green">IR and PT are recommended to be the main methods of non-destructive testing to assess thermal and structrual parameters.</span>