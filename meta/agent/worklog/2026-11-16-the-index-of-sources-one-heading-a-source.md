# The index of sources: one heading a source (2026-11-16)

The user asked for `meta/research/review/index.md` to be laid out so that each thing to fetch is a heading with a box and everything about it under it, and so that nothing has to be ticked twice ("Start here" repeated 42 entries that were also in their sections).

## What was done

- **Each source is one heading with one box** (`#### [ ] Key`), with its citation, link and access, "Data and code", folder, priority and kind, and "For:" under it. 590 headings.
- **"Start here" holds its sources in full**, in the order they had, and they are not repeated in their sections. Each says which section it came from, and each sub-area of a section has one line in italics naming what of it is listed elsewhere on the page (no box, no link).
- **Ten datasets and repositories that belong to an article are inside that article's entry** ("Also fetch, into the same folder"), as the user stored the first one (`zhao-2025`): 2025malecns repository (Berg 2026), FlyWire v783 connectivity (Dorkenwald 2024), flywire_annotations (Schlegel 2024), BANC v888 data (Bates 2026), Eye map micro-CT data (Zhao 2025), flyvis (Lappalainen 2024), BABAM and Fly Bowl data (Robie 2017), Aimon 2023 data (Aimon 2023), DANDI 000727 (Brezovec 2024), DoOR database (Münch 2016). So 600 sources stand under 590 headings. Three of the ten were "Start here" items in their own right; their article took their place there (41 headings under "Start here" where there were 42 lines).
- The "Data and code" lines of those articles were rewritten to drop "next entry" and the link now given under "Also fetch". Zhao 2025's gained the deposit of H2 recordings the user found when fetching.
- **Zhao 2025 is ticked**: its folder is in place and was looked at earlier today.
- The last section ("Not found: can you find these?") is unchanged: a list with boxes, since those are things to look for and not things with a link to fetch.

## How

A script in the session's scratch folder read the page as it stood (after the user's own edit that added boxes to "Start here" and after no box had been ticked) and wrote the new one. Checked against the old page: all 600 links and citations present, all 600 "For:" lines present, every "Start here" reason present, 590 link lines with none repeated, no heading repeated, no sub-area left empty, the last section identical.

## To know later

- The generator that first wrote the page (from the searches' lists) no longer matches its layout. From here the page is edited by hand; a new source is a new `####` heading in its sub-area.
- Folder names of the ten folded sources are gone from the page: they go in the article's folder.

No code changed; checks not run.
