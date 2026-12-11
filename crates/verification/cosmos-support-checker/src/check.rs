use crate::{error::observe, payload::Payload};
use cosmos_foundation::Result;
use cosmos_intersection::{ContourInput, QualifiedContours, fragment_pair_capacity};
use crate::pair_scan::{PairStorage, visit_crossings};

mod incidence;
pub(crate) mod input;
mod numbers;
mod provenance;
mod topology;

use input::Input;
pub(crate) use numbers::{ExactNumbers, Numbers};

/// 验证仅借已冻结的载荷与权威原轮廓，完成后不保留辅助索引或输入借用。
pub(crate) fn verify<'b, 'a, 'n, 'd>(
    data: Payload<'_>,
    original: &'b [ContourInput<'a, 'n, 'd>],
    qualification: Option<QualifiedContours<'b, 'a, 'n, 'd>>,
    [h, e]: [u64; 2],
    work: Scratch<'_>,
    numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    let cancel = numbers.cancel;
    observe(cancel)?;
    let Scratch { source_map, claims, edges, incidences, anchors, pairs } = work;
    let input = Input::new(data, original, qualification, source_map, cancel)?;
    provenance::verify(data, &input, claims, numbers)?;
    topology::verify(data, edges, anchors, numbers)?;
    let endpoints = incidence::Endpoints::new(data, incidences, anchors, numbers)?;
    // 同载体已由来源平铺和开边互斥核对。异载体覆盖从权威原轮廓独立枚举。
    let capacity = |first, second| fragment_pair_capacity(first, second, h, e);
    visit_crossings(input.len(), |id| input.pair_source(id), pairs, capacity, numbers, |point, [l, r], numbers| {
        let rank = endpoints.find_point(point, numbers)?;
        endpoints.require_carrier(rank, l.into(), numbers)?;
        endpoints.require_carrier(rank, r.into(), numbers)?;
        Ok(())
    })?;
    observe(cancel)
}

pub(crate) struct Scratch<'a> {
    pub source_map: &'a mut [u64],
    pub claims: &'a mut [u64],
    pub edges: &'a mut [u64],
    pub incidences: &'a mut [u64],
    pub anchors: &'a mut [u64],
    pub pairs: PairStorage<'a>,
}
