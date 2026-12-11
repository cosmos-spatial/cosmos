use crate::{
    error::{rejected, require},
    publication::{
        payload::Payload,
        separate::{compare::Keys, directory::{Directory, Merge, Origin}},
    },
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::RegionComponentKind::{Exterior, Hole, Interior};
use cosmos_runtime::ResourceLedger;

pub(super) struct Maps<'l> {
    pub(super) boundary: Directory<'l>,
    pub(super) components: Merge<'l>,
}

impl<'l> Maps<'l> {
    /// @brief 归并互离子结果的精确编号。只把两个无界外部归成一个。
    /// @pre 两源的真几何不会接触，组件成员均已规范编号。
    /// @complexity N 个源记录，O(N) 次顺序比较及 O(N) 号槽。
    pub(super) fn build(
        sources: &[Payload<'_>; 2], keys: &mut Keys<'_, '_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        for source in sources { require(source.component(0)?.kind == Exterior)?; }
        let boundary = Directory::from_disjoint(sources, keys, ledger, cancel)?;
        let rank = |side: usize, index: usize| -> Result<_> {
            let component = sources[side].component(index + 1)?;
            let index = component.member(0).ok_or_else(rejected)?;
            let origin = Origin { side, index };
            match component.kind {
                Exterior => Err(rejected()),
                Interior => Ok((0u8, boundary.walks.number(origin)?)),
                Hole => Ok((1, boundary.edges.number(origin)?)),
            }
        };
        let lengths = sources.each_ref().map(|p| p.shape.components - 1);
        let components = Merge::new(lengths, ledger, cancel, |i, j| Ok(rank(0, i)?.cmp(&rank(1, j)?)))?;
        Ok(Self { boundary, components })
    }

    pub(super) fn component(&self, side: usize, input: usize) -> Result<usize> {
        if input == 0 { return Ok(0); }
        Ok(self.components.number(Origin { side, index: input - 1 })? + 1)
    }
}
