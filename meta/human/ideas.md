## Evolutionary research

Try to find the ideal mapping of (or harness for) sensory inputs/motor outputs to neurons, run evolutionary sim, some mapping will work terribly, some will work better, allowing the fly to accomplish a set of simulated goals (like go to banana or escape swatter or something, or mate, could even have the harness be a aspect of genetic code so succesful flies pass on mappings) - eventually would converge closer to an accurate representation of sensory inputs / motor outputs to populations of neurons that more closely resembles whatever an actual fly has, without having to conduct research.

## Robotic body

Build robotic body for fly, have QR codes stimulate taste sensors.

## Meta review

Mine awesome-fly implementations for implementation and research: https://github.com/cobanov/awesome-fly

## GUI

Maybe add an interactive tauri app with a bunch of mini simulations, or tauri UI for evolutionary convergence idea.

## Training

Create a training pipeline for the fly that actually modifies connections.

## rustworkx?

Maybe could integrate rustworkx in a way that allows you to load the brain as a graph, and then do graph operations on it for research purposes, or to edit neurons and observe behavior?

## Test CLI

- start process in CLI, apply random inputs, view random outputs, TUI visualization with textual

## expanded scope: scientific research tool

Maybe try and make this an entire scientific research tool, where humans or agents can conduct research to try and more accurately map out the function of the fly connectome, such that each circuit or even neuron is interpretable?


## UI

Add `train` panel, `embody` tabs, which allow for training fly to reach objective, exporting trained graph, and linking fly to robotic system respectively.

Maybe create a vscode extension which plugs into and works well with the python package?

Hell, maybe create a DSL for interacting with the brain data!


## Larger goal

An IDE and toolkit for neuro-programming and experimentation. Ideally we can make stepping through the moments of the flies brain like stepping through a program in VSCode. If it is high fidelity enough, it could become a really good interpretability/experimentation tool for connectonomics.