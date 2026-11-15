//! The layout of a snapshot, pinned by a file the frontend's own test reads.
//!
//! `fixtures/snapshot-v2.bin` is a snapshot made here from the numbers below,
//! and `fixtures/snapshot-v2.json` says where its sections are and what a
//! reader must find in them. The frontend's test decodes the same bytes by the
//! same description. To write both again after a change to the layout, run
//! this test with `DROSOPHILA_WRITE_FIXTURES=1`, and raise the version.

use std::path::Path;

use drosophila_app_backend::session::{
    FLY, HEADER, Header, MAGIC, PART, THING, VERSION, encode, layout,
};
use serde_json::json;

#[test]
fn a_snapshot_is_laid_out_as_the_fixture_says() {
    let header = Header {
        tick: 7412,
        structure: 3,
        seconds: 148.24,
        factor: 0.42,
        compute_ms: 2.38,
        spikes: 676_000.0,
        dropped: 5,
        flags: 0b1001,
        pace: -1.0,
    };
    let flies: Vec<f32> = (0..FLY.len())
        .map(|index| index as f32 * 0.5 - 1.0)
        .collect();
    let things = [1.0, 2.0, 3.0, 0.93, -4.0, 5.5, 0.0, f32::NAN];
    let acted = [0.51, -0.04, 0.0];
    let gauges = [41.0, 38.5, 0.0, 0.0, 0.0, 12.25];
    let sensed = [0.62, 0.58, 0.0, 1.0];
    // Two parts of a body: one where it is put, one turned a quarter about z.
    let parts = [
        1.5, -2.0, 1.25, 1.0, 0.0, 0.0, 0.0, //
        1.75, -1.5, 1.0, 0.70710677, 0.0, 0.0, 0.70710677,
    ];
    let bytes = encode(
        &header,
        [&flies, &things, &acted, &gauges, &sensed, &parts],
        1,
        2,
    );
    let sections = layout(1, 2, acted.len(), 2, sensed.len(), 2);

    assert_eq!(bytes.len(), HEADER + 4 * (12 + 8 + 3 + 6 + 4 + 14));
    assert_eq!(bytes[0..4], MAGIC.to_le_bytes());
    assert_eq!(sections[0].offset, HEADER);
    assert_eq!(
        sections
            .iter()
            .map(|section| section.name)
            .collect::<Vec<_>>(),
        ["flies", "things", "acted", "gauges", "sensed", "parts"]
    );
    let read = |name: &str| -> Vec<f32> {
        let section = sections
            .iter()
            .find(|section| section.name == name)
            .unwrap();
        bytes[section.offset..section.offset + section.count * section.width * 4]
            .chunks_exact(4)
            .map(|four| f32::from_le_bytes(four.try_into().unwrap()))
            .collect()
    };
    assert_eq!(read("flies"), flies);
    assert_eq!(read("acted"), acted);
    assert_eq!(read("gauges"), gauges);
    assert_eq!(read("parts"), parts);
    assert!(read("things")[7].is_nan());

    // An absent amount is written as null: JSON has no NaN.
    let expected = json!({
        "magic": MAGIC,
        "version": VERSION,
        "header": HEADER,
        "sections": sections.iter().map(|section| json!({
            "name": section.name,
            "offset": section.offset,
            "count": section.count,
            "width": section.width,
        })).collect::<Vec<_>>(),
        "expect": {
            "tick": header.tick,
            "structure": header.structure,
            "seconds": header.seconds,
            "factor": header.factor,
            "compute_ms": header.compute_ms,
            "spikes": header.spikes,
            "dropped": header.dropped,
            "running": true,
            "ended": false,
            "failed": false,
            "fast": true,
            "pace": header.pace,
            "flies": [flies],
            "things": [[1.0, 2.0, 3.0, 0.93_f32], [-4.0, 5.5, 0.0, null]],
            "acted": acted,
            "gauges": [[41.0, 38.5, 0.0], [0.0, 0.0, 12.25]],
            "sensed": sensed,
            "parts": [parts[..7], parts[7..]],
        },
        "fly_fields": FLY,
        "thing_fields": THING,
        "part_fields": PART,
    });
    let text = serde_json::to_string_pretty(&expected).unwrap() + "\n";
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    if std::env::var_os("DROSOPHILA_WRITE_FIXTURES").is_some() {
        std::fs::write(folder.join("snapshot-v2.bin"), &bytes).unwrap();
        std::fs::write(folder.join("snapshot-v2.json"), &text).unwrap();
    }
    assert_eq!(
        std::fs::read(folder.join("snapshot-v2.bin")).unwrap(),
        bytes,
        "the layout changed: raise the version and write the fixtures again"
    );
    assert_eq!(
        std::fs::read_to_string(folder.join("snapshot-v2.json")).unwrap(),
        text
    );
}
