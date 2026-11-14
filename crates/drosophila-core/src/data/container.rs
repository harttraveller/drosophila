//! The graph file container: a fixed header, a table of sections, then the sections.
//!
//! All integers are little-endian. Byte offsets from the start of the file:
//!
//! | Offset | Size | Field |
//! |---|---|---|
//! | 0 | 8 | magic, the ASCII bytes `DROSGRPH` |
//! | 8 | 4 | format version, `u32` |
//! | 12 | 4 | number of sections `k`, `u32` |
//! | 16 | 8 | number of neurons, `u64` |
//! | 24 | 8 | number of edges, `u64` |
//! | 32 | 8 | length of the whole file in bytes, `u64` |
//! | 40 | 8 | number of modulatory edges, `u64` |
//! | 48 | 16 | zero |
//! | 64 | 64 × k | section table |
//! | 64 + 64k | 32 | SHA-256 of every byte before this field |
//!
//! One section table entry:
//!
//! | Offset | Size | Field |
//! |---|---|---|
//! | 0 | 16 | tag: ASCII, padded with zero bytes |
//! | 16 | 8 | offset of the section from the start of the file, `u64` |
//! | 24 | 8 | length of the section in bytes, `u64` |
//! | 32 | 32 | SHA-256 of the section's bytes |
//!
//! Sections follow in table order. Each starts at the next multiple of 64 bytes after
//! the end of what precedes it, and the gaps are zero. The file ends with the last
//! byte of the last section. The layout is therefore fully determined by the section
//! contents, and every byte of the file is covered by a hash or required to be zero.
//!
//! The header hash covers the section hashes, so it identifies the whole file.

use std::ops::Range;
use std::path::Path;

use sha2::{Digest, Sha256};

use super::error::DataError;

/// The first eight bytes of every graph file.
pub const MAGIC: [u8; 8] = *b"DROSGRPH";
/// The format version this code writes and reads.
pub const FORMAT_VERSION: u32 = 2;
/// Every section starts on a multiple of this many bytes, so it can be memory-mapped
/// and read in place as an array of any primitive type.
pub const ALIGNMENT: usize = 64;

const FIXED_HEADER: usize = 64;
const ENTRY: usize = 64;
const TAG: usize = 16;
const HASH: usize = 32;

/// A SHA-256 digest.
pub type Hash = [u8; HASH];

/// The SHA-256 digest of `bytes`.
pub fn sha256(bytes: &[u8]) -> Hash {
    Sha256::digest(bytes).into()
}

/// A digest as 64 lower-case hexadecimal digits.
pub fn hex(hash: &Hash) -> String {
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn align_up(offset: usize) -> usize {
    offset.next_multiple_of(ALIGNMENT)
}

fn header_length(sections: usize) -> usize {
    FIXED_HEADER + ENTRY * sections + HASH
}

/// One named run of bytes to be written.
pub struct Section<'a> {
    pub tag: &'a str,
    pub bytes: &'a [u8],
}

/// Serialises a container. The result depends only on the arguments.
///
/// # Panics
///
/// Panics if a tag is empty, longer than 16 bytes, not printable ASCII, or repeated.
/// Tags are constants of this crate, so that is a programming error.
pub fn encode(
    neuron_count: u64,
    edge_count: u64,
    modulatory_count: u64,
    sections: &[Section<'_>],
) -> Vec<u8> {
    for (index, section) in sections.iter().enumerate() {
        assert!(valid_tag(section.tag.as_bytes()), "invalid section tag");
        assert!(
            sections[..index]
                .iter()
                .all(|other| other.tag != section.tag),
            "repeated section tag"
        );
    }
    let count = u32::try_from(sections.len()).expect("section count fits 32 bits");

    let mut offsets = Vec::with_capacity(sections.len());
    let mut end = header_length(sections.len());
    for section in sections {
        let start = align_up(end);
        offsets.push(start);
        end = start + section.bytes.len();
    }

    let mut out = Vec::with_capacity(end);
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&neuron_count.to_le_bytes());
    out.extend_from_slice(&edge_count.to_le_bytes());
    out.extend_from_slice(&(end as u64).to_le_bytes());
    out.extend_from_slice(&modulatory_count.to_le_bytes());
    out.resize(FIXED_HEADER, 0);
    for (section, &offset) in sections.iter().zip(&offsets) {
        let mut tag = [0u8; TAG];
        tag[..section.tag.len()].copy_from_slice(section.tag.as_bytes());
        out.extend_from_slice(&tag);
        out.extend_from_slice(&(offset as u64).to_le_bytes());
        out.extend_from_slice(&(section.bytes.len() as u64).to_le_bytes());
        out.extend_from_slice(&sha256(section.bytes));
    }
    let header_hash = sha256(&out);
    out.extend_from_slice(&header_hash);
    for (section, &offset) in sections.iter().zip(&offsets) {
        out.resize(offset, 0);
        out.extend_from_slice(section.bytes);
    }
    debug_assert_eq!(out.len(), end);
    out
}

