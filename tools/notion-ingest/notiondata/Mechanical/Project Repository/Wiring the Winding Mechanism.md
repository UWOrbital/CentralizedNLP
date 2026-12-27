---
title: "Wiring the Winding Mechanism"
notion_id: "15d8a26d76778056a512dd053295f782"
notion_url: "https://app.notion.com/p/uworbital/15d8a26d76778056a512dd053295f782"
section: "Mechanical"
path: "Mechanical/Project Repository/Wiring the Winding Mechanism.md"
---

# <b>Wiring the winding mechanism:</b>

(watch: [https://www.youtube.com/watch?v=sER5GNjcQ70](https://www.youtube.com/watch?v=sER5GNjcQ70))

Necessary Components

![](https://lh7-rt.googleusercontent.com/docsz/AD_4nXchOk7ldeuCsal0bdu-8DchMkbNF_MNbQaciEzEhGOAVS6x-7_FmhYye2t6fjwdrUAIBzLca-INRpj7a5Ld7WoS7ITlicjDJcdMvIRxxYRCspJJ8mKyHl4U7fN0gYNwFRlr2hRK?key=8pZLQOEiHqCHkUqfHeracjC-)

- 1 x Arduino
- 2 x Stepper Motor
- 2 x A4988 Stepper Motor Modules
- 2 x Stepper motor cables
- 2 x 100mF Capacitor
- 30-ish x Assorted arduino Jumper cables

Powering components

- 1 x 12V Battery / 12V Wall adapter
- 1 x (Something that connects the 12V Battery to an AC Jack)
- 1 x Female AC power jack to wires
- 1 x 12V to 5V converter module [https://www.ebay.ca/itm/201847763020](https://www.ebay.ca/itm/201847763020)
- 1 x USB-B to USB-A cable

## <b>PREPPING THE MODULES</b>

Before the system is wired, two steps need to be taken:

1. Setting up Vref (Voltage reference)
2. Placing the heatsink

1 - Setting up the Vref is quite simple. The purpose of the Vref is to regulate the current going into the stepper motor. The reference voltage can be calculated by I\*8\*Rsense (Rsense being the resistance on the board’s resistors). For more information go to [https://all3dp.com/2/vref-calculator-tmc2209-tmc2208-a4988/](https://all3dp.com/2/vref-calculator-tmc2209-tmc2208-a4988/).

<i>Required Materials</i>

- Screwdriver
- Voltmeter
- 2 Alligator clips
- Extra Wires

Connect the voltmeter to the circuit in parallel and adjust the screw on the module until the reading on the voltmeter matches the Vref. Helpful video: [https://www.youtube.com/watch?v=sER5GNjcQ70](https://www.youtube.com/watch?v=sER5GNjcQ70)

2 - Peel off the sticker part and place the mini heatsink to the A4988 Module. Try to place the heatsink in a way where the screwdriver can still access the screw. (In case Vref was set up incorrectly)

## <b>WIRING ASSEMBLY</b>

The winding mechanism requires two A4988 stepper motor modules; the following diagram should serve as a blueprint for the wiring of the winding mechanism system. The cables for the motors should be as shown in the image as long as the motors are oriented properly. Ask Brian about connecting power to the system.

<image source="notion-file-block://1768a26d-7677-80a9-9442-fe1fb712798a/be4facba-fe89-4ecd-8b80-151b395640b3?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Winding_Mechanism_-_COpy_bb.svg" />