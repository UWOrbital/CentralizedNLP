---
title: "Ansys Setup"
notion_id: "18c8a26d767780368640cdddab7b9a99"
notion_url: "https://app.notion.com/p/uworbital/18c8a26d767780368640cdddab7b9a99"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/Ansys Setup.md"
---

### Downloading and Installing Ansys

Go to [https://download.ansys.com/currentReleases](https://download.ansys.com/currentReleases)

Make sure you uninstall the student version of Ansys first if you already have it.

If creating a new Ansys ID, use 1199673 for the customer ID

Select the appropriate release (<b>2025 R2</b>), download and run “Structures” and the<br />Ansys License Manager (NOT the Enterprise version)

<image source="notion-file-block://3608a26d-7677-8093-814d-cbd1593b679c/130930c7-c625-4843-8c5b-918a4b87b321?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image source="notion-file-block://3608a26d-7677-8082-a375-efea230a403c/20db9759-a374-45cc-8484-b3857c4d38ca?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

In the installer, uncheck all options except for mechanical products to save disk space.

<image source="notion-file-block://3648a26d-7677-8031-b1af-c0941a9430e1/246f29e4-a9ef-4156-92ff-b34122d466dd?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

Starting with 2025, SpaceClaim must be installed separately. Download and run the installer.

<image source="notion-file-block://3648a26d-7677-803b-88c7-e53c7ce6173f/04a424a8-3c6c-4536-a671-0a1b0eca57f5?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

In the Ansys License Manager, find the device's Hostname and HostID. Send this to <mention url="user://cdf4cc16-f00e-4b3e-82b8-7b973272b92a/a55hu@uwaterloo.ca">Alan Hu</mention> so he can generate a license file for you.

<image source="notion-file-block://18c8a26d-7677-8037-84b9-e05563b62f30/1b971afc-4547-442b-9cfe-74e908b978f3?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

1. In the Ansys License Manager, go to the "Add a License File" tab and add the license file
2. Search for Ansys Licensing Settings in the start menu and run as administrator (Note: this is a different program than Ansys License Manager)
3. Enable FlexNet License servers
4. Set the port to 1055
5. Set the Server to localhost
6. Save

<image source="notion-file-block://18c8a26d-7677-80a2-9f1c-c1489fadeec3/18e11fee-f90e-42d7-8902-b781e53e2f47?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

Try running a mechanical simulation with more than 100k nodes to confirm that the license is<br />working.

<p />

## For Mech Leads

<b>Instructions for mech lead:</b>

You must be added as an admin for the Orbital account to manage licenses. Contact Alan.

Go to:[ https://licensing.ansys.com/](https://licensing.ansys.com/)

Go to the "Activate Entitlements" tab

Add server and enter the member's Hostname and HostID, then click save

<image source="notion-file-block://3ca8a26d-7677-80a3-b5d5-d97586df1034/3dbf7348-cafb-4bd6-8e31-d33f7c257b14?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image />

Add <b>one </b>Mechanical and CFD task (or whatever other licenses are needed)

<image source="notion-file-block://3ca8a26d-7677-8045-8872-e90ae2116399/3f31b88a-07e2-49a8-bee8-e77d15766598?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

IMPORTANT: PLEASE ONLY ASSIGN ONE (you can do two or three if user wants to and their computer can run multiple instances simultaneously)

<b>Add the user to the </b>[License Tracker](https://docs.google.com/spreadsheets/d/1z0wQlEtsVa2F3K45vtcBx_H_Y4z1wr9bqxtfZBFTof0/edit?usp=sharing) (use Orbital Gmail)<b>!!!</b>

<image />

Save and Generate the license file

Send the license file to the member