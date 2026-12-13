pub(in crate::algebraic::general) mod ordered;
use super::{absolute,components,rotation::Rotation};
use crate::algebraic::general::{
    buffer::{Buffer,filled}, events::Arrangement, generate::Fragments, geometry::Geometry,
};
use crate::error::{capacity_error,observe,require};
use cosmos_foundation::Result;
use cosmos_runtime::{BudgetedScratch,ResourceLedger};

pub(in crate::algebraic::general) struct Coverage<'l,const N:usize=1> {
    pub(super) rotation: Rotation<'l>,
    windings: BudgetedScratch<'l,[i64;N]>,
    seeds: Buffer<'l,components::Seed<N>>,
    selection:u8,
}

impl<'l> Coverage<'l> {
    pub(in crate::algebraic::general) fn build(
        g:&mut Geometry<'_, '_>,f:&Fragments<'_>,a:&Arrangement<'_>,ledger:&'l ResourceLedger,
    ) -> Result<Self> {
        Self::build_with(g,f,a,ledger,0b10,|i|[a.atoms.as_slice()[i].delta])
    }

    pub(in crate::algebraic::general) fn verify(
        &self,g:&mut Geometry<'_, '_>,a:&Arrangement<'_>,f:&Fragments<'_>,ledger:&ResourceLedger,
    ) -> Result<()> {
        self.verify_with(g,a,f,ledger,|[inside]|inside,[offset_limit(f)?],|i|[a.atoms.as_slice()[i].delta])
    }
}

fn offset_limit(f:&Fragments<'_>)->Result<i64> {
    if !f.single_chain {return i64::try_from(f.blocks.len()).map_err(|_|capacity_error());}
    let n=f.blocks.as_slice().iter().filter(|b|
        matches!(b.kind,crate::algebraic::general::generate::BlockKind::ParallelSide)).count();
    i64::try_from(n).ok().and_then(|n|n.checked_mul(2)?.checked_add(1)).ok_or_else(capacity_error)
}

impl<'l,const N:usize> Coverage<'l,N> {
    /// @brief 对每个嵌入周期计算它所邻真实面的材料覆盖数。
    /// @pre 所有来源是闭有向链。嵌入不含未细分交点或未合并重合项。
    /// @post 无界面覆盖为零，各侧覆盖非负，跨边差等于同向出现净贡献。
    pub(in crate::algebraic::general) fn build_with(
        g: &mut Geometry<'_, '_>, fragments: &Fragments<'_>, arrangement: &Arrangement<'_>, ledger: &'l ResourceLedger,
        selection:u8,delta_at:impl Fn(usize)->[i64;N],
    ) -> Result<Self> {
        let cancel = g.eval.cancel;
        let rotation = Rotation::new(g,fragments,arrangement,ledger)?;
        let seeds = components::exterior_seeds(g,fragments,arrangement,&rotation,ledger,&delta_at)?;
        let cycle_of = rotation.cycles.as_slice();
        let mut heads = filled(ledger,rotation.cycle_count,usize::MAX,cancel)?;
        for (half,&cycle) in cycle_of.iter().enumerate() {
            observe(cancel)?;
            heads.as_mut_slice()[cycle] = half;
        }
        let mut windings = filled(ledger,rotation.cycle_count,[i64::MIN;N],cancel)?;
        let mut queue = Buffer::new(ledger,rotation.cycle_count)?;
        for seed in seeds.as_slice() {
            require(seed.winding.iter().all(|&value|value>=0))?;
            windings.as_mut_slice()[seed.cycle] = seed.winding;
            queue.push(seed.cycle,cancel)?;
        }
        let mut read = 0;
        while read < queue.len() {
            observe(cancel)?;
            let cycle = queue.as_slice()[read];
            read += 1;
            let left = windings.as_slice()[cycle];
            let start = heads.as_slice()[cycle];
            let mut half = start;
            loop {
                observe(cancel)?;
                let delta=delta_at(half/2);
                let mut right=[0;N];
                for i in 0..N {
                    right[i]=if half%2==0 {left[i].checked_sub(delta[i])} else {left[i].checked_add(delta[i])}
                        .ok_or_else(capacity_error)?;
                    require(right[i]>=0)?;
                }
                let other = cycle_of[half^1];
                let seen = &mut windings.as_mut_slice()[other];
                if *seen == [i64::MIN;N] {
                    *seen = right;
                    queue.push(other,cancel)?;
                }
                half = rotation.next.as_slice()[half];
                if half == start { break; }
            }
        }
        require(read == rotation.cycle_count)?;
        Ok(Self { rotation, windings, seeds,selection })
    }

