---
title: "How to Download and Install NX & Simcenter 3D"
notion_id: "3dbcad43d7134e6f9e0ba2e4ff6b407a"
notion_url: "https://app.notion.com/p/uworbital/3dbcad43d7134e6f9e0ba2e4ff6b407a"
section: "Mechanical"
path: "Mechanical/Mechanical Wiki/How to Download and Install NX & Simcenter 3D.md"
---

<span color="orange">By: </span><span color="orange"><mention url="user://0824df53-9f79-48e6-ac6f-a1daa82412b7/mkizilta@uwaterloo.ca">Melda Kızıltan</mention></span><span color="orange"> </span>

<span color="orange">Last updated: </span><span color="orange"><date start="2024-11-20" /></span><span color="orange"> </span>

<callout icon="❗" color="gray_bg">
Click on the toggles to see screenshots of available steps
</callout>

---

<table-of-contents color="gray" />

---

<h1 color="gray_bg">
What are the Softwares?
</h1>

<b>NX</b> → 3D CAD software - basically SolidWorks. NX has more extensive simulation abilities which is why we are using it.

<b>Simcenter 3D</b> → Similar to Ansys, this is a simulation software which will allow us to better perform FEA and thermals simulations

<b>Xcelerator Academy</b> → Knowledge and training center

<b>Siemens PLM Licensing</b> → We don’t install this. this is installed on the UW Orbital server at UW. It manages our license and you have to connect to it to use Siemens software

<b>Siemens Documentation Installer</b> → We don’t install this. Related to the server, not necessary

<h1 color="blue_bg">
Registering for a Siemens Account
</h1>

You first need to register for a Siemens Support account. This might take a day to register you at most. Usually only takes a few mins to hours.

