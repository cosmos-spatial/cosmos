//! 包围骨架的有界周期给出直接父面。不是每条游走都新建一个面。
use super::*;

type Rows<'l> = BudgetedScratch<'l,[usize;3]>;

/// @pre 每个骨架的局部外周及朝左探针已从实际嵌入取得。
/// @post 按最内包围归并开面。点接触通过同一骨架进入闭材料分量。
/// @complexity 除盒索引及实际候选目标边探测外，按原子、经过、周期线性处理。
pub(super) fn build<'l>(
    g: &mut Geometry<'_, '_>, f: &Fragments<'_>, a: &Arrangement<'_>, c: &Coverage<'_,2>,
    s: &Groups<'_>, ledger: &'l ResourceLedger,
) -> Result<(Rows<'l>,[usize;3])> {
    let cancel = g.eval.cancel;
    let n = c.rotation.cycle_count;
    let cycles = c.rotation.cycles.as_slice();
    let mut parents = filled(ledger,s.boxes.len(),[usize::MAX,n,0],cancel)?;
    let mut winding = filled(ledger,n,0i64,cancel)?;
    let boxes = s.boxes.as_slice();
    visit_closed_bounds(g,boxes,ledger,|g,i,j| {
        for (probe,target) in [(i,j),(j,i)] {
            observe(cancel)?;
            // 真包围使最小横坐标严格变小。组按最左点排序，最大有效序号就是直接包围者。
            let parent = &mut parents.as_mut_slice()[probe];
            if target >= probe || (parent[0]!=usize::MAX && target <= parent[0]) { continue; }
            let p = a.vertices.as_slice()[s.anchors.as_slice()[probe]];
            if !in_box(g,p,boxes[target])? { continue; }
            let scores = winding.as_mut_slice();
            for &id in s.edges(target) {
                observe(cancel)?;
                let atom = a.atoms.as_slice()[id];
                let ends = atom.ends.map(|v| a.vertices.as_slice()[v]);
                let (on,d) = ray::edge(g,f.carriers.as_slice()[atom.carrier],ends,p)?;
                require(!on)?;
                for (cycle,sign) in [(cycles[2*id],d),(cycles[2*id+1],-d)] {
                    scores[cycle] = scores[cycle].checked_add(sign).ok_or_else(capacity_error)?;
                }
            }
            // 逐个清空本次触及的周期，避免对每个候选全清或全扫。
            let mut hit = None;
            for &id in s.edges(target) {
                observe(cancel)?;
                for h in [2*id,2*id+1] {
                    let cycle = cycles[h];
                    let delta = core::mem::take(&mut scores[cycle]);
                    if delta == 1 {
                        require(hit.is_none())?;
                        hit = Some([target,cycle,usize::from(c.material(h))]);
                    } else {
                        require(delta==0 || (delta == -1 && cycle == s.outer.as_slice()[target]))?;
                    }
                }
            }
            if let Some(link) = hit { *parent = link; }
        }
        Ok(())
    })?;
    drop(winding);
    let mut face = filled(ledger,n,0usize,cancel)?;
    for (i,key) in face.as_mut_slice().iter_mut().enumerate() { observe(cancel)?; *key = i; }
    let mut closed = filled(ledger,s.boxes.len(),0usize,cancel)?;
    for (group,&[parent,link,material]) in parents.as_slice().iter().enumerate() {
        observe(cancel)?;
        face.as_mut_slice()[s.outer.as_slice()[group]] = link;
        closed.as_mut_slice()[group] = if material == 1 { closed.as_slice()[parent] } else { group };
    }
    drop(parents);
    let mut rows = filled(ledger,f.blocks.len(),[usize::MAX;3],cancel)?;
    for pass in a.occurrences.as_slice() {
        observe(cancel)?;
        let atom = a.atoms.as_slice()[pass.atom];
        let h = 2*pass.atom + usize::from(atom.delta<0);
        let group = s.owners.as_slice()[atom.ends[0]];
        let id = f.pieces.as_slice()[pass.fragment].source;
        rows.as_mut_slice()[id] = [
            face.as_slice()[cycles[h]],face.as_slice()[cycles[h^1]],closed.as_slice()[group],
        ];
    }
    let counts = number(rows.as_mut_slice(),n,ledger,cancel)?;
    Ok((rows,counts))
}

/// 原边顺序决定局部编号，只有补集预留无界外部 0。
fn number(
    rows:&mut [[usize;3]], infinity:usize, ledger:&ResourceLedger, cancel:CancellationToken<'_>,
) -> Result<[usize;3]> {
    let len = infinity.checked_add(1).ok_or_else(capacity_error)?;
    let mut names = filled(ledger,len,[usize::MAX;3],cancel)?;
    names.as_mut_slice()[infinity][1] = 0;
    let mut counts = [0usize;3];
    for row in rows {
        observe(cancel)?;
        for col in 0..3 {
            let name = &mut names.as_mut_slice().get_mut(row[col]).ok_or_else(rejected)?[col];
            if *name==usize::MAX {
                *name = counts[col].checked_add(usize::from(col==1)).ok_or_else(capacity_error)?;
                counts[col] = counts[col].checked_add(1).ok_or_else(capacity_error)?;
            }
            row[col] = *name;
        }
    }
    Ok(counts)
}
