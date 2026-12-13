//! 核验实际冻结行。用最低顶点和正 y 射线核对声明标签，不读取构造的父面。
mod binding;
mod groups;

use super::*;

// true 表示材料内部。补集的 0 和内部的 0 是不同的开分量。
type Label = (bool,usize);

pub(super) fn check(
    g:&mut Geometry<'_, '_>, f:&Fragments<'_>, a:&Arrangement<'_>, c:&Coverage<'_,2>,
    s:&Groups<'_>, counts:[usize;3], words:&[u32], ledger:&ResourceLedger,
) -> Result<()> {
    let low = groups::lowest(g,a,c,s,ledger)?;
    let labels = binding::read(f,a,c,s,counts,words,ledger,g.eval.cancel)?;
    let labels = labels.as_slice();
    let cancel = g.eval.cancel;
    let cycles = c.rotation.cycles.as_slice();
    let mut outer = filled(ledger,c.rotation.cycle_count,false,cancel)?;
    let mut wanted = filled(ledger,s.boxes.len(),(false,0usize),cancel)?;
    let mut totals = filled(ledger,s.boxes.len(),0i64,cancel)?;
    let mut closed = 0usize;
    for (group,&v) in low.as_slice().iter().enumerate() {
        observe(cancel)?;
        // 两轴单调分割保证所有分支在最低点的闭上半平面，负 y 落在末支左扇区。
        let h = *c.ring(v).last().ok_or_else(rejected)?;
        let cycle = cycles[h];
        require(!outer.as_slice()[cycle])?;
        outer.as_mut_slice()[cycle] = true;
        let label = labels[cycle].ok_or_else(rejected)?;
        wanted.as_mut_slice()[group] = label;
        totals.as_mut_slice()[group] = i64::from(label==(false,0));
        if !label.0 { closed = closed.checked_add(1).ok_or_else(capacity_error)?; }
    }
    require(closed == counts[2])?;
    check_bounded(labels,outer.as_slice(),counts,ledger,cancel)?;
    drop(outer);
    let boxes = s.boxes.as_slice();
    // 在探针自身之外，别的骨架只在包围探针时才有非零贡献。
    // 每个祖先给出包含面的匹配位减外周匹配位。按深度归纳，沿祖先链相消后，
    // 无界初值与总和为 1 当且仅当探针的真实外邻面恰好是所声明的那一面。
    visit_closed_bounds(g,boxes,ledger,|g,i,j| {
        for (probe,target) in [(i,j),(j,i)] {
            observe(cancel)?;
            let p = a.vertices.as_slice()[low.as_slice()[probe]];
            if !in_box(g,p,boxes[target])? { continue; }
            let value = &mut totals.as_mut_slice()[probe];
            let t = Some(wanted.as_slice()[probe]);
            for &id in s.edges(target) {
                observe(cancel)?;
                let atom = a.atoms.as_slice()[id];
                let left = labels[cycles[2*id]]==t;
                let right = labels[cycles[2*id+1]]==t;
                if left==right { continue; }
                let ends = atom.ends.map(|v| a.vertices.as_slice()[v]);
                let (on,d) = ray::positive_y(g,f.carriers.as_slice()[atom.carrier],ends,p)?;
                require(!on)?;
                *value = value.checked_add(if left { d } else { -d }).ok_or_else(capacity_error)?;
            }
        }
        Ok(())
    })?;
    for &total in totals.as_slice() {
        observe(cancel)?;
        require(total==1)?;
    }
    Ok(())
}

/// 每个局部有界面各开启一个新开分量，无界面只能由外周引用。
fn check_bounded(
    labels:&[Option<Label>], outer:&[bool], counts:[usize;3],
    ledger:&ResourceLedger, cancel:CancellationToken<'_>,
) -> Result<()> {
    let mut interior = filled(ledger,counts[0],false,cancel)?;
    let mut holes = filled(ledger,counts[1],false,cancel)?;
    for (&label,&outside) in labels.iter().zip(outer) {
        observe(cancel)?;
        let (material,id) = label.ok_or_else(rejected)?;
        if outside { continue; }
        let seen = if material {
            interior.as_mut_slice().get_mut(id)
        } else {
            holes.as_mut_slice().get_mut(id.checked_sub(1).ok_or_else(rejected)?)
        }.ok_or_else(rejected)?;
        require(!*seen)?;
        *seen = true;
    }
    for &seen in interior.as_slice().iter().chain(holes.as_slice()) {
        observe(cancel)?;
        require(seen)?;
    }
    Ok(())
}
