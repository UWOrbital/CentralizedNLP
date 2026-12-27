---
title: "Future Work"
notion_id: "3ea8a26d76778122a0dbcde974adb322"
notion_url: "https://app.notion.com/p/uworbital/3ea8a26d76778122a0dbcde974adb322"
section: "GNC"
path: "GNC/Future Work.md"
---

Brainstorming session by looking at the past work the GNC team has done and where is it lacking.

# 🔴 High

- [ ] <b>Actuator redundancy conflict.</b> <mention url="https://app.notion.com/p/d7d35f5f69c547ea8577720a34f2e750">System Constraints</mention> (CSDC rules) says the attitude control subsystem shall tolerate at least one actuator failure. <mention url="https://app.notion.com/p/2728a26d767780c89680e3d5a4bdb589">GNC Design Architecture</mention> says the design moved to 3 orthogonal reaction wheels with no redundancy. Decide with Systems whether magnetorquers count as the backup, or change the design.
- [ ] <b>Mission and orbit not pinned down.</b> <mention url="https://app.notion.com/p/d7d35f5f69c547ea8577720a34f2e750">System Constraints</mention> says the satellite will likely fly in the ISS orbit (51.66°). The 2026 sim (<code>init.m</code>) uses a 500 km sun-synchronous orbit (97.4°). Confirm the mission (Selfie-Sat, QEYnet, other) and orbit.
- [ ] <b>Sim entry point is out of date.</b> <mention url="https://app.notion.com/p/2aa8a26d76778001885ee8e48ea28d99">Transition Meeting 10 June 2026</mention> says the main model is <code>high_fidelity_model/cubesatFullSim.slx</code>. On 28 Jul 2026 the repo was rebaselined: that folder is now under <code>archived/</code> and the new model is <code>adcs_full_model/adcs_model.slx</code>.
- [ ] <b>Gravity-gradient torque is wrong in the 2026 sim</b> (<code>environment.slx</code>). <code>normalize(pos_gci)</code> returns a z-score, not a unit vector (use <code>pos/norm(pos)</code>), and the nadir vector is in the inertial frame but multiplied by the body-frame inertia (needs $C_{bi}$).
- [ ] <b>No attitude estimator in the 2026 sim.</b> <code>ads.slx</code> is empty. A working MEKF only exists in <code>archived/high_fidelity_model/</code>.
- [ ] <b><mention url="https://app.notion.com/p/15fbd5cc6ab24d52a66d3916e62ab187">B-dot algorithm</mention></b><b> has technical errors.</b> Says magnetorquers are driven with AC current (the command is a signed DC dipole via PWM). Says B-dot is "our main way of determining the orientation" (it is a control law, not attitude determination). The C++ snippet <code>if (timestep != 0) timestep = 0.1;</code> always overwrites the timestep. Mixes two different laws ($m=-k\,\omega\times B$ and $m=-k\dot B$) without saying so.
- [ ] <b>Update Board relation is broken.</b> Its <code>Task</code> property links to an older tasks database, not the current Tasks board.

# 🟠 Medium

