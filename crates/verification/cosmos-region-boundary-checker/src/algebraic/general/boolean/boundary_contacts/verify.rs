//! 由真实经过分别建立两组端点集合。不查询候选生成所用的带符号经过或顶点标志。
use super::*;

/// @pre 嵌入已核每个单调片的精确平铺和所有切口，split 已绑定原输入。
/// @post 逐一核对共同开原子以及剔除共同曲段闭包后的全部孤点。
/// @complexity 每个经过、原子和顶点只作常数次处理，不枚举高价点上的经过对。
pub(super) fn check(
    a: &Arrangement<'_>, split: usize, result: &Selected<'_>, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let n = a.atoms.len();
    let v = a.vertices.len();
    require(result.curves.as_slice().len() == n && result.points.as_slice().len() == v)?;
    let mut first = filled(ledger, n, false, cancel)?;
    let mut second = filled(ledger, n, false, cancel)?;
    let mut on_first = filled(ledger, v, false, cancel)?;
    let mut on_second = filled(ledger, v, false, cancel)?;
    for occurrence in a.occurrences.as_slice() {
        observe(cancel)?;
        let (open, closed) = if occurrence.fragment < split {
            (&mut first, &mut on_first)
        } else {
            (&mut second, &mut on_second)
        };
        let i = occurrence.atom;
        require(!open.as_slice()[i])?;
        open.as_mut_slice()[i] = true;
        for k in a.atoms.as_slice()[i].ends { closed.as_mut_slice()[k] = true; }
    }
    for (i, atom) in a.atoms.as_slice().iter().enumerate() {
        observe(cancel)?;
        let (left, right) = (first.as_slice()[i], second.as_slice()[i]);
        require(left || right)?;
        require(result.curves.as_slice()[i] == (left && right))?;
        if left && right {
            // 从第一组端点集合扣除闭包即可。后面求交时不会重报分支或相切端点。
            for k in atom.ends { on_first.as_mut_slice()[k] = false; }
        }
    }
    for i in 0..v {
        observe(cancel)?;
        let isolated = on_first.as_slice()[i] && on_second.as_slice()[i];
        require(result.points.as_slice()[i] == isolated)?;
    }
    Ok(())
}
