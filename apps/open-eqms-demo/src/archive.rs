//! Reading what office documents and PDF files are packed with: deflate (RFC 1951), its zlib
//! wrapping (RFC 1950) and the zip container. Only reading, written here so that no
//! dependency is needed.

/// The most a single part may unpack to: a small file must not fill the memory.
pub const MOST_UNPACKED: usize = 64 * 1024 * 1024;
/// The most all the parts read from one zip file may unpack to, also when one part is read
/// again and again.
const MOST_IN_ALL: usize = 2 * MOST_UNPACKED;

struct Bits<'a> {
    data: &'a [u8],
    at: usize,
    held: u32,
    count: u32,
}

impl Bits<'_> {
    fn take(&mut self, wanted: u32) -> Option<u32> {
        while self.count < wanted {
            self.held |= u32::from(*self.data.get(self.at)?) << self.count;
            self.at += 1;
            self.count += 8;
        }
        let value = self.held & ((1u32 << wanted) - 1);
        self.held >>= wanted;
        self.count -= wanted;
        Some(value)
    }
}

/// A canonical Huffman code: how many codes of each length, and the symbols in code order.
struct Huffman {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    fn new(lengths: &[u8]) -> Self {
        let mut counts = [0u16; 16];
        for &length in lengths {
            counts[usize::from(length & 15)] += 1;
        }
        counts[0] = 0;
        let mut next = [0usize; 16];
        for length in 1..16 {
            next[length] = next[length - 1] + usize::from(counts[length - 1]);
        }
        let mut symbols = vec![0u16; lengths.len()];
        for (symbol, &length) in lengths.iter().enumerate() {
            if length > 0 {
                let slot = &mut next[usize::from(length & 15)];
                if let Some(place) = symbols.get_mut(*slot) {
                    *place = symbol as u16;
                }
                *slot += 1;
            }
        }
        Self { counts, symbols }
    }

    fn decode(&self, bits: &mut Bits) -> Option<u16> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for length in 1..16 {
            code |= bits.take(1)? as i32;
            let count = i32::from(self.counts[length]);
            if code - first < count {
                return self.symbols.get((index + code - first) as usize).copied();
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        None
    }
}

const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DISTANCE_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DISTANCE_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

/// Unpacks raw deflate data; `None` when it is damaged or larger than [`MOST_UNPACKED`].
/// What was unpacked before the data broke off is not given: half a document is not a
/// document.
pub fn inflate(data: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    unpack(data, MOST_UNPACKED, &mut out)?;
    Some(out)
}

/// Unpacks into `out`, at most `most` bytes; what was unpacked stays there also when this
/// fails, so that the work done can be counted.
fn unpack(data: &[u8], most: usize, out: &mut Vec<u8>) -> Option<()> {
    let mut bits = Bits {
        data,
        at: 0,
        held: 0,
        count: 0,
    };
    loop {
        let last = bits.take(1)? == 1;
        match bits.take(2)? {
            0 => {
                // Stored: from the next whole byte, a length and the bytes themselves.
                bits.held = 0;
                bits.count = 0;
                let head = data.get(bits.at..bits.at + 4)?;
                let length = usize::from(head[0]) | usize::from(head[1]) << 8;
                bits.at += 4;
                out.extend_from_slice(data.get(bits.at..bits.at + length)?);
                bits.at += length;
            }
            kind @ (1 | 2) => {
                let (literals, distances) = if kind == 1 {
                    let mut lengths = [8u8; 288];
                    lengths[144..256].fill(9);
                    lengths[256..280].fill(7);
                    (Huffman::new(&lengths), Huffman::new(&[5u8; 30]))
                } else {
                    dynamic_codes(&mut bits)?
                };
                loop {
                    let symbol = literals.decode(&mut bits)?;
                    if symbol == 256 {
                        break;
                    }
                    if symbol < 256 {
                        out.push(symbol as u8);
                    } else {
                        let code = usize::from(symbol - 257);
                        let length = usize::from(*LENGTH_BASE.get(code)?)
                            + bits.take(u32::from(LENGTH_EXTRA[code]))? as usize;
                        let code = usize::from(distances.decode(&mut bits)?);
                        let distance = usize::from(*DISTANCE_BASE.get(code)?)
                            + bits.take(u32::from(DISTANCE_EXTRA[code]))? as usize;
                        let start = out.len().checked_sub(distance)?;
                        for offset in 0..length {
                            let byte = out[start + offset];
                            out.push(byte);
                        }
                    }
                    if out.len() > most {
                        return None;
                    }
                }
            }
            _ => return None,
        }
        if out.len() > most {
            return None;
        }
        if last {
            return Some(());
        }
    }
}

/// The two codes a block describes for itself.
fn dynamic_codes(bits: &mut Bits) -> Option<(Huffman, Huffman)> {
    let literals = bits.take(5)? as usize + 257;
    let distances = bits.take(5)? as usize + 1;
    let meta = bits.take(4)? as usize + 4;
    const ORDER: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];
    let mut meta_lengths = [0u8; 19];
    for &place in ORDER.iter().take(meta) {
        meta_lengths[place] = bits.take(3)? as u8;
    }
    let meta = Huffman::new(&meta_lengths);
    let mut lengths = Vec::new();
    while lengths.len() < literals + distances {
        let symbol = meta.decode(bits)?;
        let (value, times) = match symbol {
            0..=15 => (symbol as u8, 1),
            16 => (*lengths.last()?, bits.take(2)? + 3),
            17 => (0, bits.take(3)? + 3),
            _ => (0, bits.take(7)? + 11),
        };
        lengths.extend(std::iter::repeat_n(value, times as usize));
    }
    if lengths.len() != literals + distances {
        return None;
    }
    Some((
        Huffman::new(&lengths[..literals]),
        Huffman::new(&lengths[literals..]),
    ))
}

