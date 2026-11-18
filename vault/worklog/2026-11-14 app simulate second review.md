2026-11-14. Five notes from the user, and two things for the backlog.

## Done

1. **Dragging the timeline selected text all over the page.** The app's window is WebKit, which needs its own word for "select nothing"; the browser used for the drive did not. Fixed in the stylesheet and at the timeline.
2. **A simulation with no scenario**, which is what the app now opens with: one fly in an empty arena, nothing supplied, nothing planned (`OPEN` in `tauri/backend/src/session.rs`). The walking drive is not held: it is an experimenter's input, off by default by the project's rule, and the description says how to hold it. So the fly stands still until something moves it, and its brain is all but silent: with nothing in the world the whole-brain readout showed 0.0 thousand spikes per second (the model has nothing firing at rest; [[Q016 resting state|Q016]]).
3. **How long it runs** is set in the panel, in seconds or with no end; **recording** is a switch; a recorded run with no end is asked about first; with recording off the timeline is greyed. What "recording" is here, and what is always kept, is in [[app design|app-design.md]], section 6.
4. **The camera**: Follow, Free and Top; Alt-drag turns, about the point under the pointer when free. **Flies and Objects** are two panels; clicking a fly follows it. **"Fly" is a place tool** that says several flies are not supported yet.
5. **The Brain view as a place to work, and a debugger for the brain**, are in the backlog as the user described them.

## Found on the way

- **An answer about a simulation that had been replaced could be taken for the new one's.** With a simulation already open, opening another could leave the view drawn for the old one's arena. Found by the drive, which runs twice against one backend. Fixed with a count of the simulations opened.

## Checked

The backend's test, on the real brain: recording off keeps nothing and on again keeps from there; a length set is stopped at once; a length that is none is refused; with no scenario there is one fly, nothing held, no end, and its saved session replays exactly. The drive with real clicks, 29 checks, among them: no text selected by a drag on the timeline; Alt-drag turns the view about the point under the pointer (that point moved 0.00 mm, another 20 mm); no scenario; the warning; the greyed timeline. The window's self-test. `uv run check`.

## Decisions

In [[app design|app-design.md]], section 6. Two the user may want otherwise:

- With no scenario the run is set to a minute, not to no end, so that the first Run does not meet the warning.
- "Save session" stays when recording is off, since what it saves is not what recording keeps.

## Not done

Several flies; running on from an earlier tick; the Brain view ([[backlog|backlog.md]]).