fn valid_tag(tag: &[u8]) -> bool {
    !tag.is_empty() && tag.len() <= TAG && tag.iter().all(u8::is_ascii_graphic)
}

/// A container read into memory with every check passed.
#[derive(Debug)]
pub struct Container {
    neuron_count: u64,
    edge_count: u64,
    modulatory_count: u64,
    id: Hash,
    sections: Vec<(String, Range<usize>)>,
    bytes: Vec<u8>,
}

impl Container {
    /// Parses and verifies a container. `path` is only used in error messages.
    ///
    /// Refuses the file unless the magic and version match, the header hash and every
    /// section hash match, the layout is the canonical one and all padding is zero.
    pub fn decode(path: &Path, bytes: Vec<u8>) -> Result<Self, DataError> {
        let corrupt = |message: &str| DataError::corrupt(path, message);

        if bytes.len() < FIXED_HEADER || bytes[..8] != MAGIC {
            return Err(corrupt("it does not start with the graph file magic"));
        }
        let version = read_u32(&bytes, 8);
        if version != FORMAT_VERSION {
            return Err(DataError::Unsupported {
                path: path.to_path_buf(),
                message: format!(
                    "format version {version}; this build reads version {FORMAT_VERSION}"
                ),
            });
        }
        let count = read_u32(&bytes, 12) as usize;
        let neuron_count = read_u64(&bytes, 16);
        let edge_count = read_u64(&bytes, 24);
        let file_length = read_u64(&bytes, 32);
        let modulatory_count = read_u64(&bytes, 40);
        if bytes[48..FIXED_HEADER].iter().any(|&byte| byte != 0) {
            return Err(corrupt("reserved header bytes are not zero"));
        }

        let table_end = ENTRY
            .checked_mul(count)
            .and_then(|table| table.checked_add(FIXED_HEADER))
            .filter(|&end| end.checked_add(HASH).is_some_and(|end| end <= bytes.len()))
            .ok_or_else(|| corrupt("the section table runs past the end of the file"))?;
        let header_end = table_end + HASH;
        let id = sha256(&bytes[..table_end]);
        if bytes[table_end..header_end] != id {
            return Err(corrupt("the header hash does not match"));
        }
        if file_length != bytes.len() as u64 {
            return Err(corrupt(&format!(
                "the header says {file_length} bytes but the file has {}",
                bytes.len()
            )));
        }

        let mut sections: Vec<(String, Range<usize>)> = Vec::with_capacity(count);
        let mut end = header_end;
        for index in 0..count {
            let entry = &bytes[FIXED_HEADER + ENTRY * index..FIXED_HEADER + ENTRY * (index + 1)];
            let tag_length = entry[..TAG].iter().position(|&b| b == 0).unwrap_or(TAG);
            let (tag, tag_padding) = entry[..TAG].split_at(tag_length);
            if !valid_tag(tag) || tag_padding.iter().any(|&byte| byte != 0) {
                return Err(corrupt(&format!("section {index} has an invalid tag")));
            }
            let tag = String::from_utf8_lossy(tag).into_owned();
            if sections.iter().any(|(other, _)| *other == tag) {
                return Err(corrupt(&format!("section '{tag}' appears twice")));
            }
            let start = align_up(end);
            let offset = read_u64(entry, TAG);
            let length = read_u64(entry, TAG + 8);
            if offset != start as u64 {
                return Err(corrupt(&format!(
                    "section '{tag}' is at offset {offset}, expected {start}"
                )));
            }
            let stop = usize::try_from(length)
                .ok()
                .and_then(|length| start.checked_add(length))
                .filter(|&stop| stop <= bytes.len())
                .ok_or_else(|| {
                    corrupt(&format!("section '{tag}' runs past the end of the file"))
                })?;
            if bytes[end..start].iter().any(|&byte| byte != 0) {
                return Err(corrupt(&format!(
                    "padding before section '{tag}' is not zero"
                )));
            }
            if sha256(&bytes[start..stop]) != entry[TAG + 16..] {
                return Err(corrupt(&format!(
                    "the hash of section '{tag}' does not match"
                )));
            }
            sections.push((tag, start..stop));
            end = stop;
        }
        if end != bytes.len() {
            return Err(corrupt("there are bytes after the last section"));
        }

        Ok(Self {
            neuron_count,
            edge_count,
            modulatory_count,
            id,
            sections,
            bytes,
        })
    }

