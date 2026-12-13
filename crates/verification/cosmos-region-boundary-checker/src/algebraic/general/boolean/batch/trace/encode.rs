//! 在规范片的实际原子行内记录双侧深度和按原输入位置展开的全部经过。
use super::*;
use cosmos_intersection::try_sort;

impl Context<'_, '_> {
    /// @pre 由实际位置表和嵌入核验组内原号、单调片方向及各自经过。
    /// @post 每个选中原子按成品方向给出一行。两侧同等平移不会由跳变单独识别，
    /// 因此从覆盖第一列分别取真实绝对层数。
    pub(super) fn draft<'l>(
        &self, b: &Boundary<'_>, runs: &Runs<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<(Buffer<'l, u32>, BudgetedScratch<'l, bool>)> {
        let common::Header { mut words, selected, rows, base } = common::header(self.a, b, runs, ledger, cancel)?;
        let n = b.edges.len();
        let mut depths = filled(ledger, n, [0u32; 2], cancel)?;
        let mut assignments = if self.program.is_some() { Some(filled(ledger, n, [0u32; 4], cancel)?) } else { None };
        let mut keys = Buffer::new(ledger, 0)?;
        self.a.atoms.len().checked_mul(2).ok_or_else(capacity_error)?;
        for pass in self.a.occurrences.as_slice() {
            observe(cancel)?;
            let row = rows.as_slice()[pass.atom];
            if row == u32::MAX { continue; }
            let source = self.f.pieces.as_slice()[pass.fragment].source;
            let role = self.groups.partition_point(|group| group.end <= source);
            let begin = if role == 0 { 0 } else { self.groups[role - 1].end };
            let edge = small(source.checked_sub(begin).ok_or_else(rejected)?)?;
            let even = pass.atom * 2;
            let positive = self.cover.selects(even);
            let half = even + usize::from(!positive);
            let reverse = self.mapping.forward.as_slice()[pass.fragment] != positive;
            let depth = |side| u32::try_from(self.cover.scores(side)[0]).map_err(|_| capacity_error());
            depths.as_mut_slice()[row as usize] = [depth(half)?, depth(half ^ 1)?];
            if let (Some(program), Some(entries)) = (self.program, &mut assignments) {
                let [l, lop] = program.assignment(self.cover, half)?;
                let [r, rop] = program.assignment(self.cover, half ^ 1)?;
                entries.as_mut_slice()[row as usize] = [l, lop, r, rop];
            }
            for &input in self.mapping.positions(role)? {
                observe(cancel)?;
                // 低位始终为反向位。只有有序链在高位编码该原位置的实际操作。
                let code = self.program.map_or(Ok(0), |p| p.code(input as usize))?;
                keys.push([row, input, edge, (code << 1) | u32::from(reverse)], cancel)?;
            }
        }
        drop(rows);
        try_sort(keys.as_mut_slice(), |x, y| { observe(cancel)?; Ok(x.cmp(y)) })?;
        let offsets = words.len();
        for _ in 0..=n {
            observe(cancel)?;
            words.push(0, cancel)?;
        }
        require(words.len() == base)?;
        let mut read = 0;
        for (row, depth) in depths.as_slice().iter().enumerate() {
            observe(cancel)?;
            words.extend(depth, cancel)?;
            if let Some(data) = &assignments { words.extend(&data.as_slice()[row], cancel)?; }
            let start = read;
            while let Some(&[r, input, edge, flags]) = keys.as_slice().get(read) {
                if r as usize != row { break; }
                observe(cancel)?;
                words.extend(&[input, edge, flags], cancel)?;
                read += 1;
            }
            require(read > start)?;
            let end = small(words.len().checked_sub(base).ok_or_else(capacity_error)?)?;
            words.as_mut_slice()[offsets + row + 1] = end;
        }
        require(read == keys.len())?;
        Ok((words, selected))
    }
}
