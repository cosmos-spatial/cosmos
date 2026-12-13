//! 从线边目录和四字行记录读取曲段秩与归属。秩按规范原子序，行按线边遍历序。
use super::{Location, WireBoundaryMatch};
use core::ops::Range;

pub(super) struct Table<'a> {
    offsets: &'a [u32],
    rows: &'a [u32],
}

pub(super) struct Record {
    pub slot: usize,
    pub wire_edge: usize,
    pub location: Location,
    pub endpoints: [Location; 2],
    pub boundary: Option<WireBoundaryMatch>,
}

impl<'a> Table<'a> {
    pub fn read(edges: usize, count: usize, data: &'a [u32]) -> Option<Self> {
        let (offsets, rows) = data.split_at_checked(edges.checked_add(1)?)?;
        if offsets[0] != 0 || offsets[edges] as usize != count || rows.len() != count.checked_mul(4)? {
            return None;
        }
        Some(Self { offsets, rows })
    }

    pub fn range(&self, edge: usize) -> Option<Range<usize>> {
        let &[a, b, ..] = self.offsets.get(edge..)? else { return None; };
        (a < b && b as usize <= self.rows.len() / 4).then_some(a as usize..b as usize)
    }

    pub fn row(&self, i: usize) -> Option<Record> {
        let &[slot, wire, flags, piece, ..] = self.rows.get(i.checked_mul(4)?..)? else { return None; };
        if flags >= 128 { return None; }
        let location = decode(flags & 3)?;
        let endpoints = [decode((flags >> 2) & 3)?, decode((flags >> 4) & 3)?];
        let boundary = if location == Location::Boundary {
            Some(WireBoundaryMatch { piece: piece as usize, same_direction: flags & 64 != 0 })
        } else {
            if piece != 0 || flags & 64 != 0 { return None; }
            None
        };
        Some(Record { slot: slot as usize, wire_edge: wire as usize, location, endpoints, boundary })
    }
}

fn decode(value: u32) -> Option<Location> {
    match value {
        0 => Some(Location::Interior),
        1 => Some(Location::Boundary),
        2 => Some(Location::Exterior),
        _ => None,
    }
}
