//! The "compound file" of Microsoft's older formats: a small file system in one file, used by
//! saved Outlook messages (`.msg`) and by the Office files before 2007 (`.xls`, `.doc`).
//! Only reading, with limits, as the files come from outside.

use std::collections::BTreeMap;

/// The first bytes of a compound file.
pub const SIGNATURE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

const END: u32 = 0xFFFF_FFFE;
const NONE: u32 = 0xFFFF_FFFF;
/// The most bytes one stream may hold.
const MOST: usize = 64 * 1024 * 1024;

pub(crate) fn word(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

pub(crate) fn long(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

struct Entry {
    name: String,
    left: u32,
    right: u32,
    child: u32,
    start: u32,
    size: usize,
}

pub(crate) struct Compound<'a> {
    data: &'a [u8],
    sector: usize,
    cutoff: usize,
    table: Vec<u32>,
    small_table: Vec<u32>,
    small: Vec<u8>,
    entries: Vec<Entry>,
    /// How many bytes of streams may still be read: streams of a bad file share sectors.
    left: std::cell::Cell<usize>,
}

impl<'a> Compound<'a> {
    pub(crate) fn open(data: &'a [u8]) -> Option<Self> {
        if !data.starts_with(&SIGNATURE) {
            return None;
        }
        let shift = word(data, 30)?;
        if shift != 9 && shift != 12 {
            return None;
        }
        let sector = 1usize << shift;
        let mut file = Self {
            data,
            sector,
            cutoff: long(data, 56)? as usize,
            table: Vec::new(),
            small_table: Vec::new(),
            small: Vec::new(),
            entries: Vec::new(),
            left: std::cell::Cell::new(2 * MOST),
        };
        // Which sectors hold the table of sectors: 109 in the header, more in a chain.
        let count = long(data, 44)? as usize;
        let mut places = (0..109)
            .filter_map(|i| long(data, 76 + i * 4))
            .collect::<Vec<_>>();
        let mut more = long(data, 68)?;
        for _ in 0..long(data, 72)?.min(1000) {
            let block = file.block(more)?;
            places.extend((0..sector / 4 - 1).filter_map(|i| long(block, i * 4)));
            more = long(block, sector - 4)?;
        }
        for place in places.into_iter().take(count.min(data.len() / sector + 1)) {
            let block = file.block(place)?;
            file.table
                .extend((0..sector / 4).filter_map(|i| long(block, i * 4)));
        }
        let directory = file.chain(long(data, 48)?, MOST)?;
        for entry in directory.chunks_exact(128) {
            let length = usize::from(word(entry, 64)?).min(64);
            let units = entry[..length]
                .chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                .take_while(|unit| *unit != 0)
                .collect::<Vec<_>>();
            file.entries.push(Entry {
                name: String::from_utf16_lossy(&units),
                left: long(entry, 68)?,
                right: long(entry, 72)?,
                child: long(entry, 76)?,
                start: long(entry, 116)?,
                size: long(entry, 120)? as usize,
            });
        }
        let small_table = file.chain(long(data, 60)?, MOST)?;
        file.small_table = small_table
            .chunks_exact(4)
            .filter_map(|c| long(c, 0))
            .collect();
        let (start, size) = file.entries.first().map(|root| (root.start, root.size))?;
        if size > 0 {
            file.small = file.chain(start, size)?;
        }
        Some(file)
    }

    fn block(&self, number: u32) -> Option<&'a [u8]> {
        let start = (number as usize).checked_add(1)?.checked_mul(self.sector)?;
        // The last sector of a file may be cut short.
        let end = (start + self.sector).min(self.data.len());
        (start < end).then(|| &self.data[start..end])
    }

    /// The bytes of a chain of sectors, at most `size`.
    fn chain(&self, start: u32, size: usize) -> Option<Vec<u8>> {
        let size = size.min(self.left.get());
        let mut out = Vec::new();
        let mut at = start;
        let mut steps = 0;
        while at != END && at != NONE && out.len() < size.min(MOST) {
            out.extend_from_slice(self.block(at)?);
            at = *self.table.get(at as usize)?;
            steps += 1;
            if steps > self.table.len() {
                return None;
            }
        }
        out.truncate(size);
        self.left.set(self.left.get().saturating_sub(out.len()));
        Some(out)
    }

    pub(crate) fn read(&self, entry: usize) -> Option<Vec<u8>> {
        let entry = self.entries.get(entry)?;
        if entry.size >= self.cutoff {
            return self.chain(entry.start, entry.size);
        }
        // A small stream lies in the pieces of 64 bytes of the root's own stream.
        let mut out = Vec::new();
        let mut at = entry.start;
        let mut steps = 0;
        while at != END && at != NONE && out.len() < entry.size {
            let from = (at as usize).checked_mul(64)?;
            out.extend_from_slice(self.small.get(from..(from + 64).min(self.small.len()))?);
            at = *self.small_table.get(at as usize)?;
            steps += 1;
            if steps > self.small_table.len() {
                return None;
            }
        }
        out.truncate(entry.size);
        Some(out)
    }

    /// What stands in a storage: names to entry numbers.
    pub(crate) fn children(&self, storage: usize) -> BTreeMap<String, usize> {
        let mut found = BTreeMap::new();
        let mut waiting = vec![self.entries.get(storage).map_or(NONE, |e| e.child)];
        let mut seen = std::collections::BTreeSet::new();
        while let Some(at) = waiting.pop() {
            let Some(entry) = self.entries.get(at as usize) else {
                continue;
            };
            if !seen.insert(at) {
                continue;
            }
            found.insert(entry.name.clone(), at as usize);
            waiting.push(entry.left);
            waiting.push(entry.right);
        }
        found
    }
}

