//! 两个圆上方向分别给出一个正底根。按共同正分母恢复齐次点，不做共轭除法。

use super::{Measure, arithmetic::Arithmetic, distance, value::Work};
use crate::{ClearanceFootKind, ClearanceSupport, segment_profile::{Leaf, Square, row}};
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::RadicalWorkspace;

// d<2^126。按实根权估计 X<2^158，平移后 <2^159，模平方与叉积平方分别 <2^319、2^382。
// 两侧交叉常数 <2^446，根内式 <2^762。消根后差 <2^1789，消两个底根至多 7156 位。
// 乘加双操作数预检 14314 位。坐标及分母 17 行，分母平方 1 行，两个度量各 15 行，比较 18 行。
const WIDTH: usize = 512;
const ROWS: usize = 96;

pub fn circular_distance_words() -> Result<usize> { RadicalWorkspace::words(ROWS,2,WIDTH) }

type V = [i64; 2];
fn invalid() -> Error { Error::new(ErrorCode::ContractMismatch) }

fn square(v: V) -> Result<i128> {
    if v == [0,0] || v.iter().any(|x| x.unsigned_abs() > 2_000_000_000) { return Err(invalid()); }
    let [x,y] = v.map(i128::from);
    Ok(x*x+y*y)
}

/// @brief 比较同一源支撑圆上两条射线对应真点到各自目标的已验最短距离。
/// @pre center、半径平方和非零方向与原源绑定。两项足点类型分别来自相同下标的真实位置。
/// @post 允许两根相等或相依，保持严格比较与等号。失败或取消不交付。
/// @complexity 本次独占 circular_distance_words 字区，至多两个正底根，局部行号不逃逸。
pub fn compare_directions(
    center: [i32; 2], r: i128, rays: [V; 2], features: [(ClearanceSupport,ClearanceFootKind); 2],
    words: &mut [u32], cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
    if !(1..=8_000_000_000_000_000_000).contains(&r)
        || center.iter().any(|x| x.unsigned_abs() > 1_000_000_000)
    {
        return Err(invalid());
    }
    let q = [square(rays[0])?,square(rays[1])?];
    let [left,right] = q.map(|x| Leaf::new(r*x));
    let roots = [&left.value(cancel)?,&right.value(cancel)?];
    let mut w = RadicalWorkspace::new(words,ROWS,&roots,WIDTH,cancel)?;
    let d = row(&mut w,Square::integer(q[0]*q[1]),0,cancel)?;
    let mut xy = [[0;2];2];
    for i in 0..2 {
        for (j,&origin) in center.iter().enumerate() {
            // d·C + vᵢ qⱼ √(r qᵢ)。C·d 可超过 i128，须在行表内相乘。
            let scalar = row(&mut w,Square::integer(i128::from(origin)),0,cancel)?;
            let base = w.mul(d,scalar)?;
            let factor = Leaf::new(i128::from(rays[i][j])*q[1-i]);
            let offset = w.row(&[(1 << i,&factor.value(cancel)?)])?;
            xy[i][j] = w.add(base,offset)?;
        }
    }
    let [a,b] = features;
    let mut field = Field { w:&mut w, cancel };
    distance::evaluate_pair(&mut field,xy,d,a,Measure::Target(b.0,b.1))
}

// 一行就是两个底根所张成域中的一个实值，不再叠加额外的外根对。
struct Field<'a,'s,'r,'c> {
    w: &'a mut Work<'s,'r,'c>,
    cancel: CancellationToken<'a>,
}

impl Arithmetic for Field<'_, '_, '_, '_> {
    type N = usize;
    fn zero(&mut self) -> Result<usize> { self.w.integer(0) }
    fn add(&mut self, x: usize, y: usize) -> Result<usize> { self.w.add(x,y) }
    fn sub(&mut self, x: usize, y: usize) -> Result<usize> { self.w.sub(x,y) }
    fn mul(&mut self, x: usize, y: usize) -> Result<usize> { self.w.mul(x,y) }
    fn square(&mut self, x: usize) -> Result<usize> { self.w.mul(x,x) }
    fn scale(&mut self, x: usize, k: i128) -> Result<usize> {
        let factor = row(self.w,Square::integer(k),0,self.cancel)?;
        self.w.mul(x,factor)
    }
    fn sign(&mut self, x: usize) -> Result<Ordering> { self.w.sign(x) }
}
