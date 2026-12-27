---
title: "Hinges: Space Edition"
notion_id: "23f8a26d7677803f9faaeb6c14900e2c"
notion_url: "https://app.notion.com/p/uworbital/23f8a26d7677803f9faaeb6c14900e2c"
section: "Mechanical"
path: "Mechanical/Project Repository/Hinges- Space Edition.md"
---

## General Research

Source: [jossonline.com](https://jossonline.com/wp-content/uploads/2016/02/Final-Design-and-Characterization-of-a-Spring-Steel-Hinge-for-Deployable-CubeSat-Structures.pdf)

- Typically divided into two categories: basically door hinges but made for space, having a housing + pin + torsion spring, or housings connected by spring steel (i.e. the steel used for measuring tapes, basically).
- One design uses two strips of string steel clamped between two aluminum housing pieces at an angle. The fact that they’re not in the same plane sort of “damps” the motion of the hinge? Not sure tho

<image source="notion-file-block://26f8a26d-7677-801d-8d84-dfa36216e1d3/0bacf492-e604-4e48-905a-c31d96e72f6a?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

Source: [(PDF) Conceptual design and finite element method validation of a new type of self-locking hinge for deployable CubeSat solar panels](https://www.researchgate.net/publication/330581683_Conceptual_design_and_finite_element_method_validation_of_a_new_type_of_self-locking_hinge_for_deployable_CubeSat_solar_panels)

\^ This paper has a good table comparing pros and cons of popular designs!

- Flexible mechanisms are non-linear, which makes them harder to manufacture and design
- This one is pretty cool. Uses a double torsion spring + pin + custom housings that can latch when fully extended.
  - Looks a bit complex tho, would be nice to simplify the design?

<image source="notion-file-block://26f8a26d-7677-8048-8122-fdcc8c1a0b39/aa0e28ef-842d-4772-ade0-b57a566c8967?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

<image source="notion-file-block://26f8a26d-7677-8047-9ca9-cabf1b7684fa/2e27a766-365a-46d5-bbcb-46f070e6d5b2?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

Source: [Designing Space Hardware is Hard](https://www.youtube.com/watch?v=kXa0vUy2Tlg)

<ul>
<li>
If using a torsion spring, it would be good to polish its surface to avoid friction in between the spring coils.
</li>
<li>
Dry lubricants (ex. tungsten disulfide, or even graphite?) could be useful, as well as space rated grease lubricant.
</li>
<li>
Teflon graphite material could be cool for bushings because it’s low friction. 
</li>
</ul>

Source: [Development of a Novel Deployable Solar Panel and Mechanism for 6U CubeSat of STEP Cube Lab-II](https://www.mdpi.com/2226-4310/8/3/64)

- Look into PCB material. Can we make it thinner? Stiffen it with a different material layer in there somewhere?
  <image source="notion-file-block://23f8a26d-7677-8036-904e-d12e474bf91c/1e747aa4-ebb6-4ab1-9484-0233537219ac?space_id=c54be8c3-ad9b-43f0-9344-79d8da9cba57&name=image.png" />

### Specifications & Criteria

<table header-row="true">
<colgroup>
<col width="353.5" />
<col width="353.5" />
</colgroup>
<tr>
<td>
<b>Specifications</b>
</td>
<td>
<b>Criteria</b>
</td>
</tr>
<tr>
<td>
Withstand random vibration profile 
</td>
<td>
Consider corrosion
</td>
</tr>
<tr>
<td>
Withstand thermal stresses
</td>
<td>
Make deployment as smooth as possible (i.e. no rapid acceleration)
</td>
</tr>
<tr>
<td>
Avoid cold welding
</td>
<td></td>
</tr>
<tr>
<td>
Assembly should weigh \<10g
</td>
<td></td>
</tr>
<tr>
<td>
Lock panel in place after deployment
</td>
<td></td>
</tr>
<tr>
<td>
Does not go beyond current solar panel envelope
</td>
<td></td>
</tr>
</table>

### Thoughts

- Locking could be done by either deforming part of the hinge to get over a corner, or triggering another mechanism that latches
- Although we want to minimize footprint, also needs to make sure that parts can actually be machined
- Spring pin for locking?

<p />

More sources:

[www.sciencedirect.com](https://www.sciencedirect.com/science/article/pii/S0094576513004037?fr=RR-2&ref=pdf_download&rr=988d12dbbac7aaec)

<p />

<p />

<p />

UPDATES (August 1, 2026 - Evan Merriman):

<p />

<p />

<p />