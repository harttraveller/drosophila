# Notice

`fly-legs.json` and `fly-figure.json` are derived from the flybody model of the fruit fly:

- Vaxenburg R, Siwanowicz I, Merel J, Robie AA, Morrow C, Novati G, Stefanidi Z, Both GJ, Card GM, Reiser MB, Botvinick MM, Branson KM, Tassa Y, Turaga SC. Whole-body physics simulation of fruit fly locomotion. *Nature* 643(8074):1312-1320, 2025. https://doi.org/10.1038/s41586-025-09029-4
- Repository: https://github.com/TuragaLab/flybody, read at commit `d015e9b` (2025-07-30). Licensed under the Apache License, Version 2.0.

What was taken from its model file (`flybody/fruitfly/assets/fruitfly.xml`), read as data in its default pose: the mass, centre and rotational inertia of every leg segment and of the rest of the body; where each leg joint is; the axes, ranges, springs and dampers of the leg hinges from the femur outwards; where each claw ends; and the collision shapes of the body, each reduced to a sphere.

What was changed: everything that is not a leg is one rigid part; the joint between body and coxa has one upright axis where the model has three (`coxa_abduct`, `coxa_twist`, `coxa`), and that axis is none of the three; the model's second hinge between coxa and femur (`femur_twist`) is left out, so a leg has 8 hinges where the model's has 11; hinges are turned so that positive is lifting at the femur and flexing at the tibia; the joint between tibia and tarsus is held by a spring as stiff as the servo the model drives it with; no inertia is added to any joint. Lengths are in millimetres and masses in milligrams where the model's are in centimetres and grams.

The file is written by `uv run body-model` (`tools/bodyref/drosophila_bodyref/model.py`), which says the same. It is not to be edited by hand.

`fly-figure.json`, the fly as it is drawn, is derived from the same model: from the meshes its file names (`flybody/fruitfly/assets/*.obj`) and the name and colour of the material of each.

What was changed: the meshes are thinned from 272,550 triangles to 45,005 (the corners that fall in one cell of a grid are gathered into their mean); a leg's meshes are given in the frame of the link of `fly-legs.json` that carries them and everything else in the root's; the wings and the four parts of the proboscis are given in their own frames with a few places each can be drawn in (the wings with the model's wing joints at the angles their springs rest at, and in the default pose; the proboscis with its two main joints from one end of their ranges to the other). Lengths are whole numbers of micrometres.

That file is written by `uv run body-figure` (`tools/bodyref/drosophila_bodyref/figure.py`), which says the same. It is not to be edited by hand.

The article has not been read for this project beyond its abstract; what is cited is the model file. What animal the model was made from, and how far it is from the male the connectome is of, is an open question (`meta/agent/questions/`, Q029).
