use super::{ARGUMENT, Handle, Result};
use super::super::relation::{RegionMatrix, matrix};
use cosmos_api::{ScenePair, SceneReport, SceneRequirement as Test, SceneRule};
use std::cmp::Ordering::{Equal, Greater, Less};

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Item {
    pub(super) id: u64,
    pub(super) material: Handle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Rule {
    pub(super) left: u32,
    pub(super) right: u32,
    pub(super) kind: u32,
    pub(super) reserved: u32,
    pub(super) limit_nm: u64,
}

impl Rule {
    pub(super) fn decode(self) -> Result<SceneRule> {
        if self.reserved != 0 { return Err(ARGUMENT); }
        let pair = match [self.left, self.right] {
            [u32::MAX, u32::MAX] => None,
            [u32::MAX, _] | [_, u32::MAX] => return Err(ARGUMENT),
            ids => Some(ids),
        };
        let requirement = match (self.kind, self.limit_nm) {
            (0,n) => Test::Clearance(n),
            (1,0) => Test::Disjoint,
            (2,0) => Test::NoCommonInterior,
            (3,n) => Test::Covers(n),
            (4,0) => Test::ContainsInInterior,
            _ => return Err(ARGUMENT),
        };
        Ok(SceneRule { pair, requirement })
    }

    pub(super) fn from_rule(rule: SceneRule) -> Self {
        let [left, right] = rule.pair.unwrap_or([u32::MAX; 2]);
        let (kind, limit_nm) = match rule.requirement {
            Test::Clearance(n) => (0,n),
            Test::Disjoint => (1,0),
            Test::NoCommonInterior => (2,0),
            Test::Covers(n) => (3,n),
            Test::ContainsInInterior => (4,0),
        };
        Self { left, right, kind, limit_nm, reserved: 0 }
    }
}

#[repr(C)]
pub(crate) struct Info {
    objects: u32,
    rules: u32,
    pairs: u32,
    conflicts: u32,
    radius_nm: u64,
    candidates: u64,
}

impl Info {
    pub(super) fn new(report: &SceneReport) -> Self {
        // 已核冻结头以 u32 存储四个数量。
        Self {
            objects: report.object_count() as u32, rules: report.rule_count() as u32,
            pairs: report.pair_count() as u32, conflicts: report.conflict_count() as u32,
            radius_nm: report.radius_nm(), candidates: report.candidate_pairs(),
        }
    }
}

#[repr(C)]
pub(crate) struct ObjectInfo {
    pub(super) id: u64,
    pub(super) incident_count: u32,
    pub(super) reserved: u32,
}

#[repr(C)]
pub(crate) struct Pair {
    indices: [u32; 2],
    ids: [u64; 2],
    relation: RegionMatrix,
    distance_order: i32,
    neighbor: u32,
    boundary_witness: u32,
    conflicts: u32,
    reserved: u32,
}

impl Pair {
    pub(super) fn new(p: ScenePair<'_>) -> Self {
        Self {
            indices: p.indices, ids: p.ids, relation: matrix(p.relation),
            distance_order: match p.distance_order { None => 2, Some(Less) => -1, Some(Equal) => 0, Some(Greater) => 1 },
            neighbor: u32::from(p.is_neighbor()), boundary_witness: u32::from(p.has_boundary_witness),
            conflicts: p.conflicts.len() as u32, reserved: 0,
        }
    }
}

const _: () = {
    use std::mem::size_of;
    assert!(size_of::<Item>() == 16 && size_of::<Rule>() == 24);
    assert!(size_of::<Info>() == 32 && size_of::<ObjectInfo>() == 16);
    assert!(size_of::<Pair>() == 112);
};
