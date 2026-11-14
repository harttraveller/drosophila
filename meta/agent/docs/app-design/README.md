# The mock of the desktop app

Five screens of the mock described in `../app-design.md`, exported from the Claude Design canvas (https://claude.ai/artifact/Vsegea4SULah2cT98HJwAi) on 2026-11-14.

| File | Screen |
|---|---|
| `simulate-world` | Simulate, main area on World |
| `simulate-brain` | Simulate, main area on Brain |
| `experiment-results` | Experiment, main area on Results |
| `experiment-playback` | Experiment, main area on Playback |
| `history` | The History panel open over Simulate |

- Each screen is a `.html` file and a `.png` of it.
- The `.html` files are static and self-contained: every style is inline, the pictures are inline SVG, and there is no script. Open one in a browser, or read it for exact sizes, spacing and colours. The tabs, the main-area switch and the History button link the files to each other.
- `tokens.css` lists the colours, fonts and sizes as CSS variables.
- The `.png` files are 1440 wide and were rendered where the IBM Plex fonts were not installed, so their text is in fallback fonts and a little wider than intended. The `.html` files load IBM Plex from Google Fonts.
- The mock is a picture of the layout and the content. It is not code to build on: the app's panels are to be written for the app, and the 3D views here are SVG drawings standing in for the three.js views.
- What in the mock is real data and what is a sample value: `../app-design.md`, section 5.