1. Go to [https://support.sw.siemens.com/register](https://support.sw.siemens.com/register)
2. Fill out the information fields
   1. Use your <b>student email</b> as your email
   2. Select <b>University</b>
   3. Under organization name, write <b>UW Orbital</b>

   <toggle>
   See an example here

   <image source="notion-file-block://367adefa-00f4-4f8e-81ee-d82c08972e04/147d8db5-fc13-4610-9964-8d58b5e01b55?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
   </toggle>
3. Confirm your email address to continue
4. Enter the following information and click <b>Next Step</b>. If you no longer have the registration page open, go to [https://support.sw.siemens.com/en-US/signin](https://support.sw.siemens.com/en-US/signin) to continue.
   <p>
   <b>Site number:</b> 0001944425
   </p>

   <p>
   <b>Web access code:</b> DV85ZRDGV8
   </p>

   - <span color="red">If the installation isn’t working, it likely is due to an outdated access code! Please let </span><span color="red"><mention url="user://979c5bb2-1c7d-4db8-b56e-b606b6fed72d/ky2deng@uwaterloo.ca">Kevin Deng</mention></span><span color="red"> know if you run into this issue.</span>
     - Note to self: To get new access code, log on to Siemens using Orbital email → Account center on home page, bottom right corner → Sites & users

   <toggle>
   See an example here

   <image source="notion-file-block://350d54db-2b05-4e71-9b8e-553df95829b0/a396df1a-4768-4a22-80a0-3c849982b967?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Screenshot.png" />
   </toggle>
5. Fill in the rest of your information and click <b>Register</b>
6. You will get a registration pending page. This is normal. Keep checking back every once in a while.

<toggle>
<b><span color="blue_bg">It should look like this!</span></b>

<image source="notion-file-block://c2168161-ff63-4b58-90aa-d778f5bb8fac/3b49d8c6-06d2-424b-9016-6baf2b4d0b66?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

1. Once registered, you should see the support home page and should see your products in the <b>Products</b> tab in the top or on the home screen like below

<p />

<b>If you don’t see any products</b>, follow these steps:

<toggle>
Scrolling down a little, you should see a link to <b>Sites and Users</b> under the <b>Account Center</b> heading

<image source="notion-file-block://622086a8-8bc5-4383-842d-0ec4c3fb9b0d/630cc0b1-4180-46a4-b4f6-e30ae4dee084?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Click <b>Join Site</b> and enter in the site number and web access code from before. Then click <b>Join</b>

<image source="notion-file-block://9bf481a9-5753-43d4-9829-b082c79b415b/b9688b36-6fd4-4ad6-af27-604b8c487358?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

- Now all you do is wait

<h1 color="green_bg">
Installing NX + Simcenter 3D
</h1>

A few things before starting:

1. You need enough space on your computer to download and install NX. The unzipped folder is about 10.8GB. Keep in mind that during installation you may need upwards of 28GB of space as files are copied to and from your computer
2. Connect the UW VPN. You need this to connect to the server
3. This will take about 1hr - 1.5hrs total
4. Make sure you have a stable internet connection
5. <b>You can only download NX on Windows 64bit</b>

<p />

<b>Installing NX + Simcenter 3D</b>

<toggle>
From the main support page, go to <b>Downloads > NX</b>

<image source="notion-file-block://f86fa249-86e2-4c2c-8829-cd48b713695e/d8638025-026f-4b26-93d9-2700a2b3faf5?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Click the Major Releases and select the newest version (currently that is <b>NX series 2312</b>). Feel free to pick any release in this series to download.

<image source="notion-file-block://feb52df8-dd99-4845-801a-c17f531eec0b/6ff7ffcb-82a5-409e-a89c-e2d987675ab5?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
In that release, click on <b>SiemensNX-2312.7001\_wntx64.zip</b> and pick a place for it to download (version number will vary)

<image source="notion-file-block://d9c7c966-02cb-4d55-a068-8848c5aa0b3f/b9b74dac-52e0-4f0a-b486-ddab8a996fcc?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Once downloaded, unzip and extract the files

<image source="notion-file-block://0d4eb0ba-5cf7-433e-a1cd-48fe7f51790c/30d9fec1-40a7-42f9-9960-17d14b3b4549?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
If you don’t already get a popup, go into the extracted folder then click on <b>Launch </b>(version number will vary)

<image source="notion-file-block://abf034e8-c9f4-4fd9-b6d1-e9d49cc29128/0f5c6d06-8640-4e5e-8e16-4e5b8c314d07?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
You’ll get something that look like this. Click on <b>Install NX</b>

<image source="notion-file-block://1deb7892-f2b5-4359-a862-8653a25efc41/c7dc0bf1-6385-48f2-b901-c8cea006fd60?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Follow the prompts until you get to the licensing section. For the port@host, enter <span color="yellow_bg">28000@uw-orbital.uwaterloo.ca</span> (IGNORE THE IMAGE BELOW, IT’S WRONG)

<image source="notion-file-block://91476057-e423-4a0a-b2f3-e469c569f52b/16a5cba6-a8b6-47ab-82f0-2b1afd818973?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

Continue to follow the prompts until the end. This also automatically downloads Simcenter 3D!

<h1 color="orange_bg">
Connecting to the Server and Getting Licenses
</h1>

Our software are special! They have special licenses that are hosted on a separate server. Connecting to them and “activating” the licenses takes a few extra steps.

<callout icon="⚠️" color="gray_bg">
Before you start → Make sure you’re connected to the UW VPN
</callout>

<toggle>
Use the Windows button to search your computer for <b>Tool - Licensing Tool</b> and open it

<image source="notion-file-block://7f732bfa-e824-410c-9ef6-a094eb73e718/b9e5aa9e-6078-4bb3-9c3a-eb538b6d8112?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Click on <b>Bundle Settings</b> and you should see three licenses: Two for NX and one for Simcenter 3D

<image source="notion-file-block://d584956f-ef9c-4251-84a9-fde74975d802/37fe57b4-89b6-4b58-a477-9b55a5ef3c4b?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Click on a license and use the little right arrow to apply it and move it into the next section. Do this for all three licenses. Then click <b>Apply</b>

<image source="notion-file-block://ef63f2bd-35a8-4270-9b89-c37080a1ea99/f4902784-b18f-4458-b8b8-0ee3e182fc48?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
Open NX and go to <b>File > Utilities > Select Bundles</b>

<image source="notion-file-block://975b6b07-aa60-400d-848e-37deebfcc2a2/0e904597-1793-4be5-b6a1-4f960e9e9296?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

<toggle>
You will do the same thing we did for the Licensing Tool. Click on the bundles and click on the <b>Add >></b> button to move them to the <b>Selected Bundles</b> section. Do this for all three bundles then click <b>OK</b>

<image source="notion-file-block://e2084656-f738-44ba-b9bd-ed0d205283cb/a7e23dcb-4c94-4e16-9d43-249732eda270?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</toggle>

Congrats! You have successfully set up NX!

<h1 color="pink_bg">
Troubleshooting
</h1>

<p>
Here are a series of tips you can use to try and fix your issue. If you can’t figure it out, contact <mention url="user://979c5bb2-1c7d-4db8-b56e-b606b6fed72d/ky2deng@uwaterloo.ca">Kevin Deng</mention> 
</p>

### Installing NX

- Make sure you’re connected to the UW VPN. You will not be able to connect to the server and use the licenses without this
- You may need to install Java. Some parts of NX need to have Java installed and configured. You can do that [here](https://www.java.com/download/ie_manual.jsp).
- If you can’t connect to the license while installing, use <b>29000@localhost</b> to bypass it temporarily. You can change your environment variable later.

<toggle>
How to change your environment variable (Windows)

<ol>
<li>
Press the Windows key and search for <b>Edit the system environment variables</b>

<image source="notion-file-block://b6620208-802c-4ece-b556-4a36881772c4/2a24a0ae-affa-475c-a6e7-36db84b9d93d?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</li>
<li>
Click on <b>Environment Variables</b> 

<image source="notion-file-block://a03e5673-517d-4297-85b0-4de11d1ff795/a06fe5c8-0497-43d3-b2f1-24ca7c81a907?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=Untitled.png" />
</li>
<li>
Under <b>System variables</b> find <b>SPLM\_LICENSE\_SERVER</b> and click <b>Edit</b> to change it to <b>28000@uw-orbital.uwaterloo.ca</b>

<image source="notion-file-block://13d8a26d-7677-806f-a970-ec4933024061/5e6397d7-33a4-4cfc-bfa5-6203e85f7085?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />
</li>
<li>
Click <b>OK</b>
</li>
<li>
You may need to close and re-open any NX-related programs for them to recognize the change
</li>
</ol>
</toggle>

- If you can’t see your bundles in NX, try closing it and opening it back up again

### Licensing Issues

- If NX is giving an error saying that the “FlexNET feature of the client is newer than the host”, then we need to update the licensing server on UW’s servers. This website will be your best friend in finding the newest license files and the newest license server version: [https://support.sw.siemens.com/en-US/product/1586485382](https://support.sw.siemens.com/en-US/product/1586485382)
  - This knowledge base article may also be useful for just general knowledge: [https://support.sw.siemens.com/en-US/knowledge-base/PL8687318](https://support.sw.siemens.com/en-US/knowledge-base/PL8687318)

<h1 color="purple_bg">
References
</h1>

1. [NX Installation Guide - April 2019](https://docs.plm.automation.siemens.com/docs/nx/1892/en_US/nx_install_wnt.pdf)
2. [NX License Server Videos](https://support.sw.siemens.com/en-US/product/1586485382/videos?facets=%5B%7B%22field%22%3A%22categories.1586485382%22%2C%22supplementWith%22%3A%5B%22productComponents.1586485382%22%5D%2C%22size%22%3A25%7D%2C%7B%22field%22%3A%22locales%22%2C%22size%22%3A500%7D%5D&filters=%5B%7B%22field%22%3A%22collection%22%2C%22values%22%3A%5B%22kb%22%5D%2C%22operator%22%3A%22OR%22%7D%2C%7B%22field%22%3A%22products.id%22%2C%22values%22%3A%5B%221586485382%22%5D%2C%22operator%22%3A%22OR%22%7D%2C%7B%22field%22%3A%22containsVideo%22%2C%22values%22%3A%5B%22true%22%5D%2C%22operator%22%3A%22OR%22%7D%5D&from=0&highlights=%5B%22title%22%2C%22abstract%22%2C%22searchtext%22%5D&page=1&postFilters=%5B%5D&productContext=1586485382&size=10&sorts=%5B%7B%22field%22%3A%22updatedDate%22%2C%22order%22%3A%22desc%22%7D%5D&truncate=%7B%22fields%22%3A%5B%22title%22%2C%22abstract%22%2C%22searchtext%22%5D%7D)

There is a ton of documentation that is installed when you download NX! You can check it out there

<p />