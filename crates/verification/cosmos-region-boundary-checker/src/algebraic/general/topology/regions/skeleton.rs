//! 按精确顶点相接分组，同一骨架上的材料均属于同一闭分量。
use super::*;

/// @pre 顶点按 (x,y) 排序，半边环从正 x 轴开始，原子在两轴单调。
/// @post 每个非空骨架记录覆盖盒、最左端点、向左扇区和所含原子。
/// @complexity O(V+E) 次访问及精确比较，队列与分组暂存均同账。
pub(super) fn collect<'l>(
    g: &mut Geometry<'_, '_>, f: &Fragments<'_>, a: &Arrangement<'_>, c: &Coverage<'_,2>,
    ledger: &'l ResourceLedger,
) -> Result<Groups<'l>> {
    let cancel = g.eval.cancel;
    let points = a.vertices.as_slice();
    let atoms = a.atoms.as_slice();
    let mut owners = filled(ledger,points.len(),usize::MAX,cancel)?;
    let mut queue = filled(ledger,points.len(),0usize,cancel)?;
    let mut boxes = Buffer::new(ledger,0)?;
    let mut anchors = Buffer::new(ledger,0)?;
    let mut outer = Buffer::new(ledger,0)?;
    for (root,&start) in points.iter().enumerate() {
        observe(cancel)?;
        if owners.as_slice()[root]!=usize::MAX { continue; }
        let group = anchors.push(root,cancel)?;
        // 整个骨架处于该点右侧的闭半平面。取负 x 方向之前的最后一支。
        let mut half = *c.ring(root).last().ok_or_else(rejected)?;
        for &h in c.ring(root) {
            observe(cancel)?;
            let atom = atoms[h/2];
            if !Germ::new(atom,f.carriers.as_slice()[atom.carrier],h%2!=0).half(g,start)? {
                half = h;
            }
        }
        outer.push(c.rotation.cycles.as_slice()[half],cancel)?;
        let (mut lo,mut hi) = (start,start);
        let (mut read,mut end) = (0,1);
        queue.as_mut_slice()[0] = root;
        owners.as_mut_slice()[root] = group;
        while read < end {
            observe(cancel)?;
            let v = queue.as_slice()[read];
            read += 1;
            for axis in 0..2 {
                let x = points[v][axis];
                if g.cmp(x,lo[axis])?==Ordering::Less { lo[axis] = x; }
                if g.cmp(x,hi[axis])?==Ordering::Greater { hi[axis] = x; }
            }
            for &edge in c.ring(v) {
                observe(cancel)?;
                let dest = atoms[edge/2].ends[1-edge%2];
                if owners.as_slice()[dest]!=usize::MAX { continue; }
                owners.as_mut_slice()[dest] = group;
                queue.as_mut_slice()[end] = dest;
                end += 1;
            }
        }
        boxes.push([lo,hi],cancel)?;
    }
    drop(queue);
    let [offsets,ids] = group_atoms(ledger,a,owners.as_slice(),boxes.len(),cancel)?;
    Ok(Groups { owners,boxes,anchors,outer,offsets,ids })
}
