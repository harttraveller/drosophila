---
kind: source
key: mckenzie-smith-2025
title: "Capturing continuous, long timescale behavioral changes in Drosophila melanogaster postural data"
authors: McKenzie-Smith GC, Wolf SW, Ayroles JF, Shaevitz JW
year: 2025
journal: PLoS Comput Biol 21(2):e1012753
doi: 10.1371/journal.pcbi.1012753
stage: partial
text: paper/PMC11813078.md
conditions: Male iso-KH11 (w1118 background) D. melanogaster, 2 to 3 days old at the start, alone in 25 mm by 1.5 mm arenas on 10% sucrose 1.5% agarose, 12 h light and 12 h dark, about 27 to 31 °C; followed for 4 to 8 days at 100 frames a second by video (SLEAP body tracks, unsupervised behaviour labels). 47 flies. No neural recording.
read: 2026-11-20, for the model's footing; the whole text of the transcription (Abstract, Results and discussion, Conclusion, Methods); no figure or supplementary file looked at; from the publisher's XML.
---
Forty-seven male flies were each filmed alone for 4 to 8 days, and the body tracks were sorted into seven behaviours by an unsupervised method. The time budget of those behaviours is followed across the hours of the day and the days of the experiment. Only behaviour was measured, so the claims bear on what a fly left alone does with its time, not on the nervous system directly.

## Conditions