/// A compound file holding the named streams, for tests: `dir/name` puts a stream into a
/// storage of the root.
#[cfg(test)]
pub(crate) fn compound_of(streams: &[(&str, Vec<u8>)]) -> Vec<u8> {
    const SECTOR: usize = 512;
    struct Node {
        name: String,
        kind: u8,
        right: u32,
        child: u32,
        data: Vec<u8>,
    }
    let node = |name: &str, kind: u8, data: Vec<u8>| Node {
        name: name.to_owned(),
        kind,
        right: NONE,
        child: NONE,
        data,
    };
    let mut nodes = vec![node("Root Entry", 5, Vec::new())];
    // The children of each storage are a list along their right hands.
    let mut last: BTreeMap<usize, usize> = BTreeMap::new();
    let mut storages: BTreeMap<String, usize> = BTreeMap::new();
    let adopt =
        |nodes: &mut Vec<Node>, last: &mut BTreeMap<usize, usize>, parent: usize, child: Node| {
            let at = nodes.len();
            nodes.push(child);
            match last.insert(parent, at) {
                Some(before) => nodes[before].right = at as u32,
                None => nodes[parent].child = at as u32,
            }
            at
        };
    for (path, data) in streams {
        let (parent, name) = match path.split_once('/') {
            Some((storage, name)) => {
                let at = match storages.get(storage) {
                    Some(&at) => at,
                    None => {
                        let at = adopt(&mut nodes, &mut last, 0, node(storage, 1, Vec::new()));
                        storages.insert(storage.to_owned(), at);
                        at
                    }
                };
                (at, name)
            }
            None => (0, *path),
        };
        adopt(&mut nodes, &mut last, parent, node(name, 2, data.clone()));
    }
    // Small streams go into the root's stream in pieces of 64 bytes.
    let mut small = Vec::new();
    let mut small_table: Vec<u32> = Vec::new();
    let mut starts = vec![END; nodes.len()];
    for (at, item) in nodes.iter().enumerate().skip(1) {
        if item.kind == 2 && !item.data.is_empty() && item.data.len() < 4096 {
            let first = small_table.len() as u32;
            let pieces = item.data.len().div_ceil(64);
            for i in 0..pieces {
                small_table.push(if i + 1 == pieces {
                    END
                } else {
                    first + i as u32 + 1
                });
            }
            small.extend_from_slice(&item.data);
            small.resize(small_table.len() * 64, 0);
            starts[at] = first;
        }
    }
    let mut sectors: Vec<u8> = Vec::new();
    let mut table: Vec<u32> = Vec::new();
    let add = |sectors: &mut Vec<u8>, table: &mut Vec<u32>, data: &[u8]| -> u32 {
        if data.is_empty() {
            return END;
        }
        let first = table.len() as u32;
        let count = data.len().div_ceil(SECTOR);
        for i in 0..count {
            table.push(if i + 1 == count {
                END
            } else {
                first + i as u32 + 1
            });
        }
        sectors.extend_from_slice(data);
        sectors.resize(table.len() * SECTOR, 0);
        first
    };
    for (at, item) in nodes.iter().enumerate().skip(1) {
        if item.kind == 2 && item.data.len() >= 4096 {
            starts[at] = add(&mut sectors, &mut table, &item.data);
        }
    }
    starts[0] = add(&mut sectors, &mut table, &small);
    let small_bytes = small_table
        .iter()
        .flat_map(|n| n.to_le_bytes())
        .collect::<Vec<_>>();
    let small_start = add(&mut sectors, &mut table, &small_bytes);
    let mut directory = Vec::new();
    for (at, item) in nodes.iter().enumerate() {
        let mut entry = [0u8; 128];
        let units = item.name.encode_utf16().collect::<Vec<_>>();
        for (i, unit) in units.iter().enumerate() {
            entry[i * 2..i * 2 + 2].copy_from_slice(&unit.to_le_bytes());
        }
        entry[64..66].copy_from_slice(&((units.len() as u16 + 1) * 2).to_le_bytes());
        entry[66] = item.kind;
        entry[68..72].copy_from_slice(&NONE.to_le_bytes());
        entry[72..76].copy_from_slice(&item.right.to_le_bytes());
        entry[76..80].copy_from_slice(&item.child.to_le_bytes());
        entry[116..120].copy_from_slice(&starts[at].to_le_bytes());
        let size = if at == 0 {
            small.len()
        } else {
            item.data.len()
        };
        entry[120..124].copy_from_slice(&(size as u32).to_le_bytes());
        directory.extend_from_slice(&entry);
    }
    let directory_start = add(&mut sectors, &mut table, &directory);
    // The table of sectors lists its own sectors too.
    let table_sectors = (table.len() + 1).div_ceil(SECTOR / 4 - 1).max(1);
    let table_start = table.len() as u32;
    table.extend(std::iter::repeat_n(0xFFFF_FFFD, table_sectors));
    table.resize(table_sectors * (SECTOR / 4), NONE);
    let mut header = vec![0u8; SECTOR];
    header[..8].copy_from_slice(&SIGNATURE);
    let mut put = |at: usize, value: u32| header[at..at + 4].copy_from_slice(&value.to_le_bytes());
    put(30, 9 | 6 << 16);
    put(44, table_sectors as u32);
    put(48, directory_start);
    put(56, 4096);
    put(60, small_start);
    put(68, END);
    for i in 0..109 {
        put(
            76 + i * 4,
            if i < table_sectors {
                table_start + i as u32
            } else {
                NONE
            },
        );
    }
    let mut out = header;
    out.extend(sectors);
    out.extend(table.iter().flat_map(|n| n.to_le_bytes()));
    out
}
