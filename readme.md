# coreg-rs

## Development workflow reference

The Slingshot ATR v3 Makefile provides examples to consider when designing the development and test workflow for this project:

- `coreg-dev-loop` starts ingress and coregistration services, streams a directory of frames, then produces a timing report and stabilized replay.
- `coreg-compare` runs phase correlation and sparse optical flow on the same windows and compares their estimates.
- `collect-residuals` records per-window shifts, bounds, and inlier status for analysis.
- `coreg-timing` summarizes per-frame processing times and registration results. `replay-video` builds a stabilized video from saved diagnostics and frame paths.

The v3 `demo_wp_pc.py` also processes a frame sequence, visualizes window proposals and motion estimates, and can create a stabilized video. The window-proposer unit tests use synthetic images to check specific behavior.

These are references for discussion, not requirements to reproduce the v3 workflow. Solver agreement and visual replay can help inspect results; accuracy evaluation also needs known shifts or another reference.

## Coordinate and displacement convention

The engine reports feature displacement from the reference frame to the target frame, in pixels, ordered as `(dx, dy)`. Image coordinates have their origin at the top left. Positive x points right and positive y points down.

For example, if a feature moves from `(100, 80)` in the reference to `(103, 82)` in the target, the reported displacement is `(dx: +3, dy: +2)`. To align the target image back to the reference, apply the opposite translation `(-3, -2)`.
