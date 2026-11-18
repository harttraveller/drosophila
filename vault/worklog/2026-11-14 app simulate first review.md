2026-11-14. Five points from the user on the first run of the app in its window, and what was found behind them.

## Done

1. **The fly was in a corner of the view and could not be brought to the middle.** The picture was drawn at the screen's device pixels and shown at that size, so on a screen of two device pixels a pixel it was twice its panel, and the middle of the view was at the panel's corner. The headless browser used for the screenshots has one device pixel a pixel, which is why it had not shown. Fixed, and the drive now runs at two. Added: a drag with Cmd or Ctrl held slides the view over the floor, a double click centres it.
2. **It was not clear how to start.** The first snapshot of a simulation said it was running when it stood still, so the button showed pause and did nothing, and choosing a pace started it. Fixed in the backend, with a test. The button now says Run or Pause, and choosing a pace only chooses it.
3. **The mark** is the design's again: an ommatidium and the six around it. Its middle is orange as in the user's picture of the design; the static mock in `app-design/` has it lime.
4. **Looking back.** The backend keeps the snapshot of every tick (up to 256 MB) with the things and gauges there were then; the timeline, now across the whole width, is dragged to look at any tick made. A click ahead of now says it has not been simulated yet. Looking back changes nothing and nothing can be changed from there.
5. **The eyes** are drawn as the fly's field of view, the front between the two: the right eye is mirrored.

## Found on the way

- After the simulation came to a stop its description could be a few ticks behind (it was written at most four times a second and not once more at the stop). Found by the test of looking back. Fixed.
- Sliding the view was first worked out from the camera as it moved, which overshoots when the picture is drawn slowly. It is now worked out from the camera as it was when the floor was taken.

## Checked

Backend tests on the real brain (the first snapshot stands still; every tick can be looked back at and is read with the things of its time; looking back moves nothing). The drive with real clicks, 20 checks, at two device pixels a pixel. The window's self-test.

## Not done

Running on from an earlier tick; the switches and inputs as they were at the tick looked back at ([[app design|app-design.md]], section [[app design#8. What is built|8]]; [[backlog|backlog.md]]).
