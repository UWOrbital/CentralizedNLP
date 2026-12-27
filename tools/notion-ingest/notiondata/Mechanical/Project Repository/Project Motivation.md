---
title: "Project Motivation"
notion_id: "1b48a26d767780ccb420e8c786a77c7a"
notion_url: "https://app.notion.com/p/uworbital/1b48a26d767780ccb420e8c786a77c7a"
section: "Mechanical"
path: "Mechanical/Project Repository/Project Motivation.md"
---

<p>
The aim of this project is to potentially design an air bearing test stand to validate the performance of our ADCS system. An example (and some further background information) can be found in the paper entitled “Development and Analysis of a Small Satellite Attitude Determination and Control System Testbed”. There are a lot more resources out there, and this paper is only referenced as an introduction. 
</p>

<image source="notion-file-block://1b48a26d-7677-80bf-86b1-e6e2bfdd70c5/36487269-b2e7-46d8-8c9b-17ba7adfe95e?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png">
Vertical air bearing test stand (left) and horizontal test stand (right).
</image>

Another cool example we could reference is an existing product from [TensorTech](https://www.cubesatshop.com/product/tensor-tech-adcs-testbed/). However, please note that this setup is much more comprehensive as it also simulates the magnetic field and solar effects, which we’re not worrying about for now.

Our goal is to develop a prototype to test this idea. For starters, we could work on building only a three axis test bed (i.e. not involving an air bearing), as this will be a lot easier without having to size and then purchase an air compressor. This task will involve designing a platform that can gimbal in the x and y axes, and rotate freely about the z axis. Some general initial specifications are listed below.

### Specifications

<ul>
<li>
The x and y axes should be able to rotate at least +/-30 degrees from their neutral position, whereas the z axis should be able to rotate freely. These should be able to occur simultaneously, ex. freely rotating the z axis while the x axis is at 30 degrees.

<ul>
<li>
If possible, the x and y axes should also be able to be modified to accommodate a motor attachment in the future. 
</li>
</ul>
</li>
<li>
Similar to the left image seen above, the test stand should feature a mounting platform at least 11x11cm in size.

- In the future we’ll have to figure out a weight to mount the CubeSat to this platform as well, but don’t worry about it for now.
</li>
<li>
The test stand should be able to move with minimal friction.
</li>
<li>
The test stand should be able to hold at least 4kg in weight. 
</li>
<li>
The test stand itself should be as light as possible. 
</li>
</ul>

<p />

<p />