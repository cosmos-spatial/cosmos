//! 逆向同时读取两个已核来源和实际冻结结果。用事件三侧的集合成员状态独立证明并交。
use super::super::rows::{records,Span};
use super::super::{PublishedAlgebraicProjection as Image, check, result::Directory, scalar::compare, super::Arena};
use crate::{error::{observe,require},publication::line_projection::ProjectionSetOperation as Op};
use core::cmp::Ordering::{Equal,Greater,Less};
use cosmos_foundation::Result;

struct Cursor<'a> {
    dir: Directory<'a>,
    remaining: usize,
    inside: bool,
}

impl<'a> Cursor<'a> {
    fn new(dir: Directory<'a>) -> Self {
        Self { remaining:dir.len(), dir, inside:false }
    }

    /// 当前开间已在一行内时，下一事件是左端。否则先遇到右端。
    fn peek(&self) -> Result<Option<&'a [u32]>> {
        if self.remaining == 0 {
            require(!self.inside)?;
            return Ok(None);
        }
        let [a,b] = self.dir.interval(self.remaining-1)?;
        Ok(Some(if self.inside { a } else { b }))
    }

    /// 返回事件的右开间、点上、左开间三个状态。单点不向任一侧延伸。
    fn consume(&mut self, hit: bool) -> Result<[bool;3]> {
        let right = self.inside;
        if !hit { return Ok([right;3]); }
        require(self.remaining > 0)?;
        if right || self.dir.is_point(self.remaining-1)? {
            self.remaining -= 1;
            self.inside = false;
        } else {
            self.inside = true;
        }
        Ok([right,true,self.inside])
    }
}

/// 行序和单点位影响事件读取，先从两端真值核对二者。
fn validate(w: &mut Arena<'_,'_>, out: &Directory<'_>) -> Result<()> {
    let mut previous = None;
    for i in 0..out.len() {
        observe(w.cancel)?;
        let [a,b] = out.interval(i)?;
        let order = compare(w,a,b)?;
        require(order != Greater && out.is_point(i)? == (order == Equal))?;
        if let Some(p) = previous { require(compare(w,p,a)? == Less)?; }
        previous = Some(b);
    }
    Ok(())
}

/// @brief 按三流的最大剩余端点取事件。每个事件同时消费所有等值端点，三侧分别核真值表。
/// @pre 候选仅引用已发布端点。先用其原始字核完实际载荷，全程不接受新表达式。
/// @post 三流耗尽，最左侧与最右侧均空，所有端点与事件间开间完全覆盖。
/// @complexity 两源和输出共 N 行，O(N+1) 次精确比较，三个游标，无事件表。
/// @thread_safety 仅借用原始冻结目录，核验独享算术工作区。
pub(super) fn verify(
    w: &mut Arena<'_,'_>, inputs: [&Image;2], op: Op, rows: &[Span<'_>], words: &[u32],
) -> Result<()> {
    let out = Directory::read(words)?;
    check::bind(inputs[0].frame()?.inputs(),&out,rows,records,w.cancel)?;
    require(check::same_frame(out.frame()?.inputs(),inputs[1].frame()?,w.cancel)?)?;
    validate(w,&out)?;
    let mut streams = [
        Cursor::new(Directory::read(inputs[0].0.as_slice())?),
        Cursor::new(Directory::read(inputs[1].0.as_slice())?),
        Cursor::new(out),
    ];
    loop {
        observe(w.cancel)?;
        let mut next: Option<&[u32]> = None;
        let mut hits = [false;3];
        for (i,stream) in streams.iter().enumerate() {
            let Some(x) = stream.peek()? else { continue; };
            if let Some(y) = next {
                match compare(w,x,y)? {
                    Less => continue,
                    Equal => { hits[i] = true; continue; }
                    Greater => {}
                }
            }
            next = Some(x);
            hits = [false;3];
            hits[i] = true;
        }
        if next.is_none() { return Ok(()); }
        let a = streams[0].consume(hits[0])?;
        let b = streams[1].consume(hits[1])?;
        let actual = streams[2].consume(hits[2])?;
        for i in 0..3 {
            let wanted = match op {
                Op::Union => a[i] || b[i],
                Op::Intersection => a[i] && b[i],
            };
            require(wanted == actual[i])?;
        }
    }
}
