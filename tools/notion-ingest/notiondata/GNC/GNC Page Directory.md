---
title: "GNC Page Directory"
notion_id: "3ea8a26d767781578ec0cfeddfadbbf2"
notion_url: "https://app.notion.com/p/uworbital/3ea8a26d767781578ec0cfeddfadbbf2"
section: "GNC"
path: "GNC/GNC Page Directory.md"
---

<callout icon="📇" color="blue_bg">
What every GNC page is for, and whether it is current. Built during the September 2026 review. Page contents were not changed; only this index was written.
</callout>

# Legend

| Type | Meaning |
| --- | --- |
| 🧭 Orientation | Onboarding, team goals, how the team works |
| 📐 Requirements | Mission inputs, constraints, CONOPS |
| 🛠️ Design Doc | A decision and the reasoning behind it |
| 📚 Reference | Theory and background, like a textbook page |
| 🔧 How-To | Step-by-step instructions |
| 🗓️ Log | Meetings and progress updates |
| 🗃️ Tracker | A database used to track work or data |
| 📦 Archive | Old, kept for history only |

<b>Status:</b> ✅ Current · ⚠️ Stale or has issues (see Needs Recheck) · 🚧 Stub or TODO · 📦 Archived

# Onboarding (database: GNC Onboarding)

| Page | Type | What it does | Status |
| --- | --- | --- | --- |
| <mention url="https://app.notion.com/p/50b7fec3e19d4290a97abdb6e9e7820f">General Onboarding</mention> | 🧭 Orientation | Welcome, what GNC does, MATLAB toolbox install list | ⚠️ |
| <mention url="https://app.notion.com/p/00ac70b1868449bbbabfef5aba53c28d">Onboarding Challenge</mention> | 🧭 Orientation | 3-part Simulink challenge: dot product, eclipse check, magnetometer reading | ✅ |
| <mention url="https://app.notion.com/p/750e98cde8c34a0ab49a43764dc41293">MATLAB Version</mention> | 🔧 How-To | Which MATLAB release to use each term | ⚠️ |
| <mention url="https://app.notion.com/p/1078a26d7677808c8656fbc3ac6824db">Optional Onboarding</mention> | 📚 Reference | Math slides, recommended textbooks, optional software | ⚠️ |

# Design and architecture

| Page | Type | What it does | Status |
| --- | --- | --- | --- |
| <mention url="https://app.notion.com/p/2728a26d767780c89680e3d5a4bdb589">GNC Design Architecture</mention> | 🛠️ Design Doc | ADCS block diagram and hardware tree (SS210, VN-100, CubeWheel, in-house MTQ, STEVE) | ⚠️ |
| <mention url="https://app.notion.com/p/1458a26d76778037a1bef7df1598661d">Overview of Simulation</mention> | 🛠️ Design Doc | Meant to explain each sim block; only a stub | 🚧 |
| <mention url="https://app.notion.com/p/1458a26d7677808991a5d73640f91715">Environmental Modelling</mention> | 🛠️ Design Doc | Variables for magnetic field, Sun position, gravity gradient blocks | ⚠️ |
| <mention url="https://app.notion.com/p/1458a26d767780999988d2d826781c58">Body Dynamics and Kinematics</mention> | 🛠️ Design Doc | Euler equations, quaternion kinematics, centre-of-mass dynamics | ⚠️ |
| <mention url="https://app.notion.com/p/1458a26d76778058bcdcf8f10308c57b">Actuator Modelling</mention> | 🛠️ Design Doc | Reaction wheel and magnetorquer models | ⚠️ |
| <mention url="https://app.notion.com/p/1708a26d76778072b860c00256863053">Sensor Modelling</mention> | 🛠️ Design Doc | IMU, sun sensor (noise model) and STEVE variables | ⚠️ |
| <mention url="https://app.notion.com/p/1708a26d7677804ca87ec3f65cc0e1b2">Attitude Determination</mention> | 🛠️ Design Doc | MEKF inputs and flags | ⚠️ |
| <mention url="https://app.notion.com/p/1708a26d767780bd9001d5e9cb3cb8dc">Attitude Control</mention> | 🛠️ Design Doc | Reaction-wheel PD pointing and detumbling variables | 🚧 |
| <mention url="https://app.notion.com/p/1458a26d7677808681adce02681fa9fc">Time and Reference Frame Conversion</mention> | 🛠️ Design Doc | Variable list for time and frame conversions | 🚧 |
| <mention url="https://app.notion.com/p/1178a26d7677806f8b11d74d115ebab1">Simulink to C-Gen</mention> | 🛠️ Design Doc | Code generation target (one line) | 🚧 |
| <mention url="https://app.notion.com/p/13c8a26d767780b785fdfc6fe4ac4a6a">Main</mention> | 🔧 How-To | 2024 plan for how the Notion space should be organised | 📦 |
| <mention url="https://app.notion.com/p/7c58aeed53ae410cb41618bbfb66e590">Subsystem Requirements</mention> | 📐 Requirements | 2023 GNC requirements table (CSDC based) | 📦 |
| <mention url="https://app.notion.com/p/fbb7278eeb4a48a8853bec17d8d32e32">Concept of Operations (CONOPS)</mention> | 📐 Requirements | 2023 mode flow diagrams for DET, CTRL and NAV | 📦 |
| <mention url="https://app.notion.com/p/d7d35f5f69c547ea8577720a34f2e750">System Constraints</mention> | 📐 Requirements | Selfie-Sat CONOPS and CSDC ADCS rules (pointing, redundancy) | 📦 |

