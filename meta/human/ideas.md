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

**It looks like given so much of the fly simulation will depend on published research, there is going to be a significant amount of bias in the construction of the simulation. It would be difficult to create a perfect simulation, but we should still aim for that, just we should additionally thoroughly document all limitations, and places where decisions were made because no data/research was available, and all other ways that the simulated fly might differ from a real fly - transparency/clear limitations won't set unrealistic expectations about the generalizability of inference drawn from connectome experiments.**

## Research

- issue: there is such a massive amount of literature that claude might fixate on just a few papers and not actually integrate all research. need to find a way to make sure that all relevant information and research is factored into design decisions
    - maybe convert literature review into research graph/repository where all claims are linked, data is linked, can be traversed (use dendritic project? claude can probably do fine on own)
        - competing claims, indexed search, etc - would be useful for structured organization, traversal, and IR over research - also claude notes, questions, etc, could go inline, and aspects of codebase could be linked and referenced
    - if obsidian vault is in the root of the repository, can directly link non-markdown files and code in graph, thus enabling research references to specific code

## Docs

- Need to create really comprehensive docs, with wiki, transparently documented design decisions, research reference, decisions made, etc. Open in obsidian locally, but publish via quartz on web.
    - eventually compile into research paper, versioned for 0.1.0
    - try to make it accessible to connectonomics researchers (and of course, try and make it real enough that it is useful for research - though document caveats and limitations strongly)


## Review

- https://www.youtube.com/watch?v=3n3YHf4_Qtk

## agent dev improvements

Have claude go through it's own transcript and see what utilities it used, classifying them. Using pathlib.Path to read text seems incredibly common, along with python for regex replacement. It also consistently creates edit functions to do stuff. Maybe better to have these be CLI tools?