/// Unpacks zlib data: two bytes of header, deflate, a check sum (not looked at).
pub fn unzlib(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 2 || data[0] & 0x0f != 8 {
        return None;
    }
    inflate(&data[2..])
}

/// A zip file: the names of its parts and how to unpack each.
pub struct Zip<'a> {
    data: &'a [u8],
    parts: Vec<Part>,
    /// How many bytes may still be unpacked.
    left: std::cell::Cell<usize>,
}

struct Part {
    name: String,
    method: u16,
    packed: usize,
    header: usize,
}

fn word(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn long(data: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize)
}

impl<'a> Zip<'a> {
    /// Reads the list of parts from the end of the file.
    pub fn open(data: &'a [u8]) -> Option<Self> {
        let lowest = data.len().saturating_sub(22 + 65_536);
        let end = (lowest..data.len().saturating_sub(21))
            .rev()
            .find(|&at| data[at..].starts_with(b"PK\x05\x06"))?;
        let count = usize::from(word(data, end + 10)?);
        let mut at = long(data, end + 16)?;
        let mut parts = Vec::new();
        for _ in 0..count {
            if !data.get(at..)?.starts_with(b"PK\x01\x02") {
                return None;
            }
            let method = word(data, at + 10)?;
            let packed = long(data, at + 20)?;
            let name_length = usize::from(word(data, at + 28)?);
            let extra = usize::from(word(data, at + 30)?);
            let comment = usize::from(word(data, at + 32)?);
            let header = long(data, at + 42)?;
            let name = String::from_utf8_lossy(data.get(at + 46..at + 46 + name_length)?);
            parts.push(Part {
                name: name.into_owned(),
                method,
                packed,
                header,
            });
            at += 46 + name_length + extra + comment;
        }
        Some(Self {
            data,
            parts,
            left: std::cell::Cell::new(MOST_IN_ALL),
        })
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.parts.iter().map(|part| part.name.as_str())
    }

    /// The bytes of a part; `None` when there is no such part or it cannot be unpacked.
    pub fn read(&self, name: &str) -> Option<Vec<u8>> {
        let part = self.parts.iter().find(|part| part.name == name)?;
        let at = part.header;
        if !self.data.get(at..)?.starts_with(b"PK\x03\x04") {
            return None;
        }
        let name_length = usize::from(word(self.data, at + 26)?);
        let extra = usize::from(word(self.data, at + 28)?);
        let start = at + 30 + name_length + extra;
        let packed = self.data.get(start..start.checked_add(part.packed)?)?;
        let left = self.left.get();
        match part.method {
            0 if packed.len() <= left => {
                self.left.set(left - packed.len());
                Some(packed.to_vec())
            }
            8 if left > 0 => {
                let mut out = Vec::new();
                let done = unpack(packed, left.min(MOST_UNPACKED), &mut out);
                self.left.set(left.saturating_sub(out.len()));
                done.map(|()| out)
            }
            _ => None,
        }
    }
}