# Simulation reference databases

| Database | Type | What it does | Status |
| --- | --- | --- | --- |
| 📊 Simulation Variables | 📚 Reference | 45 sim signals with Simulink name, symbol and block | ⚠️ pre-2026 names |
| 🟰 Simulation Equations | 📚 Reference | 19 equations with textbook source | ⚠️ |
| 📁 Files and Folders | 📚 Reference | 9 folders of the old repo layout | ⚠️ stale |

# GNC Wiki (database)

| Group | Pages | Type | Status |
| --- | --- | --- | --- |
| Math (2023) | Vectors, Matrices, Orthonormal Bases, Rotations and Euler's Theorem, Quaternions, Lyapunov Theory, Lagrangian and Hamiltonian Mechanics, Numerical Methods for Derivatives, Related Function Sets | 📚 Reference | ✅ |
| Sensors | Gyro Modelling, Gyro Calibration, Magnetometer Modelling, Magnetometer Calibration, Sun Sensor Modelling | 📚 Reference | ✅ (2024 to 2025) |
| Environment | External Torques, Atmospheric Drag, Gravity Gradient, Magnetic Field, Solar Radiation, Time, Reference Frames | 📚 Reference | ⚠️ Reference Frames |
| Algorithms | B-dot algorithm, Actuator Control Algorithms, Murrell's Extended Kalman Filter | 📚 Reference | ⚠️ B-dot |
| Misplaced | W25 Update (progress update) | 🗓️ Log | ⚠️ |

# Design Documents database: archived pages (about 70)

| Tag | Examples | Type |
| --- | --- | --- |
| Parts Selection Guide / Component Research / Sourcing | Sun Sensor, IMU/Gyroscope/Magnetometer, Reaction Wheel(s), Magnetorquer(s), GPS, Star Trackers, Horizon Sensors, Power Budget, Redundancy Requirements | 🛠️ Design Doc (old trade studies) |
| Calculations | Pointing Budget, Pointing Budget (SMAD), Gravity Gradients, Atmospheric Drag, Environmental Torques, Disturbance Torque Calculation | 🛠️ Design Doc |
| Magnetorquer design and testing | Magnetorquer PCB, Winding Mechanism, Testing Stand, Magnetorquer Assembly Test | 🛠️ Design Doc / 🔧 How-To |
| Software research | SGP4, ROS, SW Stack, Wheel Control Algorithms, MEKF, Quaternion Analysis, Initial Control Law Research | 📚 Reference |
| Tools and concepts | STK V12.0, MATLAB to STK, Extracting SGP4 Data in STK, MATLAB Simulink, Simulink custom library | 🔧 How-To |
| Term plans | Fall 2021, Winter 2022, Spring 2022, Fall 2022, Winter 2023 | 🗓️ Log |
| High-level | Subsystem Requirements, CONOPS, Simulation Requirements, Simulation Workflow, Gyro Comparison, Theoretical Attitude Determination Error | 📐 Requirements |

# Logs and trackers

| Item | Type | What it does | Status |
| --- | --- | --- | --- |
| GNC Rebuild Task Board | 🗃️ Tracker | Current task board (Sept 2026) | ✅ |
| Meeting Notes | 🗓️ Log | 48 meetings, Jun 2023 to Jun 2026 | ⚠️ |
| Update Board | 🗓️ Log | Progress updates; one entry (Nov 2025) | 📦 |
| Task Board (legacy) | 🗃️ Tracker | Old 20-task board, copied into the new board | 📦 |
| <mention url="https://app.notion.com/p/2aa8a26d76778001885ee8e48ea28d99">Transition Meeting 10 June 2026</mention> | 🗓️ Log | Handover from Jeff to Panth and Davis | ⚠️ key context |

# ADCS Archive

<mention url="https://app.notion.com/p/4606cfed1ea44e8ba3bf7dc1aeba55fe">ADCS (Attitude Determination and Control System) [Archive]</mention> holds 2022 to 2024 material: ADCS 101, ADCS Block Diagram, Concept of Operations, ADCS Long Term Plan, System Constraints, Components List, Parts to order, Testing, ADCS Meeting Minutes, Useful Concepts, Members and Qualifications, Sponsorships, Co-op Workspace. 📦 History only, but <mention url="https://app.notion.com/p/d7d35f5f69c547ea8577720a34f2e750">System Constraints</mention> still contains the CSDC rules that drive requirements.