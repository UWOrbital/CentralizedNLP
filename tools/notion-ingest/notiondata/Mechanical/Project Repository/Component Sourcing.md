---
title: "Component Sourcing"
notion_id: "afeb696b032540f1bf7ef6fd766619e3"
notion_url: "https://app.notion.com/p/uworbital/afeb696b032540f1bf7ef6fd766619e3"
section: "Mechanical"
path: "Mechanical/Project Repository/Component Sourcing.md"
---

## Vacuum pump

<p>
<u>Specifications:</u> 
</p>

- Capable of at least 0.1 MPa vacuum
- Can achieve vacuum within 20 minutes
- \~\$3000?

<u>Research:</u>

Probably oil free, as it is cleaner and can save maintenance costs from oil replacement. However, its parts need to be cleaned regularly? Oil vacuum pumps have the advantage in that they tend to be more durable as the oil lubricates moving parts ([Source](https://unicrown-tw.com/en/oilless-vacuum-pump-vs-oil/)). For our purposes this shouldn’t be a huge factor as it seems that failure may occur after months of presumably consistent use, although oil vacuum pumps may be more powerful than oil free ones? ([Source](https://jvrinc.com/dry-vs-oil-pumps))

Most options available on Amazon seem to be able to achieve around 5Pa (like [this one](https://www.amazon.ca/Single-Stage-Rotary-Economy-Conditioner-Refrigerant/dp/B012CFTYX4/ref=sr_1_16?crid=1AJZ19EUAAHM7&dib=eyJ2IjoiMSJ9.Ar3EvK_blxLHRPx7msn2YYpI2HX256r96KwgFm3Ks-V3N3oVm8Chp_m5dBtNvXu8itE6scK4_ZojlU0-jh0JRDvK1VO28fGOaezLFK8KF5jpiRNu8BjAMaC3ALoLQfaq93jlx2IWaEUMTHNuYEbPPnTl1yHGukm59KmQBRpsk7EblFSts9CtF1nQ7E8mBZZ-AAQNdzlSMfG-lgDGOWn1ClP27yp9AAbxY_AlsyNeyGdOACE6D-edPIj0GtArmNZeR25TfjASBOPkEylb_gmGU9WGyrKwFCvu6zuM40NkCtA.CTERwq2-SLA1a0PmbYBTKojSk3G-JwVWUNa1KkGvdjE&dib_tag=se&keywords=vacuum%2Bpump&qid=1717618621&sprefix=vacuum%2Bpump%2Caps%2C99&sr=8-16&th=1)). Other websites also seem to offer around [the same](https://ledab.ca/vacuum-pumps/), albiet with slight price differences.

<u>Final selection:</u>

[McMaster-Carr](https://www.mcmaster.com/products/vacuum-pumps/electric-vacuum-pumps-6/)

<b>Vendor: </b>McMaster Carr

<b>Price: </b> \~\$750 - \$1350

<b>Ultimate vacuum:</b> 1.5e-2 Torr at room temp<b> </b>

<b>Flow rate:</b> 3-10 cubic feet per minute

<b>Power:</b> 3.5/7A, 115/230V AC

<h2>
Vacuum chamber 
</h2>

<u>Specifications: </u>

<ul>
<li>
Can withstand a perfect vacuum, and follows typical vacuum chamber design practices
</li>
<li>
Constructed using steel (or even better, aluminum)
</li>
<li>
Can contain a minumum volume of 40 x 20x 20cm (L x W x H)
</li>
<li>
\~\$3500? 
</li>
</ul>

<u>Final selection:</u>

[6x6x12 Rectangular Modular Vacuum Chamber, Basic Chamber Development Kit, Includes Plates, Seals, And Hardware](https://www.idealvac.com/en-us/6x6x12-Rectangular-Modular-Vacuum-Chamber/pp/P108245)

<b>Vendor: </b>Ideal Vacuum Solutions

<b>Price: </b>\~\$4500

<b>Ultimate vacuum: </b>3e-8 Torr

<b>Material: </b>Aluminum

Note: highly customizable, also has <span color="yellow_bg">plates to interface with things such as umbilical connectors and thermocouples which is critical.</span>

## Peltier modules

<u>Specifications:</u>

- Minimum dT of 80 degrees
- Minimal power consumption
- \~50\$

<u>Research:</u>

<b><span color="yellow_bg">Research ongoing</span></b>

<bookmark source="https://www.amazon.com/TEC1-12706-Heatsink-Thermoelectric-Cooling-Peltier/dp/B01IUVSSHW/ref=sr_1_2?dib=eyJ2IjoiMSJ9.AyDEQLnizCH-Gy3zgNOCkvZ_V0KuoeYRsLCnRQjYJcDLpdsU7TO84bv8-2dk6E4D1TrsYsgkJ0uoclj8iZAgBZr8l7pPxPvBviG7C6mYs2nspSKWf8V2FFN1JQOg2qZ5IPFG2ICJss5aHlk43Vm0Gc8SfxuWBJ_SXzrA0BdvrmwHHzaC742O6KbsKOOJ_MfecINElnImMl1FGDaz0iVt4aPEIbYl3NJY8W2rXYyXqyw.Uk9zrG8J8ckBTleQufb2pNK2B0LcSeoTgwmV5-R-BKk&amp;dib_tag=se&amp;keywords=peltier+element&amp;qid=1718253265&amp;sr=8-2&amp;th=1" />

<p>
Digikey: 
</p>

- 14 modules, 3 for each side face + top & bottom. Need around <span color="yellow_bg">\$700.</span>

[https://www.digikey.ca/en/products/detail/laird-thermal-systems-inc/387004947/13148931](https://www.digikey.ca/en/products/detail/laird-thermal-systems-inc/387004947/13148931) (shorter lead time, but dT @50C…)

[https://www.digikey.ca/en/products/detail/cui-devices/CP36367H-2/9385724](https://www.digikey.ca/en/products/detail/cui-devices/CP36367H-2/9385724) This one is a pretty good option, only 13 weeks lead time and dT of 82C.

## Thermocouples

<u>Specifications:</u>

- Accuracy of at least +/- 1C
- \~\$20

<u>Research:</u>

<p>
Apparently type T thermocouples are the most accurate with only 1C of error \[[1](https://www.thermocoupleinfo.com/thermocouple-types.htm)\], \[[2](https://www.omega.ca/en/resources/thermocouple-types)\], and can handle the range of temperatures needed for a TVAC. Type K are also fairly accurate with a typical 2.2C of error, and since they tend to be more commonly used it may make them the easier option. 
</p>

Since the voltage difference due to temperature variation may be small, we need special boards to interface with thermocouples. Luckily, there are [products](https://www.adafruit.com/product/3263) that can interface with different types of thermocouples and communicate over SPI. There are also [boards](https://store-usa.arduino.cc/products/arduino-mkr-therm-shield) to help manage all the sensors and stuff I think.

<u>Final selection:</u>

<p>
[Thermocouple Type-K Glass Braid Insulated Stainless Steel Tip](https://www.adafruit.com/product/3245) 
</p>

<p>
 [Thermocouple Amplifier MAX31855 breakout board (MAX6675 upgrade)](https://www.adafruit.com/product/269)
</p>

<b>Vendor:</b> Adafruit

<b>Price: </b>\~\$35 per pair

<b>Temperature range/accuracy:</b> -200 to 1350C output in 0.25 degree increments, +/- 2-6C

<span color="yellow_bg">Note:</span> This may be a good option for thermocouple feedthroughs (or Ideal Vacuum also offers them, may be a bit more pricey though).

[Kurt J. Lesker Company](https://www.lesker.com/newweb/feedthroughs/thermocouple_feedthroughs_typek_miniplug_singleend.cfm?pgid=kf)

<toggle heading="h3">
R&D purchase order

### WEEF

<ul>
<li>
Thermal paste: [ARCTIC MX-4 (incl. Spatula, 4 g) - Premium Performance Thermal Paste for all processors (CPU, GPU - PC, PS4, XBOX), very high thermal conductivity, long durability, safe application, non-conductive](https://www.amazon.ca/MX-4-Compound-Performance-Heatsink-Interface/dp/B0795DP124/ref=sr_1_5?crid=2CL4EOWSOL7RL&dib=eyJ2IjoiMSJ9.yyBttgK-Bs4f1Dnxh3BS7e5QjbrfYBu51g9h3Q1DDmpx01-LQtcRZKRivCbNrzlhUtNY3RcDrMHSbfuM1jKOtnmKgSVDqtpiFyor07SpYFRIx5-n2KtVNFX0xJcskZk8hGXy6nEZdDJx0Qb4wRM4siVutsPWF3vLvMTzakJCuQgPy6ocK0so48FigkoArbSl820surB2UfimawfO9u-DTibMs7ud_-dIPOvyz1XbXej6l_cNrUT26MUHfbYJ6JHZogt2Ksehe4CcNd0odE_0IbgQNg11gtG1AgX8lDnq5WI.DhpV-TGKdLi4YHAcpNnXXe5vnFo-VRY6FyBq599NuSE&dib_tag=se&keywords=thermal+paste&qid=1719894138&sprefix=thermal+paste,aps,113&sr=8-5&th=1)(\$9.59)
</li>
<li>
One 2PC TEC 12703 40x40, one 2PC TEC1-12705 40x40: [Bolsen TEC1-12704 12703 12705 12706 12740 TES1-12701 12705FX Thermoelectric Cooler Peltier of semiconductor Refrigeration 30X30/40X40 (2PC TEC1 12703 40x40)](https://www.amazon.ca/Bolsen-TEC1-12704-Thermoelectric-semiconductor-Refrigeration/dp/B07G162T81/ref=sr_1_3?crid=5RZ8YMGN1P72&dib=eyJ2IjoiMSJ9.uhiR4mbD22DzoDSb-Un3mb6tSBXDgv9xbZQMK9YXusKhAwAAkjrDDkjjG3b6JORX5TYQ8aYIJHLrJ5zwvCKxJZSl7-NLgJxOHLKr0759D0sdloHShYMyGeezUE0g2lSYnDKHbFdIDM55IzQKXB7jVuwl4oWeMSx0pKKnutmNhB8zilf1GPy9IIAQGWzKyySePq_cTQVSRNWPtIjRWHfL5EpsDH6GueCQigocQ4TMN-5RNE9JLtgRydSU7F-q1lWIcM0qdW9dZFinq1PGZJM3Z2vsjJ7MFTEkdoRduqpcXwE.XzfzoC0B65cDVEGyKDosLDNpjvDtXCsbr6UzVkYdzM4&dib_tag=se&keywords=12703&qid=1719894445&sprefix=12703+,aps,99&sr=8-3&th=1) (\$16.99 + \$15.49)
</li>
<li>
Heat sinks: [Awxlumv 4pcs 40mm Heatsink Kit 40x40x20mm / 1.57"x1.57"x0.79" Heat Sink Aluminum Cooling Radiator Cooler Fins for Thermoelectric Peltier Plate Module 3D Printer Stepper Motor Fan CPU Power Amplifier](https://www.amazon.ca/Awxlumv-40x40x20mm-Transistor-Amplifier-40mmx40mmx20mm/dp/B07SMX1DB7/ref=sr_1_12?crid=3RXXDKZWD5BWG&dib=eyJ2IjoiMSJ9.LUqiuSxIa945cFGE6CMKNjqmXRR9pYK7fsE7NiXKpoLrZQ2OEnuFhTd94PG7vTuQyjf5qgLI7UwwgZ4vPaFsBcw2l-L3jiNFlGS5jym-M4OA_Y_Q_qMHdYY_x94L8W7cdryY6VcNdS8vByh4fwRWhhL4i65WojVMxxJpBahHJywX4OS7rnCVopvGvDN-4pxgiUbTbaMIDoS8x5GtW_PrghwZCbGTwESq20BYBeIidls9S794lCEMRFKtpjo4__ljHVcWa84JqM0pFdxsP2cBmTTMCZv3JNmOQcKk_tM1lLg.Yo0ENDhWZKw05eFgsLemMUUVHALeQI4Bhy718IEdnFk&dib_tag=se&keywords=heat+sink&qid=1719894600&sprefix=heat+sink,aps,143&sr=8-12) (\$14.99)
</li>
<li>
Cooler fan: [ELUTENG 120mm USB Speed Control Fan 5V Portable USB Fan for Desk High Airflow Computer Cooling Fan for Computer/PC/ PS4/ PS5/ TV Box/AV Cabinet 120 x 120 x 25mm](https://www.amazon.ca/ELUTENG-Computer-Receiver-Compatible-Playstation/dp/B06Y5WWBHH/ref=sr_1_11?crid=1LB2ICP80BKO7&dib=eyJ2IjoiMSJ9.3Zwm-gM_aUAPVUYnyM93poVjHpLI5__nzcTLJd2_J9fPtQlS_wGBHpjRs0Cy9QPbPqHw9k7d5ALI3076CpwY8R1hwlffnmS7mULIPZ4Vw1kBSf1517TmmzkfJiEZBSBKG_Ub5nOh0BICYkPrqknqbTdValbFotv4aUNh8fJSJqLmT5h2s66cZtJqCGCU8NsbXAy9n2VEQtPc4PFzthBumLPtWjUmMJo8WP1HcuVv0I0k6wlq3NbeGud53w6JxAaY_c1H0Jwy8ui8gfzc6MQW0l0TfOFO5WwVc_szO-jsrdI.Re_PFbXzucQCEJDx-2uEBocGUcvwnJk2lfhaDry1Saw&dib_tag=se&keywords=pc+fan&qid=1719894855&sprefix=pc+fa,aps,113&sr=8-11) (\$16.99) 
</li>
<li>
Two MAX31855s: [Thermocouple Amplifier MAX31855 breakout board (MAX6675 upgrade)](https://www.adafruit.com/product/269)(2\*\$14.95 USD)
</li>
<li>
Two type K thermocouples: [Thermocouple Type-K Glass Braid Insulated Stainless Steel Tip](https://www.adafruit.com/product/3245) (2\*\$9.95 USD) 

- According to their website, USPS shipping is another \$17.11. Thus the total is \$66.91, presumably USD. Thus in CAD the total is \$91.67.
</li>
<li>
Aluminum tape: [WELSTIK Professional Grade Aluminum Foil Tape 3.9mil Thick for HVAC, Sealing & Patching Hot & Cold Air Ducts,HVAC, Pipe, Air Ducts(2 Inch by 40 Feet)](https://www.amazon.ca/WELSTIK-Professional-Aluminum-Sealing-Patching/dp/B09BQXBJQZ/ref=sr_1_2?crid=2ZXTFNW4MFD9G&dib=eyJ2IjoiMSJ9.4IExbe13u0kyvszqeTlaNUjcTfGqQI0ey4ocAkm9XMv6P6L47qXMpoWA_Tv39IW0GO4l9aisphbhF2tLD_2vfjawhRbuMrSr0BtTm2X3YObm65EoQwiXdbRI4l6PR1SuR7cJ8v7ZO_lhHiGkWjhvxtXroMxtJJUh_5-QUfG7XR1F1WbbuAoLSPL6CRHLWW6wRzhbo72_l5o1c2sqrGjfDkVN3WL76AEzK__QlL5XtwOvtW7MGZSAx7Cx9Ny9v6ZoHT7b3ZgUPZa031b_svAqxDZGZwIgLUpk9EX0wcrVocI.3LDf7oxLdgVTdvU-eH7O-p_2C_jXoTWq88QXp7P5H-M&dib_tag=se&keywords=aluminum+tape&qid=1719947849&sprefix=aluminum+tape,aps,116&sr=8-2) (\$10.99)
</li>
</ul>

Total: \$176.71

### EngSoc

<ul>
<li>
Vacuum pump + chamber: [Orion Motor Tech Vacuum Chamber for Resin Casting with 3.5cfm 1 Stage 1/4hp Vacuum Pump, 5 Gallon Vacuum Pot Degassing Chamber, -30 to 0 inHg Vacuum, 5FT Wire Hose](https://www.amazon.ca/Orion-Motor-Tech-Chamber-Degassing/dp/B0C7THDMHC/ref=sr_1_4?crid=2CGESDBLNHOXO&dib=eyJ2IjoiMSJ9.tvObnF1Kqhr7Q2Pu9Tukp0sk6KE1IBOQtASLKn08vCPDv_GWGE7Tg_y2ewBjbtoWtho9ZYg2YUeD3iPeljYr4mBo2eApBZ_xxcXUohIBRWXyTDUJNv6FcUXc7xG_E7kNaUi7DU-2MGSuNK924ruu0T1Ii4qMxfydPngqP15DCnOXJikEKMcM48zynPHp742EOHiekK5YPCgnU7d0wCAbYeyo5f1bxwwYQqWlVgOXvTX253KLtS5H-w1unEJNo8QL2fir-1nqbtpBQh5OyVOKe4qBBjDzEzYpaCJ3REfchUo._62iH2rZF8usUfSRAbILuTXDPdoM6fSsnyX3dP6yV2E&dib_tag=se&keywords=electric+vacuum+pump+and+chamber&qid=1719895044&sprefix=electric+vacuum+pump+and+chamber,aps,114&sr=8-4&th=1) (\$219.99) 
</li>
</ul>
</toggle>