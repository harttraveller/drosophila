"""The reference for the core's physics engine: the same body under the same commands, in MuJoCo.

The core's engine (`crates/drosophila-core/src/physics`) is the project's own. It is
checked against MuJoCo, which the project does not link: this tool reads each case the
core's tests write (`tests/golden/body/*.case.json`: a body, where it starts, what drives
it), runs it in MuJoCo, and writes beside it what MuJoCo did (`*.golden.json`). The core's
tests then compare. The golden files are evidence from another engine: they are never
edited by hand.

    uv run body-golden            # writes every golden file again
    uv run body-golden --check    # runs MuJoCo again and compares with the stored files
"""
