---
title: "CFD Simulations of CubeSat for Drag Coefficient"
notion_id: "29a8a26d76778052b144fb306861438b"
notion_url: "https://app.notion.com/p/uworbital/29a8a26d76778052b144fb306861438b"
section: "Mechanical"
path: "Mechanical/Project Repository/CFD Simulations of CubeSat for Drag Coefficient.md"
---

<p>
Determine properties of the air from this resource: [https://www.grc.nasa.gov/www/k-12/airplane/atmosmet.html](https://www.grc.nasa.gov/www/k-12/airplane/atmosmet.html)

- At 411 km (411,000 m) altitude, the atmosphere are:
  - Velocity = 7,670 m/s
  - Temperature = 1,097.68 degrees Celsius
  - Pressure = 1.864x10\^(-9) kPa
  - Density = 4.74x10\^(-12) kg/m\^3
  - Dynamic Viscosity = 4.1436x10\^(-5) kg/(m\*s) found from and linearly interpolated: [https://www.pdas.com/bigtables.html?utm\_source=chatgpt.com](https://www.pdas.com/bigtables.html?utm_source=chatgpt.com)
</p>

CFD Simulation Results:

CubeSat without Solar Panels:

- Frontal Area:
- Properties used to confirm the sim was setup correctly:
  - Velocity = 30 m/s
  - Density = 1.225 kg/m\^3
  - Dynamic Viscosity = 1.7894x10\^(-5) kg/(m\*s)
  - Result: Cd = 1.2151972 which is consistent with a 3D cube

  <image source="notion-file-block://29a8a26d-7677-80ac-bdc6-dc76c07d9e29/58b22b23-1611-468b-862c-f11ce489be33?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
- Using the properties at 411 km with a speed of 7,670 m/s:

<p />