- Animal: *Drosophila melanogaster*, the inbred iso-KH11 wild type (w1118 background), males only, reared at 25 °C and 60% humidity on a 12 h light and 12 h dark cycle, put in the arenas at 2 to 3 days old (CO2 to distribute them).
- Arena: a cylinder 25 mm across and 1.5 mm high above 3 mm of food (10% sucrose, 1.5% agarose, no protein); walls and top coated with Sigmacote. One fly to a chamber, four to a camera. Flight is not possible.
- Light: 12 h visible light (about 6500 lux) and 12 h dark (under 6 lux), lights on at ZT 0; constant infrared light from above.
- Temperature: about 28 to 29 °C by day (experiments 1 and 2) or 30 to 31 °C (experiments 3 and 4), about 27 °C at night; humidity was logged (low, by the authors' account); the numbers are in a supplementary figure that was not read.
- Imaging: 100 frames a second, 28.25 pixels/mm, 1 ms exposure, from below. 5,584 fly-hours in all; death on average after about 119 h; half the flies were dead by day 5.
- Tracking: 14 points by SLEAP (mean localisation error under 0.1 mm); behaviours by MotionMapper-style clustering of wavelet or Lomb-Scargle spectra; a minimum bout of 5 frames.
- Only times when the fly was on the floor of the arena were analysed.
- Not stated: the number of flies in each experiment, from the text alone (there are four experiments; 47 in all).
- No neural activity was recorded.

## Claims

- Individual male flies left alone in a small featureless arena with food spent more time idle in the dark hours, and more time in locomotion and grooming in the light hours. ^c01
    - kind:: observation
    - where:: Results and discussion, "Daily and lifelong patterns of behavior"; Fig 1E
    - quote:: "we see a distinct diurnal pattern of behavior with higher levels of idle during the dark hours, and more locomotion and grooming during the light hours (Fig 1E)"
    - about:: [[spontaneous behaviour]]
    - note:: Behaviour only; no neural recording. Arena 25 mm across and 1.5 mm high, flies at about 27 to 31 °C.
    - bears-on:: [[Q016 resting state|Q016]]
- Hind grooming and wing grooming made up a significant part of daytime grooming and were almost absent in the dark hours, while fore grooming occurred at comparatively larger levels in both day and night. ^c02
    - kind:: observation
    - where:: Results and discussion, "Daily and lifelong patterns of behavior"; Fig 1E
    - quote:: "hind and wing grooming make up a significant portion of day-time grooming behaviors, but are almost eliminated during dark hours"
    - quote:: "fore grooming, which occurs at comparatively larger levels during the day and night hours"
    - about:: [[spontaneous behaviour]]
- Locomotion and grooming rose in the hours before lights on and before lights off, and the first hour after lights on was the most distinct hour of the day, with more locomotion and grooming than any other. ^c03
    - kind:: observation
    - where:: Results and discussion, "Daily and lifelong patterns of behavior"
    - quote:: "The first hour after the lights turn on is particularly distinct from all other hours, with higher levels of locomotion and grooming."
    - quote:: "The locomotion and grooming behavior components increase in the hours leading up to lights on and lights off"
    - about:: [[spontaneous behaviour]]
    - note:: The authors read the rise before the light change as anticipation, a circadian effect; see the next claim.
    - bears-on:: [[Q016 resting state|Q016]]
- The authors read the rise in activity before the light changes, and the first hour after dawn, as driven from inside the fly and not as a reaction to the light. ^c04
    - kind:: interpretation
    - where:: Results and discussion, "Principal component 2 describes the hour after lights on"; "Locomotion speed ... has a daily pattern"
    - quote:: "implying that the distinct behaviors of the hour just after dawn are driven internally, rather than appearing as a reaction to the light stimulus"
    - quote:: "flies are modulating their movement speed in response to internal cues, rather than only as a startle response or some other reaction to lights on"
    - about:: [[spontaneous behaviour]]
    - note:: No manipulation of the clock or the light was made; the reading rests on the rise before lights on.
    - bears-on:: [[Q016 resting state|Q016]]
- In the first experimental day, flies took about 2 h after lights off to settle into their night state of high idle and low locomotion, and showed little siesta and no noticeable evening peak. ^c05
    - kind:: observation
    - where:: Results and discussion, "Day 1 flies show a strong diurnal behavior pattern with a unique hour after dawn"
    - quote:: "In the evening after lights off, the flies take  ~ 2 h to settle into their characteristic high idle, low locomotion night state. Flies on Day 1 show little in the way of a siesta, and no noticeable evening peak of activity."
    - about:: [[spontaneous behaviour]]
- The flies had no strong midday siesta. ^c06
    - kind:: observation
    - where:: Results and discussion, "Daily and lifelong patterns of behavior"
    - quote:: "The flies in our experiment lack the strong ‘siesta’ (low activity levels midday) that other work has found."
    - about:: [[spontaneous behaviour]]
    - note:: The authors suggest the cause may be the raised daytime temperature (about 28 to 31 °C) that adds a temperature cycle to the light cycle, or the high resolution of the data, which counts small movements as grooming or steps that coarser methods count as idle. Not tested.
    - bears-on:: [[Q016 resting state|Q016]]
- The time budget of the seven stereotyped behaviours was held roughly constant for the first 3 days of the experiment; from day 4 the idle share rose as flies weakened and began to die. ^c07
    - kind:: observation
    - where:: Results and discussion, "Flies show behavior and spatial preference changes after Day 3"; Fig 1F
    - quote:: "The behavioral composition remained relatively constant across the first 3 days of the experiment, but starting at Day 4 the idle component began to increase (Fig 1F)."
    - about:: [[spontaneous behaviour]]
    - note:: The flies were on sucrose-agarose with no protein, at raised temperature and low humidity, and all died within 8 days.
    - bears-on:: [[Q016 resting state|Q016]]
- About 15% of all time points were of unstereotyped postural dynamics, not any of the seven named behaviours. ^c08
    - kind:: measurement
    - where:: Results and discussion, "Continuous recording of high resolution behavior data"
    - quote:: "~ 15% of all time points represent unstereotyped postural dynamics"
    - about:: [[spontaneous behaviour]]
    - note:: The 15% comes from the authors' clustering of the leg and body tracks (MotionMapper, UMAP), so it depends on how the behaviours were separated.
- Seven behaviours were defined from tracked body points: idle, proboscis extension, fore grooming, hind grooming, wing grooming, locomotion and altered locomotion (slipping or limping). ^c09
    - kind:: definition
    - where:: Results and discussion, "Continuous recording of high resolution behavior data"
    - quote:: "idle, proboscis extension, fore grooming (of the eyes or forelegs), hind-grooming (of the abdomen or hindlegs), wing grooming, locomotion, and altered locomotion (often involving slipping or limping)"
    - about:: [[spontaneous behaviour]]
    - note:: Defined by clusters in a two-dimensional embedding of the power spectra of the 14 tracked points, with a minimum bout of 5 frames (about 0.05 s); not a count of anything neural.
- Proboscis extension made up less than 1% of all time points; its bouts lasted about 3 s at night and about 2 s in the day. ^c10
    - kind:: measurement
    - where:: Results and discussion, "Flies have longer bouts of proboscis extension during dark hours"; Fig 3D
    - quote:: "Proboscis extension comprises a very small fraction of our data, less than 1% of the overall behaviors across all time points."
    - quote:: "flies typically stay in the proboscis extension state for about three seconds during night bouts, and about two seconds during day bouts"
    - about:: [[spontaneous behaviour]]
    - note:: The method does not tell feeding extensions from extensions during sleep. Values are read from the authors' text, not from the figure.
- Proboscis extension bouts were longer at night and shorter by day, with no notable peaks in the morning or evening. ^c11
    - kind:: observation
    - where:: Results and discussion, "Flies have longer bouts of proboscis extension during dark hours"
    - quote:: "we do not see notable peaks of extensions in the morning and evening, but instead a more general trend of longer bouts at night and shorter bouts during the day"
    - about:: [[spontaneous behaviour]]
- The authors suggest that the longer proboscis extensions at night may be a deep sleep state, and that shorter bouts across days may mean less deep sleep. ^c12
    - kind:: interpretation
    - where:: Results and discussion, "Flies have longer bouts..."; Conclusion
    - quote:: "we hypothesize that the increased bout duration during night hours is associated with a deep sleep mode that flies are achieving more frequently at night"
    - about:: [[spontaneous behaviour]]
    - note:: A hypothesis; the study cannot separate sleep extensions from feeding extensions.
- Walking speed in the locomotion state peaked around each change in lighting, with a rise before lights on and a gradual fall after lights off. ^c13
    - kind:: observation
    - where:: Results and discussion, "Locomotion speed, in addition to the fraction of time in locomotion, has a daily pattern"; Fig 3E
    - quote:: "has peaks around each change in lighting conditions, along with anticipatory increases, particularly for lights on (Fig 3E)"
    - about:: [[spontaneous behaviour]]
    - note:: The speed is that of the thorax while the fly is in the locomotion state, as a mean over a 5-frame rolling window; no value is printed in the text.
- The daily pattern of walking speed does not match the daily pattern of time spent in locomotion. ^c14
    - kind:: observation
    - where:: Results and discussion, "Locomotion speed, in addition to the fraction of time in locomotion, has a daily pattern"
    - quote:: "The pattern of locomotion speed does not exactly match the pattern of time spent in locomotion"
    - about:: [[spontaneous behaviour]]
    - note:: The authors suggest that speed and time in locomotion may be set by different internal controls; not tested.
- Locomotion speed stayed steady through day 3 and then fell with age, while the fraction of time in locomotion did not rise, so overall locomotor activity was unchanged for 3 days and fell afterwards. ^c15
    - kind:: observation
    - where:: Results and discussion, "Proboscis bout length and locomotion speed decline with age"; Fig 4C
    - quote:: "the average locomotion speed remained steady through Day 3 and then began decreasing with age (Fig 4C)"
    - quote:: "overall ‘locomotion activity’, comparable to traditional activity counts, does not appreciably change over the first 3 days of the experiment after which there is a decline"
    - about:: [[spontaneous behaviour]]
- Proboscis bout duration decreased steadily through day 3 and then plateaued. ^c16
    - kind:: observation
    - where:: Results and discussion, "Proboscis bout length and locomotion speed decline with age"; Fig 4B
    - quote:: "proboscis bout duration decreased steadily through Day 3 and then plateaued (Fig 4B)"
    - about:: [[spontaneous behaviour]]
- The difference in behaviour between day and night, measured on the first principal component of the behaviour composition, fell steadily over the days of the experiment, beginning on day 2. ^c17
    - kind:: observation
    - where:: Results and discussion, "Day/night behavioral differences lessen as flies weaken and die"; Fig 2C
    - quote:: "We find that the strength of this signal decreases steadily over days in the experiment (Fig 2C)."
    - quote:: "the difference between day and night behaviors starts decreasing on Day 2"
    - about:: [[spontaneous behaviour]]
    - note:: The authors compare this with the weakening of sleep and wake cycles with age in another study (their ref 8); that is a lead, not a claim.
- The hour after lights on kept its distinct behaviour (more grooming and locomotion) for the first 3 days and then fell onto the main day-night axis from day 4. ^c18
    - kind:: observation
    - where:: Results and discussion, "The unique hour after dawn persists through Day 3"; Fig 4A
    - quote:: "Starting at Day 4, however, the hour after dawn components begin falling onto PC1, and are much more similar to other time points."
    - about:: [[spontaneous behaviour]]
- Grooming was enriched during the day and peaked in the hour after lights on; of the three grooming kinds, fore grooming took most time, then hind, then wing. ^c19
    - kind:: observation
    - where:: Results and discussion, "Grooming behaviors are enriched during the day, particularly in the morning"; Fig 3C
    - quote:: "we observe that flies spend the most time grooming their fore limbs and eyes, with a lower proportion of time spent in hind grooming and wing grooming"
    - quote:: "We find that grooming behaviors peak in the hour after lights on"
    - about:: [[spontaneous behaviour]]
    - note:: Unperturbed flies; the authors say the order agrees with a hierarchy found in dust-perturbed flies (their ref 40, a lead).
- Flies spent more of their time in locomotion near the edge of the arena and more in idle near the centre. ^c20
    - kind:: observation
    - where:: Results and discussion, "Flies show behavior and spatial preference changes after Day 3"; S8B Fig
    - quote:: "flies spend an increased fraction of time in locomotion near the edge of the arena and an increased fraction in idle near the center of the arena"
    - about:: [[spontaneous behaviour]]
    - note:: S8B Fig itself was not read.
- Flies spent about 5% of the time oriented sideways with their feet on the arena walls. ^c21
    - kind:: measurement
    - where:: Methods, "Edge detection"
    - quote:: "there is a small proportion of time ( ~ 5%) when they are oriented sideways with respect to the cameras with their tarsi on the walls of the arenas"
    - about:: [[spontaneous behaviour]]
    - note:: This depends on a 25 mm by 1.5 mm arena with walls coated to discourage climbing.
- The share of time near the arena edge fell after day 3; the authors say this might be an artefact of the rise in idle rather than a change in exploration. ^c22
    - kind:: observation
    - where:: Results and discussion, "Flies show behavior and spatial preference changes after Day 3"
    - quote:: "Flies also show a reduction in the propensity to spend more time near the edge of the arena rather than the center after the first 3 days of the experiment"
    - quote:: "Thus the decline in time spent near the edge of the arena across days could be an artifact of the general increase in time spent in the idle state."
    - about:: [[spontaneous behaviour]]
- Flies lived at 28 to 29 °C by day in experiments 1 and 2 and 30 to 31 °C by day in experiments 3 and 4, and at about 27 °C at night in all four; the room's controls added about 1 °C of change with a period of about 1 h. ^c23
    - kind:: measurement
    - where:: Results and discussion, "Continuous recording..."; Methods, "Temperature and humidity"
    - quote:: "daytime temperature levels varying between different experiments ( ~ 28–29 ∘C for experiments 1–2, and  ~  30–31 ∘C for experiments 3–4) and nighttime temperatures settling to  ~ 27 ∘C for all experiments"
    - quote:: "leading to ~1 ∘ C temperature fluctuations with a period of  ~ 1 h"
    - about:: [[spontaneous behaviour]]
    - note:: The authors say these temperatures are higher than usual, are due to the infrared back light, and can activate heat shock proteins; behaviour here is the joint effect of light and temperature.

## Leads

- Peaks of activity near lights on and lights off, anticipating the change, and control of the morning and evening peaks by different clock neurons: Grima B, Chélot E, Xia R, Rouyer F. Nature 2004;431:869 (their ref 7), and Stoleru D, Peng Y, Agosto J, Rosbash M. Nature 2004;431:862 (their ref 36).
- Weakening of the sleep and wake cycle with age: Koh K et al. PNAS 2006;103:13843 (their ref 8).
- Spontaneous grooming under circadian control, and "micromovements" in the day: Qiao B et al. eLife 2018;7:e34497 (their ref 16) and Geissmann Q et al. Sci Adv 2019;5:eaau9253 (their ref 17).
- Deep sleep with proboscis extension: van Alphen B et al. Sci Adv 2021;7 (their ref 42).
- Grooming hierarchy: Seeds AM et al. eLife 2014;3:e02951 (their ref 40).
- The time spent idle in ageing males in a more natural paradigm: Overman KE et al. PLoS Comput Biol 2022;18:e1009867 (their ref 15).
- Supplementary figures S1 to S9 and S1 Table (environment, temperature and humidity, spatial preference) were not given; S8 Fig (behaviours against place in the arena) and S9 Fig (temperature) bear on the matter.

## Files

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1371/journal.pcbi.1012753
- Directory: paper/
    - `PMC11813078.xml`: the full text as JATS XML, from Europe PMC. Open access, CC BY.
    - `PMC11813078.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`: seven inline formulas, the legends of four figures. Every caption of the XML is in it.
    - `journal.pcbi.1012753.pdf`: the journal's PDF (20 pages). For the figures.
- Not compared with the PDF.

### Supplementary files (the journal's)

- `data/pcbi.1012753.s001.pdf`: S1 Table, the metadata of the data collected.
- `data/pcbi.1012753.s002.pdf` to `…s010.pdf`: S1 to S9 Figs.
- None was transcribed or opened.

### Repo

- Link: https://github.com/shaevitz-lab/long-timescale-analysis
- Commit: 45f0673c9ac9ea709cace5e9d69a1fd5e7bf9ebb (2026-02-03)
- Directory: repo/long-timescale-analysis/ (78 MB)
- No licence file. Not run.

### Data: the deposit, which is the thing the index wants

- Link: https://doi.org/10.34770/1sab-8845 (Princeton's data repository; by the index, one HDF5 file per fly with tracked body parts, behaviour labels, temperature, humidity and lights, and cropped videos, for 47 flies of up to seven days each)
- The repository's page answers a plain fetch with a check for a browser ("Verifying connection"), and its files are handed out one by one through Globus, so the fetching is the user's. By the user, the per-fly `.h5` files alone are 100 GB or more.
- **Fetched in part by the user, file by file, 2026-11-17: 18 flies of the paper's 47.** The user stopped there (about half of the `.h5` files, the rest being as much again). In `data/princeton-1sab-8845/`, one file a fly:
    - `20220217_cam1_flid1.h5` to `flid4.h5`, `20220217_cam2_flid5.h5` to `flid8.h5`, `20220217_cam3_flid9.h5` to `flid12.h5`, `20220217_cam4_flid13.h5` to `flid15.h5` (the fifteen flies of the first experiment), and `20220313_cam3_flid16.h5` to `flid18.h5` (three of the second);
    - 56.9 GB together, 2.0 to 4.5 GB each; the recordings run from 75 to 187 hours a fly, 2,170 hours in all.
    - Each of the 18 was opened and its labels and tracks read at their first and last frames, so none is cut short. No checksum was to be had.
- Five more files that had been cut short by stopped downloads (flies 19 to 23 of the second experiment, which could not be opened) were deleted on 2026-11-17 at the user's word. The folder holds the 18 whole files and nothing else.
- Not fetched: the files of the other flies and the videos. The repository's `data/data-index-per-fly.csv` (in `repo/`) lists every fly with its file, well and time of death (68 rows).
- What a file holds, from `20220217_cam1_flid2.h5` (80 hours at 99.96 frames a second, 28,788,480 frames):
    - `behaviors` (one label a frame; 0.7 MB stored) and `behavior_names`: unstereotyped, idle, proboscis extension, fore groom, hind groom, wing groom, altered locomotion, locomotion, on edge;
    - `on_edge`, `temperature`, `relative_humidity` (a value a frame; about 1 MB together);
    - `seconds_elapsed` (128 MB);
    - `tracks` (x and y of 14 body points a frame; 2.0 GB) and `node_names`;
    - attributes: frame rate, start time, lights on and off, arena centre, video quadrant.
- **The time budget the index wants needs only the labels**, under 2 MB a fly; the body-point tracks are nearly all of each file. The tracks are kept as they come; they are not needed for the time budget.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/pcbi.1012753.s001.pdf` → `pcbi.1012753.s001.md` beside it: 1,540 characters from 1 pages.
- `data/pcbi.1012753.s002.pdf` → `pcbi.1012753.s002.md` beside it: 820 characters from 1 pages; 2 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: the one page, by a helper. Two units: all right as they stood; nothing changed.
- `data/pcbi.1012753.s003.pdf` → `pcbi.1012753.s003.md` beside it: 396 characters from 1 pages.
- `data/pcbi.1012753.s004.pdf` → `pcbi.1012753.s004.md` beside it: 589 characters from 1 pages.
- `data/pcbi.1012753.s005.pdf` → `pcbi.1012753.s005.md` beside it: 292 characters from 1 pages.
- `data/pcbi.1012753.s006.pdf` → `pcbi.1012753.s006.md` beside it: 655 characters from 1 pages.
- `data/pcbi.1012753.s007.pdf` → `pcbi.1012753.s007.md` beside it: 238 characters from 1 pages.
- `data/pcbi.1012753.s008.pdf` → `pcbi.1012753.s008.md` beside it: 421 characters from 1 pages.
- `data/pcbi.1012753.s009.pdf` → `pcbi.1012753.s009.md` beside it: 369 characters from 1 pages.
- `data/pcbi.1012753.s010.pdf` → `pcbi.1012753.s010.md` beside it: 609 characters from 1 pages.
