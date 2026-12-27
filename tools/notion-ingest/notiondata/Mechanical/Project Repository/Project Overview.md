---
title: "Project Overview"
notion_id: "4aee24ead7334c1baa60d02c8a8f044a"
notion_url: "https://app.notion.com/p/uworbital/4aee24ead7334c1baa60d02c8a8f044a"
section: "Mechanical"
path: "Mechanical/Project Repository/Project Overview.md"
---

### Project introduction

<ul>
<li>
This project is aimed at building our own TVAC (thermal vacuum) testing setup, as it is a crucial environmental test to qualify our CubeSat for launch

- Performing TVAC tests will allow us to get an idea of the thermal conditions the CubeSat will experience on orbit, and verify that our electronics systems can still function properly
</li>
<li>
TVAC chambers commonly use relatively advanced components, such as very powerful vacuum pumps and liquid nitrogen cooling circuits. 

- As of now, we are roughly aiming to build a simplified testing setup, using a simple vacuum pump and Peltier elements (which essentially is a reverse thermoelectric generator) instead
</li>
</ul>

<h3>
General project objectives 
</h3>

- Design mounting/interface mechanisms for satellite components and thermocouple sensors
- Design temperature control system and verify its performance
- The testing setup should be able to reliably and safely operate autonomously with minimal supervision, and log data for analysis
- Allow for non-uniform heat loads (i.e. heating up different faces of the CubeSat) to simulate different orbital phases
- Perform simulations to validate steady state and transient behavior of the testing setup, comparing results with physical testing

### (Nominal) Specifications

- Size of chamber should be able to fit our chassis dimensions of 340.5 x 100 x 100 mm
- Vacuum needs to be around 10\^-6 Torr
- Should achieve and maintain temperatures of around -50C - 100C
- Can operate continuously and autonomously for a minimum of 72 hours

<h3>
Bonus objectives: 
</h3>

- Develop a GUI to easily control and monitor the testing process
- Design methods to better simulate solar and IR radiation
- Come up with ways of achieving as high of a vacuum as possible, within reasonable cost constraints
  - Alternatively, coming up with ways of potentially minimizing convection would also be amazing!

<p />