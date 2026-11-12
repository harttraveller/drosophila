# drosophila

This is a provisional document and will be updated.

## Project Goal

Build a Python toolkit that makes it easy to connect a simulated fruit fly (*Drosophila melanogaster*) nervous system to robotics projects. Optimize the simulation kernel by having it run in rust. Stay faithful to fly biology.

## Project Layout

This is not an exhaustive layout yet, but important thing is the meta/ directory, which is the sort of "digital project brain".

In there, you will find two subdirectories, meta/agent/ and meta/human/. The agent/ directory is for use by agents.

When you are starting a task, check meta/agent/directives/ to see if there is a directive for how you should do the task.

When you complete a task, add a log of it to meta/agent/worklog/.

When you want to write docs, markdown write ups, etc, add them to meta/agent/docs/ instead of elsewhere in the repository. This is because your text throughput is orders of magnitude higher than human throughput, so if you just scatter them around the project the developer(s) won't have the time to read them, and so they'll become noise.