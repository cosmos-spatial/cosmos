use super::{Arrangement, Fragments, Geometry, Germ, ResourceLedger, Result, Rotation, capacity_error,
    filled, observe, require};
use core::cmp::Ordering;

impl Rotation<'_> {
    /// @brief 从真实原子半边核对读取的环序、左侧后继和完整周期目录。
    /// @pre 原子覆盖、载体和无未细分交汇已独立核对。
    /// @post 每枚真实半边在其顶点环及唯一左周期恰好一次，切触顺序服从实际有向曲率。
    /// @complexity O(V+H) 次检查及 O(H) 标记，V 为顶点数，H 为半边数。
    pub(in crate::algebraic::general::topology) fn verify(
        &self, g: &mut Geometry<'_, '_>, source: &Fragments<'_>, arrangement: &Arrangement<'_>,
        ledger: &ResourceLedger,
    ) -> Result<()> {
        let cancel = g.eval.cancel;
        let points = arrangement.vertices.as_slice();
        let atoms = arrangement.atoms.as_slice();
        let carriers = source.carriers.as_slice();
        let halves = atoms.len().checked_mul(2).ok_or_else(capacity_error)?;
        let offsets = self.offsets.as_slice();
        let outgoing = self.outgoing.as_slice();
        let next = self.next.as_slice();
        let cycles = self.cycles.as_slice();
        require(offsets.len() == points.len().checked_add(1).ok_or_else(capacity_error)?
            && offsets.first() == Some(&0) && offsets.last() == Some(&halves)
            && outgoing.len() == halves && next.len() == halves && cycles.len() == halves
            && self.cycle_count <= halves)?;
        let mut seen = filled(ledger, halves, 0u8, cancel)?;
        for (vertex, point) in points.iter().copied().enumerate() {
            observe(cancel)?;
            let [first,last] = [offsets[vertex],offsets[vertex+1]];
            require(first < last && last <= halves)?;
            let ring = &outgoing[first..last];
            let mut previous = ring[ring.len()-1];
            let mut previous_germ: Option<Germ> = None;
            for &half in ring {
                observe(cancel)?;
                require(half < halves && seen.as_slice()[half] == 0)?;
                seen.as_mut_slice()[half] = 1;
                let atom = atoms[half/2];
                require(atom.ends[half%2] == vertex && next[half^1] == previous)?;
                let germ = Germ::new(atom, carriers[atom.carrier], half%2 != 0);
                if let Some(prior) = previous_germ {
                    require(prior.cmp(germ,g,point)? == Ordering::Less)?;
                }
                previous = half;
                previous_germ = Some(germ);
            }
        }
        let mut visited_cycle = filled(ledger, self.cycle_count, 0u8, cancel)?;
        for start in 0..halves {
            observe(cancel)?;
            if seen.as_slice()[start] == 2 { continue; }
            let id = cycles[start];
            require(id < self.cycle_count && visited_cycle.as_slice()[id] == 0)?;
            visited_cycle.as_mut_slice()[id] = 1;
            let mut half = start;
            loop {
                observe(cancel)?;
                require(half < halves && seen.as_slice()[half] == 1 && cycles[half] == id)?;
                seen.as_mut_slice()[half] = 2;
                half = next[half];
                if half == start { break; }
            }
        }
        for chunk in visited_cycle.as_slice().chunks(256) {
            observe(cancel)?;
            require(!chunk.contains(&0))?;
        }
        Ok(())
    }
}