    /// The number of neurons recorded in the header.
    pub fn neuron_count(&self) -> u64 {
        self.neuron_count
    }

    /// The number of edges recorded in the header.
    pub fn edge_count(&self) -> u64 {
        self.edge_count
    }

    /// The number of modulatory edges recorded in the header.
    pub fn modulatory_count(&self) -> u64 {
        self.modulatory_count
    }

    /// The header hash, which identifies the whole file.
    pub fn id(&self) -> &Hash {
        &self.id
    }

    /// The bytes of the section with this tag, if the file has one.
    pub fn section(&self, tag: &str) -> Option<&[u8]> {
        self.sections
            .iter()
            .find(|(name, _)| name == tag)
            .map(|(_, range)| &self.bytes[range.clone()])
    }

    /// The tags of every section, in file order.
    pub fn tags(&self) -> impl Iterator<Item = &str> {
        self.sections.iter().map(|(tag, _)| tag.as_str())
    }
}

fn read_u32(bytes: &[u8], offset: usize) -> u32 {
    let mut raw = [0u8; 4];
    raw.copy_from_slice(&bytes[offset..offset + 4]);
    u32::from_le_bytes(raw)
}

fn read_u64(bytes: &[u8], offset: usize) -> u64 {
    let mut raw = [0u8; 8];
    raw.copy_from_slice(&bytes[offset..offset + 8]);
    u64::from_le_bytes(raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Vec<u8> {
        encode(
            3,
            4,
            5,
            &[
                Section {
                    tag: "first",
                    bytes: &[1, 2, 3, 4, 5],
                },
                Section {
                    tag: "empty",
                    bytes: &[],
                },
                Section {
                    tag: "sixteen_byte_tag",
                    bytes: &[9; 100],
                },
            ],
        )
    }

    fn decode(bytes: Vec<u8>) -> Result<Container, DataError> {
        Container::decode(Path::new("test.graph"), bytes)
    }

    #[test]
    fn round_trips() {
        let bytes = example();
        // Header 64 + 3 * 64 + 32 = 288, so sections start at 320, 384 and 384.
        assert_eq!(bytes.len(), 484);
        let container = decode(bytes.clone()).unwrap();
        assert_eq!(container.neuron_count(), 3);
        assert_eq!(container.edge_count(), 4);
        assert_eq!(container.modulatory_count(), 5);
        assert_eq!(container.section("first"), Some(&[1, 2, 3, 4, 5][..]));
        assert_eq!(container.section("empty"), Some(&[][..]));
        assert_eq!(container.section("sixteen_byte_tag"), Some(&[9; 100][..]));
        assert_eq!(container.section("missing"), None);
        assert_eq!(
            container.tags().collect::<Vec<_>>(),
            ["first", "empty", "sixteen_byte_tag"]
        );
        assert_eq!(container.id(), &sha256(&bytes[..256]));
    }

    #[test]
    fn encoding_is_deterministic() {
        assert_eq!(example(), example());
    }

    #[test]
    fn refuses_a_change_to_any_byte() {
        let good = example();
        for index in 0..good.len() {
            let mut bad = good.clone();
            bad[index] ^= 0x01;
            assert!(decode(bad).is_err(), "a flip of byte {index} was accepted");
        }
    }

    #[test]
    fn refuses_a_truncated_or_extended_file() {
        let good = example();
        for length in 0..good.len() {
            assert!(decode(good[..length].to_vec()).is_err());
        }
        let mut longer = good;
        longer.push(0);
        assert!(decode(longer).is_err());
    }

    #[test]
    fn reports_an_unknown_version_as_unsupported() {
        let mut bytes = example();
        bytes[8] = 1;
        assert!(matches!(decode(bytes), Err(DataError::Unsupported { .. })));
    }

    #[test]
    fn accepts_a_container_with_no_sections() {
        let container = decode(encode(0, 0, 0, &[])).unwrap();
        assert_eq!(container.tags().count(), 0);
    }
}
