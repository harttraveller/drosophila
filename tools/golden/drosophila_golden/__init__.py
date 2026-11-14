"""Golden files for the kernel's tests, generated with Brian2.

Each file holds one small network of the published model, the input it was given,
and what Brian2 made of it: every spike, and the final (or every) voltage. The
kernel's tests replay the same network and input and must get the same spikes.

Brian2 is a dependency of this tool only. The `drosophila` package never imports it.

    uv run generate-golden                 write every file
    uv run generate-golden --only rest     write the named cases
    uv run generate-golden --check         regenerate and compare with what is stored
"""
