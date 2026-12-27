---
title: "Remote Flashing Guide"
notion_id: "75acfd765c454711984837fa39d90a34"
notion_url: "https://app.notion.com/p/uworbital/75acfd765c454711984837fa39d90a34"
section: "Shared"
path: "Shared/Remote Flashing Guide.md"
---

Currently, remote flashing is done via a desktop Windows 11 PC running 24/7 connected to an OBC REV 1. The computer can be accessed with Chrome Remote Desktop.

## Steps:

Note that steps 1-2 only need to be done once.

1. Log in to the remote flashing email address with the following information:
   1. Email: <code>remote.flashing.orbital@gmail.com</code>
   2. Password: <code>RemoteFlashing2025!</code><span discussion-urls="discussion://75acfd76-5c45-4711-9848-37fa39d90a34/1c68a26d-7677-8030-9a6b-d5a291a7d13b/3978a26d-7677-8087-986b-001caaf5853a"><code>remote.flashing.orbital@gmail.com</code></span>
   3. From this account, go to this page: [https://remotedesktop.google.com/access](https://remotedesktop.google.com/access) and follow the instructions for installing the required dependencies. The pin for the PC is <code>202503</code>
2. Access to the remote flashing setup by clicking on the <code>Orbitron</code> computer on this page: [https://remotedesktop.google.com/access](https://remotedesktop.google.com/access)
3. Open a terminal and enter the commands
   1. wsl
   2. cd \~/OBC-firmware

<ol start="3">
<li>
<code>git checkout</code> desired branch on remote computer
</li>
<li>
Build OBC (check [the build docs](https://uworbital.github.io/OBC-firmware/builds/build-obc/) for instructions)
</li>
<li>
Open UniFlash (GUI), select the executable you built, and flash. You might encounter errors while using UniFlash. This can usually be fixed in one of two ways…

<ol>
<li>
Restart UniFlash.
</li>
<li>
Sometimes the USB port that communicates with the JTAG will be connected to WSL and needs to be disconnected for UniFlash to work. 

1. To disconnect, check if the JTAG port is attached to WSL via the <code>usbipd list</code> command in powershell.
2. If any ports show up as <code>Attached</code> , detach them using the command <code>usbipd detach --busid 1-1</code> (replace <code>1-1</code> with the bus-id that is showing up as attached)
</li>
</ol>
</li>
</ol>

<callout icon="💡" color="gray_bg">
<p>
For Uniflash configuration figure out which board you are using and use the following settings (you can also find this on the main README in the github repo):<br /> 
</p>

<b>RM46 Launchpad:</b>

- Device = LAUNCHXL2-RM46
- Connection = Texas Instruments XDS110 USB Debug Probe<br />

<b>OBC Revision 1/2:</b>

- Device = RM46L852
- Connection = Texas Instruments XDS110 USB Debug Probe
</callout>

7. Use PuTTY to read from the board’s UART port (refer to the I/O guide linked below). This will help you verify if the board is working correctly as logs should be outputted every 15 seconds.

<p />

Useful guide for flashing and accessing serial port:

<unknown url="https://app.notion.com/p/75acfd765c454711984837fa39d90a34#1218a26d7677808da195efc99ebd83d2" alt="alias" />

<p>
The only difference between these instructions and the ones for OBC REV 1 is that OBC REV 1 using 
</p>

<p />

<p />