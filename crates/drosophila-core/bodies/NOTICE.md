# Notice

`fly-legs.json` is derived from the flybody model of the fruit fly:

- Vaxenburg R, Siwanowicz I, Merel J, Robie AA, Morrow C, Novati G, Stefanidi Z, Both GJ, Card GM, Reiser MB, Botvinick MM, Branson KM, Tassa Y, Turaga SC. Whole-body physics simulation of fruit fly locomotion. *Nature* 643(8074):1312-1320, 2025. https://doi.org/10.1038/s41586-025-09029-4
- Repository: https://github.com/TuragaLab/flybody, read at commit `d015e9b` (2025-07-30). Licensed under the Apache License, Version 2.0.

What was taken from its model file (`flybody/fruitfly/assets/fruitfly.xml`), read as data in its default pose: the mass, centre and rotational inertia of every leg segment and of the rest of the body; where each leg joint is; the axes, ranges, springs and dampers of the leg hinges from the femur outwards; where each claw ends; and the collision shapes of the body, each reduced to a sphere.

What was changed: everything that is not a leg is one rigid part; the joint between body and coxa has one upright axis where the model has three (`coxa_abduct`, `coxa_twist`, `coxa`), and that axis is none of the three; the model's second hinge between coxa and femur (`femur_twist`) is left out, so a leg has 8 hinges where the model's has 11; hinges are turned so that positive is lifting at the femur and flexing at the tibia; the joint between tibia and tarsus is held by a spring as stiff as the servo the model drives it with; no inertia is added to any joint. Lengths are in millimetres and masses in milligrams where the model's are in centimetres and grams.

The file is written by `uv run body-model` (`tools/bodyref/drosophila_bodyref/model.py`), which says the same. It is not to be edited by hand.

The article has not been read for this project beyond its abstract; what is cited is the model file. What animal the model was made from, and how far it is from the male the connectome is of, is an open question (`meta/agent/questions/`, Q029).