    /// @brief 由原请求给出的成员谓词检查选择表，再核对实际内外周的候选覆盖。
    /// @post 所有半边的最终覆盖数达真实边差，含未参与求解树的边与同面的桥。
    /// @complexity 除独立环序及射线锚的成本外，逐边逐周期检查为线性。
    pub(in crate::algebraic::general) fn verify_with(
        &self, g:&mut Geometry<'_, '_>, arrangement:&Arrangement<'_>, fragments:&Fragments<'_>,
        ledger:&ResourceLedger,expected:impl Fn([bool;N])->bool,limits:[i64;N],delta_at:impl Fn(usize)->[i64;N],
    ) -> Result<()> {
        let cancel=g.eval.cancel;
        let w=self.windings.as_slice();
        // 使用实际选面走过的查询，逐项与源请求的成员谓词绑定。
        for truth in 0..(1usize<<N) {
            observe(cancel)?;
            let membership=core::array::from_fn(|i|truth&(1<<i)!=0);
            require(self.accepts(membership)==expected(membership))?;
        }
        self.rotation.verify(g,fragments,arrangement,ledger)?;
        require(w.len()==self.rotation.cycle_count)?;
        absolute::verify(g,fragments,arrangement,&self.rotation,w,ledger,&delta_at)?;
        self.verify_differences(arrangement,limits,delta_at,cancel)
    }

    fn verify_differences(
        &self, arrangement:&Arrangement<'_>, limits:[i64;N],delta_at:impl Fn(usize)->[i64;N],
        cancel:cosmos_foundation::CancellationToken<'_>,
    ) -> Result<()> {
        let w=self.windings.as_slice();
        for seed in self.seeds.as_slice() {
            observe(cancel)?;
            require(w.get(seed.cycle)==Some(&seed.winding))?;
        }
        for score in w {
            observe(cancel)?;
            require(score.iter().zip(limits).all(|(&value,limit)|(0..=limit).contains(&value)))?;
        }
        let cycles=self.rotation.cycles.as_slice();
        for i in 0..arrangement.atoms.len() {
            observe(cancel)?;
            let left=w[cycles[2*i]];
            let right=w[cycles[2*i+1]];
            for (j,delta) in delta_at(i).into_iter().enumerate() {
                require(left[j].checked_sub(right[j])==Some(delta))?;
            }
        }
        Ok(())
    }

    pub(in crate::algebraic::general) fn selects(&self, half: usize) -> bool {
        self.material(half) && !self.material(half^1)
    }

    pub(super) fn material(&self, half:usize)->bool {
        self.accepts(self.scores(half).map(|value|value>0))
    }

    pub(in crate::algebraic::general) fn scores(&self,half:usize)->[i64;N] {
        self.windings.as_slice()[self.rotation.cycles.as_slice()[half]]
    }

    pub(in crate::algebraic::general) fn ring(&self,vertex:usize)->&[usize] {
        self.rotation.ring(vertex)
    }

    fn accepts(&self,membership:[bool;N])->bool {
        let mut truth=0;
        for (i,inside) in membership.into_iter().enumerate() {
            truth|=usize::from(inside)<<i;
        }
        (self.selection&(1<<truth))!=0
    }
}

impl Coverage<'_, 2> {
    /// @pre 已验证第一列为开面层数，第二列恒零。仅供覆盖选面使用。
    /// @post 保留真实层数，将第二列改作成员位，此后只用于提取和验证边界。
    /// 生产选择不得覆盖或重算第一列。两列不能再一起解释为传播绕数。
    pub(in crate::algebraic::general) fn project_depth(
        &mut self, choose: impl Fn(i64) -> bool, cancel: cosmos_foundation::CancellationToken<'_>,
    ) -> Result<()> {
        require(!choose(0))?;
        for [depth, flag] in self.windings.as_mut_slice() {
            observe(cancel)?;
            require(*depth >= 0 && *flag == 0)?;
            *flag = i64::from(choose(*depth));
        }
        self.selection = 0b1100;
        Ok(())
    }

    /// 由原请求检查全部周期成员、实际半边两侧和后续使用的选边方向。
    pub(in crate::algebraic::general) fn verify_projection(
        &self, expected: impl Fn(i64) -> bool, cancel: cosmos_foundation::CancellationToken<'_>,
    ) -> Result<()> {
        require(!expected(0) && self.selection == 0b1100)?;
        for &[depth, flag] in self.windings.as_slice() {
            observe(cancel)?;
            require(depth >= 0 && flag == i64::from(expected(depth)))?;
        }
        for half in 0..self.rotation.cycles.as_slice().len() {
            observe(cancel)?;
            let left = expected(self.scores(half)[0]);
            let right = expected(self.scores(half ^ 1)[0]);
            require(self.material(half) == left && self.selects(half) == (left && !right))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
