## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/ncomms5560
- By Europe PMC's record: Automated monitoring and quantitative analysis of feeding behaviour in Drosophila. *Nature communications*, 2014. Open access: yes, licence cc by-nc-sa.
- Directory: paper/
    - `PMC4143931.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC4143931.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 6 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `ncomms5560.pdf`: the journal's PDF, from https://www.nature.com/articles/ncomms5560.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 16 files, 1.4 MB. 14 are images (the article's figures among them).
- The other files: `ncomms5560-s1.pdf`, `ncomms5560-s2.mov`.

### Data and code

- The article's own statement, as the file has it: "Hardware design, FPGA code and data acquisitionPCBs were designed in Eagle CAD software (CadSoft). The PCB production was done by Eurocircuits ( http://www.eurocircuits.com/). Fly arenas were designed in Inkscape ( www.inkscape.org) and cut on a laser cutter (Epilog) from transparent 3 mm acrylic. FPGA code was written in VHDL using Quartus 2 web edition software (Altera Corporation).The feeding sensor uses the principle of capacitive proximity sensing, and is based on the AD7150 integrated circuit, with a resolution of 1.0 fF. There are two electrodes per sensor, the outer ‘fly’ electrode 1 and the inner ‘food’ electrode 2. The electrode assembly is constructed as a two-sided PCB, where the outer electrode is a foil trace and the inner electrode is a through-plated via. The outer electrode consists of an annular trace with an outer diameter of 10 mm and an inner diameter of 3 mm. The inner electrode has a diameter of 1.75 mm, and is accessed using a trace on the bottom side of the PCB. The AD7150 uses two sense signals per channel, an excitation output and a capacitive input. The excitation output connects to the outer electrode, and the capacitance input connects to the inner electrode. Each integrated circuit contains two sensing channels. We use both to monitor two neighbouring feeding sensors per chip in each arena.To increase experimental throughput, thirty-two dual-channel behavioural arenas are connected via I2C serial interface to a multiplexer based on the Altera Cyclone IV EP4CE22F17C6N FPGA (as part of a Terasic DE0-Nano board). The multiplexer communicates with each AD7150 in a round-robin fashion, and makes the readings available through a FTDI serial USB interface. To acquire the streamed capacitance data, we developed a package for the Bonsai data stream processing framework53 (available at https://bitbucket.org/horizongir/bonsai.neuro). We also used Bonsai to simultaneously acquire data from video capture devices. For all the analyses, we used a capacitance signal acquired at 100 Hz.All subsequent signal processing and data analysis steps were done in Matlab (Mathworks).Hardware designs and software are available at http://www.flypad.pt."
- http://www.eurocircuits.com/: named in the statement; not fetched.
- http://www.inkscape.org: named in the statement; not fetched.
- https://bitbucket.org/horizongir/bonsai.neuro: named in the statement; not fetched.
- http://www.flypad.pt: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/ncomms5560-s1.pdf` → `ncomms5560-s1.md` beside it: 416 characters from 1 pages.
