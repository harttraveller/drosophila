# Backlog: a portable GPU kernel

Date: 2026-11-13

## Request

Asked whether the Metal and MLX reference projects were looked at for speeding up the kernel on a GPU, and to put support for other GPUs and systems in the backlog if anything were done for the Mac alone.

## What was done

- Nothing was built for a GPU, on the Mac or elsewhere.
- Added "A GPU kernel, portable from the start" to `meta/agent/docs/backlog.md`: what the reference projects measured (from `plan-research/R1-kernel.md`, not re-read in their sources today), how that compares with our CPU figures, and the recommendation to write any GPU kernel against `wgpu` so that it is not tied to one maker or system.
- The entry also records that the CPU kernel has only been run on macOS on Apple silicon.
