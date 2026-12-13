//! 从已核成品半边和实际原边块反查冻结行，不消费构造侧的排序键或原子到行映射。
use super::*;

impl Context<'_, '_> {
    fn check_row(&self, half: usize, row: &[u32], cancel: CancellationToken<'_>) -> Result<()> {
        let &[left, right, ref labels @ ..] = row else { return Err(rejected()); };
        require(i64::from(left) == self.cover.scores(half)[0] && i64::from(right) == self.cover.scores(half ^ 1)[0])?;
        require(self.cover.selects(half))?;
        let labels = if let Some(program) = self.program {
            let &[a, op_a, b, op_b, ref tail @ ..] = labels else { return Err(rejected()); };
            program.verify_side(self.cover, half, left, a, op_a)?;
            program.verify_side(self.cover, half ^ 1, right, b, op_b)?;
            tail
        } else {
            require(left != right)?;
            labels
        };
        let (sources, tail) = labels.as_chunks::<3>();
        require(!sources.is_empty() && tail.is_empty())?;
        let mut previous = None;
        let mut jump = 0i64;
        for &[input, _, flags] in sources {
            observe(cancel)?;
            require(previous.is_none_or(|p| p < input))?;
            let reverse = flags & 1;
            if let Some(program) = self.program {
                let actual = chain::data::operation(flags >> 1).ok_or_else(rejected)?;
                require(program.ops.get(input as usize) == Some(&actual))?;
            } else {
                require(flags <= 1)?;
            }
            previous = Some(input);
            jump = jump.checked_add(if reverse == 0 { 1 } else { -1 }).ok_or_else(capacity_error)?;
        }
        require(i64::from(left) - i64::from(right) == jump)
    }

    /// @brief 核验共段贡献集合与绝对层数。逐原边定位经过，二分反查原位置、边号和方向。
    /// @post 每个来源恰被核销一次。端点的瞬时接触没有对应经过，不能加入冻结行。
    /// @complexity 对每个实际输出来源作一次位置二分。核销空间按实际字数线性计量。
    pub(super) fn verify(
        &self, b: &Boundary<'_>, runs: &Runs<'_>, words: &[u32], selected: &[bool],
        ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<()> {
        let (table, by_atom) = common::check_header(self.a, b, runs, words, selected, ledger, cancel,
            |half, row| self.check_row(half, row, cancel))?;
        let prefix = if self.program.is_some() { 6 } else { 2 };
        let mut used = filled(ledger, table.labels.len(), false, cancel)?;
        let passes = self.a.occurrences.as_slice();
        let (mut source, mut next) = (0, 0);
        for (role, group) in self.groups.iter().enumerate() {
            observe(cancel)?;
            let positions = self.mapping.positions(role)?;
            for local in 0..group.input.len() {
                observe(cancel)?;
                let [start, end] = self.f.blocks.as_slice()[source].range;
                source += 1;
                while let Some(pass) = passes.get(next).filter(|pass| pass.fragment < end) {
                    observe(cancel)?;
                    next += 1;
                    require(pass.fragment >= start)?;
                    let row = by_atom.as_slice()[pass.atom];
                    if row == usize::MAX { continue; }
                    let data = table.sources(row).ok_or_else(rejected)?;
                    let (records, _) = data[prefix..].as_chunks::<3>();
                    // 有序链两侧可能同深度，以独立核验的成员位辨认成品左侧。
                    let even = self.cover.scores(pass.atom * 2);
                    let positive = if self.program.is_some() { even[1] == 1 } else { even[0] == i64::from(data[0]) };
                    let forward = self.mapping.forward.as_slice()[pass.fragment];
                    let base = table.offsets[row] as usize + prefix;
                    for &position in positions {
                        observe(cancel)?;
                        let i = records.binary_search_by_key(&position, |record| record[0]).map_err(|_| rejected())?;
                        let [_, edge, flags] = records[i];
                        require(edge as usize == local && (flags & 1 == 0) == (forward == positive))?;
                        let mark = &mut used.as_mut_slice()[base + i * 3];
                        require(!*mark)?;
                        *mark = true;
                    }
                }
            }
        }
        require(source == self.f.blocks.len() && next == passes.len())?;
        for pair in table.offsets.windows(2) {
            observe(cancel)?;
            let first = pair[0] as usize + prefix;
            for i in (first..pair[1] as usize).step_by(3) {
                observe(cancel)?;
                require(used.as_slice()[i])?;
            }
        }
        Ok(())
    }
}
