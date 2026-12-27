---
title: "Peltier modules"
notion_id: "4f306c1b75c44f4bb3d45f2589324b7f"
notion_url: "https://app.notion.com/p/uworbital/4f306c1b75c44f4bb3d45f2589324b7f"
section: "Mechanical"
path: "Mechanical/Project Repository/Peltier modules.md"
---

Authors: <mention url="user://643dbfbd-81d2-42a6-bd85-f39cf146b03e/j2natt@uwaterloo.ca">Joban</mention>, <mention url="user://d782b1f3-4ae7-4d68-9474-e0222cc7821d/amunjal@uwaterloo.ca">Arunav</mention>

Date: June 27, 2024

Last edited: November 18, 2024

---

<h3>
Theory 
</h3>

A Peltier module is a thermoelectric device that operates on the Peltier effect. The effect states that applying a voltage to materials of different electrochemical potential (usually P-type and N-type semi-conductors) results in a temperature difference between the two materials \[1\].

Suppose Material 1 has a lower electrochemical potential, valence electrons in the material can “jump” through energy levels more freely.  When the charge passes through a junction that changes to Material 2, the active electrons cannot jump through as many energy levels, resulting in a loss of thermal energy \[2\]. The opposite occurs when going from Material 2 to Material 1.

<p>
Placing multiple 
</p>

<h3>
Control 
</h3>

<p>
Cooling must include the use of a temperature monitoring device (i.e., a thermocouple) which turns the module ON if the temperature rises ABOVE a certain range and turns the module OFF if the temperature falls BELOW a given range. For example, if the target temperature of the cool side is -20 degrees then the module must be programmed to turn on if the value is -18 degrees and turn off when it is -22. Although this means that temperatures will not be stable, they should be in a ranges thats acceptable for testing. 
</p>

The module is only able to change the temperature relative to the other side. If the temperature of the hot side is 30 degrees and the capability of the module is a change of 50 degrees, then the cold side will be -20 degrees. So we must also adequetly cool the hot side for the cold side to perform well.

<p>
If the goal is to reduce current, then that is not possible, since the cooling is directly proportional to the number of electrons flowing through the junctions. <b>More current is conducive to cooler temperatures</b>. Not only that but joule heating also acts as a barrier to how cool the Peltier module can get. 
</p>

<h3>
Power Supply Tutorial 
</h3>

A short tutorial on how to use a DC power supply to power peltier modules:

<image source="notion-file-block://53bfab0e-9d84-458c-8d7d-106f27d1bc69/b345a518-98c7-4dd4-ad73-0cb94620de41?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />

1\) Plug your wires into the “+25V” and “COM” terminals.

2\) After turning the power supply ON, press “+25V” so that you are sending your output through the connected terminals.

3\) Use “Display Limit” to limit the maximum current/voltage. To switch between current and voltage, you can press “Voltage/Current”, the left and right keys to switch between digits, and the knob to increase or decrease the numbers.

4\) You can now press “Output On/Off” to power the Peltier modules.

Side note: To generate a negative voltage, just plug your red wire into “-25V” instead of the “+25V” terminal, and repeat the above process after pressing “-25V” under the SELECT section.

<h2>
TEC Controllers 
</h2>

TEC Controllers are used to precisely control the DC current flowing into the Peltier modules to keep them at a desired temperature. They have a temperature sensor (usually a thermistor/thermocouple) to monitor the target temperature which makes a closed feedback loop with the controller. A power supply is required to drive power to the TEC Controller. <br /><br />Link for a more detailed explanation : [TEC Controller Basics & SELECTION GUIDE](https://www.laserdiodecontrol.com/tec-controller-basics#what-is-a-tec-controller-link)<br /><br /><b>Using a TEC Controller</b>

TEC Controllers have a maximum voltage/current rating that they can channel through to the Peltier modules, often listed on the controller’s webpage or the datasheet. Multiple Peltier modules may be wired up to one TEC controller if all of them are to be held to the same temperature, and they can be wired up either in <b>parallel</b> or in <b>series</b> (as long as they do not exceed the maximum voltage/current ratings). Wiring them up in series is preferred to avoid differences in the current flowing through the Peltier modules, which might lead to different temperatures.

<p />

Important note: The temperature sensor that gives feedback to the controller must be placed securely onto the object that is being heated/cooled.<br /><br />Link that explains all this in slightly more depth : [TEC Controller How-To](https://www.meerstetter.ch/customer-center/compendium/48-tec-controller-how-to?srsltid=AfmBOor59XLawvNAIZKzKUZwszbTPyubgftw8ODLjmzEWR6y7fxt9MOk)<br /><br />Links to potential TEC Controllers we could use later:<br />[TEC controllers - temperature controllers \| Opt Lasers - Opt Lasers](https://optlasers.com/tec-controllers/)

[Opt Lasers Temperature TEC Controller TEC-10A-24V](https://ca.robotshop.com/products/opt-lasers-temperature-tec-controller-tec-10a-24v)

### References

<table>
<colgroup>
<col width="35" />
<col width="672" />
</colgroup>
<tr>
<td>
\[1\]
</td>
<td>
M. S. T. S. J. Yeom, "Peltier Effect," Science Direct, 18 December 2016. \[Online\]. Available: https://www.sciencedirect.com/topics/chemistry/peltier-effect#:\~:text=As%20heat%20is%20absorbed%20by,through%20an%20external%20heat%20sink.. \[Accessed 29 06 2024\].
</td>
</tr>
<tr>
<td>
\[2\]
</td>
<td>
Y. G. Gurevich and J. E. Velázquez-Pérez, "Peltier Effect in Semiconductors," April 2014. \[Online\]. Available: https://www.researchgate.net/publication/262179901\_Peltier\_Effect\_in\_Semiconductors. \[Accessed 29 June 2024\].
</td>
</tr>
<tr>
<td>
\[3\]
</td>
<td>
“Tec Controller Basics,” Laser Diode Driver, [https://www.laserdiodecontrol.com/tec-controller-basics#what-is-a-tec-controller-link](https://www.laserdiodecontrol.com/tec-controller-basics#what-is-a-tec-controller-link) (accessed Nov. 13, 2024). 
</td>
</tr>
<tr>
<td>
\[4\]
</td>
<td>
“TEC Controller How-To,” Meerstetter Engineering, [https://www.meerstetter.ch/customer-center/compendium/48-tec-controller-how-to?srsltid=AfmBOor59XLawvNAIZKzKUZwszbTPyubgftw8ODLjmzEWR6y7fxt9MOk](https://www.meerstetter.ch/customer-center/compendium/48-tec-controller-how-to?srsltid=AfmBOor59XLawvNAIZKzKUZwszbTPyubgftw8ODLjmzEWR6y7fxt9MOk) (accessed Nov. 18, 2024). 
</td>
</tr>
</table>

<p />