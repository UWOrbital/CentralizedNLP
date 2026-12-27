---
title: "Feasibility Study for an Attitude Determination and Control System (ADCS) Air Bearing Test System for a CubeSat"
notion_id: "1538a26d767780f99a90de9f450405d3"
notion_url: "https://app.notion.com/p/uworbital/1538a26d767780f99a90de9f450405d3"
section: "Mechanical"
path: "Mechanical/Project Repository/Feasibility Study for an Attitude Determination and Control System (ADCS) Air Bearing Test System for a CubeSat.md"
---

<span color="red">Feel free to add or subtract any of the fields</span>

# 1. Executive Summary

- Brief overview of the study's purpose.
- Key findings and recommendations.
- Summary of proposed system and its feasibility.

# 2. Introduction

## 2.1 Background

The satellite should posses the ability to autonomously correct its attitude and maintain stability across all 3 rotational axes during its operation in LEO. This will be done with a control system involving array of sensors as well as fly wheels and magnetorquers.

## 2.2 Objectives of the Study

This report will outline the technical and economic feasibility of an air bearing test system.

With this study we hope to find out what the cost, technical difficulty, expected accuracy, stability, range of motion, and overall try to quantify how useful the machine will be.

## 2.3 Scope of the Study

Systems to be included:

- Attitude sensors
- Magnetorquers
- Fly wheels

### Limitations and exclusions

<u>Angular Velocity Restrictions:</u>

Air bearing systems often cannot simulate very high angular velocities due to stability issues or physical limitations of the bearing.

<u>Mass and Size Constraints:</u>

Is only limited to smaller CubeSats (Not a problem since the CubeSat is a 1U).

<u>Dynamic Torque Simulation:</u>

Air bearings cannot replicate all orbital disturbance torques (e.g., non-linear atmospheric drag, gravity gradient effects) with full fidelity.

<u>Scaling Challenges:</u>

Simulating real-world orbital dynamics in a laboratory setting may involve simplifications (e.g., scaled-down moments of inertia or torque).

### Environmental Limitations

<u>Vacuum Conditions:</u>

The test system cannot replicate a vacuum environment, which may impact sensor performance (e.g., star trackers, magnetometers) and reaction wheel dynamics.

<u>Magnetic Field Simulation:</u>

Helmholtz cages used to simulate Earth’s magnetic field have limited accuracy and may not perfectly replicate orbital variations.

<u>Thermal Conditions:</u>

Thermal variations experienced in orbit cannot be simulated, which could affect the behavior of ADCS components.

### Control and Precision Limitations

<u>Calibration Accuracy:</u>

Maintaining precise alignment of sensors and actuators on the air bearing can be challenging, affecting test reliability.

<u>Data Resolution:</u>

Real-time data acquisition systems may have limits in resolution and sampling rate, affecting the fidelity of dynamic testing.

### Operational Limitations

<u>Continuous Operation:</u>

Compressed air systems required for the air bearing platform may limit the duration of continuous tests.

<u>Vibration Isolation:</u>

Even minor vibrations in the test environment can interfere with accurate results.

# 3. Technical Feasibility

## 3.1 System Requirements

Overview of ADCS components to be tested (e.g., sensors, reaction wheels, magnetorquers).

The reaction wheels utilize a high-speed motor, fly wheel, and control algorithm that results in a rotation opposite to the immediate direction of rotation. Reaction wheels are highly precise, smooth, efficient, etc., however, they can become saturated and no longer be able to contribute to the correction of the angular momentum of the satellite. Also, at high speeds, the motors could cause vibrations that impact other systems. Magnetic torque rods are excellent for desaturating reaction wheels, managing the buildup of angular momentum caused by environmental torques but are less precise and require more complex orienting algorithms due to the relatively stationary position of earths magnetic field.

The ADCS air bearing test stand allows the team to test these systems together to ensure that cubesat is working as intended.

Specific requirements for the air bearing system (e.g., frictionless environment, stability).

## 3.2 Air Bearing Technology Overview

- Types of air bearings (spherical, planar, or cylindrical).
- Key parameters (load capacity, rotational freedom, precision).

## 3.3 System Design Considerations

- <b>Hardware Requirements:</b>
  - Air bearing platform specifications.
  - Environmental control requirements (temperature, vibration isolation).
  - Supporting equipment (e.g., Helmholtz cage, calibration tools).
- <b>Software Requirements:</b>
  - Simulation and control software for ADCS testing.
  - Data acquisition and analysis tools.
- <b>3.4 Integration with CubeSat ADCS</b>
  - Mechanism for mounting the CubeSat to the air bearing.
  - Compatibility with CubeSat configurations (e.g., size, weight).

# 4. Testing Scenarios

- <b>4.1 Test Objectives</b>
  - Validate ADCS algorithms and hardware performance.
  - Simulate orbital and environmental conditions.
- <b>4.2 Key Test Cases</b>
  - Sensor calibration and alignment.
  - Attitude control algorithm verification.
  - Disturbance torque simulation.
  - Momentum dumping simulation.
- <b>4.3 Performance Metrics</b>
  - Accuracy of attitude determination.
  - Reaction time of control system.
  - Torque and momentum measurement precision.

# 5. Economic Feasibility

- <b>5.1 Cost Analysis</b>
  - Initial investment for hardware and setup.
  - Operational and maintenance costs.
  - Cost comparison with alternative testing methods (e.g., simulations, zero-g flights).
- <b>5.2 Funding and Budgeting</b>
  - Sources of funding (e.g., research grants, institutional budgets).
  - Cost-reduction strategies.
- <b>5.3 Return on Investment (ROI)</b>
  - Long-term value of in-house testing capabilities.
  - Cost savings from early fault detection and iterative development.

# 6. Risk Assessment

- <b>6.1 Technical Risks</b>
  - Air bearing instability or malfunctions.
  - Inaccuracies in environmental simulation.
  - Integration challenges with CubeSat.
- <b>6.2 Economic Risks</b>
  - Overruns in budget or time.
  - Unanticipated maintenance or replacement costs.
- <b>6.3 Mitigation Strategies</b>
  - Redundant systems for critical components.
  - Phased implementation and testing.

# 7. Environmental Considerations

- <b>7.1 Laboratory Space Requirements</b>
  - Size and layout of testing area.
  - Vibration isolation and noise control.
- <b>7.2 Power and Resource Needs</b>
  - Air supply for bearings (e.g., compressed air).
  - Power consumption of auxiliary systems.
- <b>7.3 Safety Protocols</b>
  - Handling high-speed rotation.
  - Emergency shutoff and failsafe mechanisms.

# 8. Comparative Analysis

- <b>8.1 Alternative Testing Methods</b>
  - Software-only simulations.
  - Suborbital flights or parabolic flights.
- <b>8.2 Advantages of Air Bearing Systems</b>
  - Realistic simulation of frictionless motion.
  - Continuous and repeatable testing environment.
- <b>8.3 Limitations and Trade-offs</b>
  - Physical constraints of air bearings (e.g., limited angular velocity).
  - Higher initial costs compared to pure simulation.

# 9. Conclusion

- Summary of findings.
- Final recommendations on the feasibility and implementation of the system.

# 10. References

- Cited papers, articles, and standards relevant to air bearing systems, CubeSat ADCS, and testing methodologies.

# 11. Appendices

- Detailed system diagrams and schematics.
- List of potential vendors and equipment.
- Cost breakdown tables.
- Risk assessment matrices.