/// A zip file of stored parts, for tests and nothing else.
#[cfg(test)]
pub(crate) fn zip_of(parts: &[(&str, &str)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, content) in parts {
        let offset = out.len() as u32;
        let (size, length) = (content.len() as u32, name.len() as u16);
        out.extend_from_slice(b"PK\x03\x04");
        out.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&length.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(content.as_bytes());
        central.extend_from_slice(b"PK\x01\x02");
        central.extend_from_slice(&[20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&length.to_le_bytes());
        central.extend_from_slice(&[0; 12]);
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let start = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(b"PK\x05\x06");
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(parts.len() as u16).to_le_bytes());
    out.extend_from_slice(&(parts.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&start.to_le_bytes());
    out.extend_from_slice(&[0; 2]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_data_of_each_kind_is_unpacked() {
        // Raw deflate as zlib writes it: fixed codes with a back reference.
        let fixed = [0xcb, 0x48, 0xcd, 0xc9, 0xc9, 0x57, 0xc8, 0x40, 0x90, 0x00];
        assert_eq!(inflate(&fixed).as_deref(), Some(&b"hello hello hello"[..]));
        // Stored.
        let stored = [0x01, 0x02, 0x00, 0xfd, 0xff, b'o', b'k'];
        assert_eq!(inflate(&stored).as_deref(), Some(&b"ok"[..]));
        assert_eq!(inflate(&fixed[..4]), None);
        assert_eq!(inflate(&[0x07]), None);
    }

    /// Codes of the block's own, as a compressor writes a longer text.
    #[test]
    fn a_block_with_codes_of_its_own_is_unpacked_to_the_same_bytes() {
        let packed = crate::email_import::base64(
            "jZZRboNADESvwgUqpUdCCa0iJSWF5P5tbcO+8RqpPxtYe+1Zz9jkPM+369fnMC+XaRke4/Ic1vnj6U/j \
            63LV9T6N62uZht8zE33Ot/F6363brwd1m/tZbDuMhI9lWtdw4/r9djqd3lNsO7y9iJ9ZCJb7nsMe4Wdw \
            NH4cMmDnKE6riIcJn3TE4pqrLX5BQXJcF7nVfrtIL0n9BaWvAKd8foZM8RlouWYUKbYh9gD2GNu05pIa \
            iuAdiCx/+LAy6XjKXyXi3ZiNvqk0dNZyibYEXn8FwvbCKNiwb3z+URUWKNAFZjTWHDWBmVcKanCaNdPG \
            KsueLSwDWwhwzE9LJD3ZUjMVel1Zgn46pfkMiLeygwpG0Ujl4CBrCsU5iHTAhbbfryW+GlpMxQRzLxQk \
            CJYJfDzz0PhFUREczG1WMkJZsUnEVylA/kp0BzIo219AyIBuSiv1W40fz9U3OvZl3Vn8Hwndx2lXP6+X \
            ASJXNU5h6FsE39/Wzj0mzM3coJQaqinZ0YBVe3JKaXVktEncxDX11s2XJuGjDz+uzZFUD5/WoFQCmiAz \
            LhJEnQ8V1iqVdYQagVf81yiaKi4tasEASXl+AA==",
        );
        let text = inflate(&packed).expect("unpacked");
        assert_eq!(text.len(), 2464);
        assert_eq!(text.iter().map(|b| u64::from(*b)).sum::<u64>(), 222101);
        assert!(text.starts_with(b"cooling order part soft part a"));
    }

    #[test]
    fn the_parts_of_a_zip_are_listed_and_read() {
        let file = zip_of(&[("a.txt", "first"), ("dir/b.xml", "<x/>")]);
        let zip = Zip::open(&file).expect("a zip");
        assert_eq!(zip.names().collect::<Vec<_>>(), ["a.txt", "dir/b.xml"]);
        assert_eq!(zip.read("dir/b.xml").as_deref(), Some(&b"<x/>"[..]));
        assert_eq!(zip.read("c"), None);
        assert!(Zip::open(b"not a zip").is_none());
    }
}