- [ ] <mention url="https://app.notion.com/p/cf363eb490cf471faef1a49feed0a496">Reference Frames</mention>: self-labelled as written by ChatGPT. The precession angles given are the IAU 1976 (Lieske) values but labelled IAU 2000. Treats "ECI" as one frame (J2000 vs true-of-date is not stated). LLA sections empty.
- [ ] <mention url="https://app.notion.com/p/1458a26d7677808991a5d73640f91715">Environmental Modelling</mention>: author note says the magnetic field frame section may be wrong (NED to ECI). <code>sat_to_sun_eci</code> is described as "Earth Magnetic Field in ECI Frame".
- [ ] <mention url="https://app.notion.com/p/1708a26d76778072b860c00256863053">Sensor Modelling</mention>: IMU variable <code>sat_to_eci</code> is described as "Satellite to Sun Displacement Vector". About section empty.
- [ ] <mention url="https://app.notion.com/p/1458a26d76778058bcdcf8f10308c57b">Actuator Modelling</mention>: descriptions of <code>rw_body_to_wheel</code> and <code>rw_comm_torque_body</code> are swapped. Torque equation uses $m^m_C$ but defines $m^m_B$. States the coil equation "was made up". Written for a 4-wheel pseudo-inverse; design is now 3 orthogonal wheels.
- [ ] <mention url="https://app.notion.com/p/1458a26d767780999988d2d826781c58">Body Dynamics and Kinematics</mention>: <code>sat_to_eci</code> is labelled with the angular-velocity symbol. Cites eq. 3.142 where Simulation Equations cites 3.143.
- [ ] <mention url="https://app.notion.com/p/1708a26d7677804ca87ec3f65cc0e1b2">Attitude Determination</mention>: last variable description is cut off. Relies on STEVE, which is still TBD.
- [ ] <b>Simulation Equations database</b>: Newton's second law is written as $f_I=\dot a_I m$ (should be $f=ma$). One empty row. No rows have names.
- [ ] <b>Simulation Variables database</b>: names match the pre-2026 model, not <code>adcs_full_model/</code>. <code>init_sat_to_eci</code> is described as ECI to Body. Several typos.
- [ ] <b>Files and Folders database</b>: mirrors the old repo layout. Folders <code>guidance</code>, <code>env_modelling</code>, <code>reference_frames</code> no longer exist.
- [ ] <mention url="https://app.notion.com/p/2728a26d767780c89680e3d5a4bdb589">GNC Design Architecture</mention>: last edited Sep 2025. STEVE decision was due Oct 2025 and is not recorded. The component pages it links (Sun Sensor, IMU, Reaction Wheel, Magnetorquer) are all marked Archive.
- [ ] <mention url="https://app.notion.com/p/750e98cde8c34a0ab49a43764dc41293">MATLAB Version</mention>: table stops at Winter 2026 (no Fall 2026 row). The rule text contradicts itself for the fall term.
- [ ] <mention url="https://app.notion.com/p/50b7fec3e19d4290a97abdb6e9e7820f">General Onboarding</mention>: tells people to clone the "ADCS modelling repo" (now gnc-sim-and-controls). <mention url="https://app.notion.com/p/1078a26d7677808c8656fbc3ac6824db">Optional Onboarding</mention> says its linked team info is outdated.
- [ ] <b>Old Tasks board</b>: 20 tasks, none with owner, due date or priority. Superseded by the GNC Rebuild Task Board (tasks were copied over).
- [ ] <b>Design Documents database is a mix of everything</b>: design docs, component research, term plans, test procedures, a license page. About 70 of 90 pages are marked Archive. Duplicate titles (Reaction Wheels ×2, Wheel Control Algorithms ×2, SW Stack ×2, Magnetometers ×2, Sun Sensors ×2). One untitled blank page. Property "Relavency" is misspelt.
- [ ] <b>Same topic in two places</b>: Atmospheric Drag, Gravity Gradient, MEKF / Murrell's EKF and B-dot exist in both GNC Wiki and Design Documents.
- [ ] <mention url="https://app.notion.com/p/4b098be1e43840bdb7e4a6b8382f928a">W25 Update</mention> is a progress update stored in the GNC Wiki. It belongs with meeting notes or updates.
- [ ] <b>Hub labels did not match database names</b>: "Product Wiki" is GNC Onboarding, "Engineering Wiki" is GNC Wiki, "Docs" is Design Documents. Three databases showed with no title.

# 🟡 Low

- [ ] <b>Meeting Notes</b>: 2 untitled entries, typos in titles ("16 Jauary", "November 8st", "22th"), Type missing on many. No meetings logged between 20 Nov 2025 and the June 2026 transition meeting.
- [ ] <mention url="https://app.notion.com/p/4606cfed1ea44e8ba3bf7dc1aeba55fe">ADCS (Attitude Determination and Control System) [Archive]</mention>: one page is titled with a full requirement sentence. Also holds unrelated items (sponsorships, co-op workspace, members).
- [ ] <mention url="https://app.notion.com/p/1178a26d7677806f8b11d74d115ebab1">Simulink to C-Gen</mention> only says "Use ARM CORTEX-R". The reasoning is not written down.
- [ ] <mention url="https://app.notion.com/p/1458a26d76778037a1bef7df1598661d">Overview of Simulation</mention> is a stub.
- [ ] <b>Sim repo housekeeping</b>: PID integral gain is hardcoded to 1 instead of coming from <code>init.m</code>. <code>init.m</code> comment says gyro bias target is \< 2 deg/hr but the value is 5. B-dot uses a Simulink <code>Derivative</code> block, which amplifies noise.