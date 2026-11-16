# Notice

`fly-legs.json` and `fly-figure.json` are derived from the flybody model of the fruit fly:

- Vaxenburg R, Siwanowicz I, Merel J, Robie AA, Morrow C, Novati G, Stefanidi Z, Both GJ, Card GM, Reiser MB, Botvinick MM, Branson KM, Tassa Y, Turaga SC. Whole-body physics simulation of fruit fly locomotion. *Nature* 643(8074):1312-1320, 2025. https://doi.org/10.1038/s41586-025-09029-4
- Repository: https://github.com/TuragaLab/flybody, read at commit `d015e9b` (2025-07-30). Licensed under the Apache License, Version 2.0.

What was taken from its model file (`flybody/fruitfly/assets/fruitfly.xml`), read as data in its default pose: the mass, centre and rotational inertia of every leg segment and of the rest of the body; each of a leg's eleven hinges, with where it is, its axis, range, spring and damper; where each claw ends; and the collision shapes of the body, each reduced to a sphere.

What was changed: everything that is not a leg is one rigid part; the three hinges the model puts on the coxa (`coxa_abduct`, `coxa_twist`, `coxa`) and the two it puts on the femur (`femur_twist`, `femur`) are each a chain of links at one place, in the model's order, of which all but the last are only joints, with no mass (the core's engine has one hinge to a link); the hinges of the femur and the tibia are turned so that positive is lifting at the femur and flexing at the tibia, and the others keep the model's sign; the joint between tibia and tarsus is held by a spring as stiff as the servo the model drives it with; the four joints of the tarsus beyond it are four sprung hinges where the model drives them together through a tendon; no inertia is added to any joint. Lengths are in millimetres and masses in milligrams where the model's are in centimetres and grams. The tool that writes the file checks, each time it runs, that the links placed as the core places them are where MuJoCo puts the model's parts, at twenty poses drawn at random (within 4e-12 mm on 2026-11-15).

Until 2026-11-15 the file had 8 hinges to a leg: one upright, hand-set axis at the body for the model's three, and no `femur_twist`. With those a front foot could hardly be lifted (`meta/agent/docs/findings.md`, entry 31), and the model's hinges were put back.

The file is written by `uv run body-model` (`tools/bodyref/drosophila_bodyref/model.py`), which says the same. It is not to be edited by hand.

`fly-figure.json`, the fly as it is drawn, is derived from the same model: from the meshes its file names (`flybody/fruitfly/assets/*.obj`) and the name and colour of the material of each.

What was changed: the meshes are thinned from 272,550 triangles to 45,005 (the corners that fall in one cell of a grid are gathered into their mean); a leg's meshes are given in the frame of the link of `fly-legs.json` that carries them and everything else in the root's; the wings and the four parts of the proboscis are given in their own frames with a few places each can be drawn in (the wings with the model's wing joints at the angles their springs rest at, and in the default pose; the proboscis with its two main joints from one end of their ranges to the other). Lengths are whole numbers of micrometres.

That file is written by `uv run body-figure` (`tools/bodyref/drosophila_bodyref/figure.py`), which says the same. It is not to be edited by hand.

The article has not been read for this project beyond its abstract; what is cited is the model file. What animal the model was made from, and how far it is from the male the connectome is of, is an open question (`meta/agent/questions/`, Q029).
