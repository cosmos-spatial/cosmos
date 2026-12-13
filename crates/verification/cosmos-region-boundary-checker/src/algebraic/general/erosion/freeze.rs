use super::{
    curves::{Run,direction,start},
    super::{buffer::Buffer,events::Arrangement,generate::Fragments,geometry::{Carrier,Geometry},
        numbers::{Numbers,Value},view::{AlgebraicArcView,AlgebraicBoundaryPieceView,AlgebraicScalarView,AlgebraicSegmentView}},
};
use crate::error::{cancel_at,capacity_error,observe,rejected,require};
use cosmos_foundation::{CancellationToken,ErrorStage,Result};
use cosmos_intersection::ArcDirection;
use cosmos_memory::{BufferLayout,SharedBuffer};
use cosmos_runtime::{BudgetedBuffer,PreparedResult,ResourceLedger};

const CURVE:usize=9;
const POINT:usize=2;

/// 自持普通内缩余曲线。边界类型的借用视图用于读取同一解析线段和圆弧字段。
pub struct PublishedErosionCurves(pub(super) Option<SharedBuffer<u32>>);

impl PublishedErosionCurves {
    /// 返回完整冻结载荷、共享控制和拥有者的受控借用费用。
    pub fn borrowed_bytes(&self) -> Result<u64> {
        (core::mem::size_of::<Self>() as u64)
            .checked_add(self.0.as_ref().map_or(0, SharedBuffer::allocation_bytes)).ok_or_else(capacity_error)
    }
    /// 同步调用计量实际冻结载荷及共享控制区间。
    pub fn borrowed_allocation_ranges(&self)->Result<[[usize;2];2]> {
        self.0.as_ref().map_or(Ok([[0;2];2]),SharedBuffer::borrowed_allocation_ranges)
    }
    pub fn len(&self)->usize {self.0.as_ref().map_or(0,|words|words.as_slice()[0] as usize)}

    pub fn piece(&self,index:usize)->Option<AlgebraicBoundaryPieceView<'_>> {
        let data=Packed::read(self.0.as_ref()?.as_slice(),CURVE).ok()?;
        let &[kind,a,b,c,r,x,y,u,v]=data.record(index).ok()? else {return None;};
        let ends=[[data.value(x).ok()?,data.value(y).ok()?],[data.value(u).ok()?,data.value(v).ok()?]];
        let [a,b,c]=[data.value(a).ok()?,data.value(b).ok()?,data.value(c).ok()?];
        Some(if kind==0 {
            AlgebraicBoundaryPieceView::Segment(AlgebraicSegmentView {normal:[a,b],offset:c,endpoints:ends})
        } else {
            AlgebraicBoundaryPieceView::Arc(AlgebraicArcView {center:[a,b],radius_squared:c,
                radius:data.value(r).ok()?,endpoints:ends,direction:ArcDirection::Counterclockwise})
        })
    }
}

/// 自持普通内缩孤立点。坐标幅值仅借用当前结果。
pub struct PublishedErosionPoints(pub(super) Option<SharedBuffer<u32>>);

impl PublishedErosionPoints {
    /// 返回完整冻结载荷、共享控制和拥有者的受控借用费用。
    pub fn borrowed_bytes(&self) -> Result<u64> {
        (core::mem::size_of::<Self>() as u64)
            .checked_add(self.0.as_ref().map_or(0, SharedBuffer::allocation_bytes)).ok_or_else(capacity_error)
    }
    /// 同步调用计量实际冻结载荷及共享控制区间。
    pub fn borrowed_allocation_ranges(&self)->Result<[[usize;2];2]> {
        self.0.as_ref().map_or(Ok([[0;2];2]),SharedBuffer::borrowed_allocation_ranges)
    }
    pub fn len(&self)->usize {self.0.as_ref().map_or(0,|words|words.as_slice()[0] as usize)}

    pub fn point(&self,index:usize)->Option<[AlgebraicScalarView<'_>;2]> {
        let data=Packed::read(self.0.as_ref()?.as_slice(),POINT).ok()?;
        let &[x,y]=data.record(index).ok()? else {return None;};
        Some([data.value(x).ok()?,data.value(y).ok()?])
    }
}

pub(super) fn curves<'l>(
    g:&mut Geometry<'_, '_>,a:&Arrangement<'_>,f:&Fragments<'_>,runs:&[Run],ledger:&'l ResourceLedger,
) -> Result<Option<PreparedResult<'l,u32>>> {
    if runs.is_empty() {return Ok(None);}
    let zero=g.integer(0)?;
    let cancel=g.eval.cancel;
    let values=|run:Run| {
        let atom=a.atoms.as_slice()[run.first/2];
        let carrier=f.carriers.as_slice()[atom.carrier];
        let [a0,b,c]=carrier.coefficients();
        let radius=match carrier {Carrier::Line(_)=>zero,Carrier::Circle {radius,..}=>radius};
        let [[x,y],[u,v]]=[start(a,run.first),start(a,run.last^1)].map(|id|a.vertices.as_slice()[id]);
        [a0,b,c,radius,x,y,u,v]
    };
    let mut draft=Draft::new(runs.len(),CURVE,ledger)?;
    for &run in runs {
        observe(cancel)?;
        draft.table.push(u32::from(direction(a,run.first).is_some()),cancel)?;
        draft.write(&g.numbers,values(run),cancel)?;
    }
    let frozen=draft.finish(runs.len(),ledger,cancel)?;
    let data=Packed::read(frozen.as_slice(),CURVE)?;
    require(data.table.len()/CURVE==runs.len())?;
    let mut offset=0;
    let validate=cancel_at(ErrorStage::CandidateValidation);
    for (i,&run) in runs.iter().enumerate() {
        observe(cancel).map_err(validate)?;
        let [kind,ids @ ..]=data.record(i)? else {return Err(rejected());};
        require(*kind==u32::from(direction(a,run.first).is_some()))?;
        data.bind(ids,&g.numbers,values(run),&mut offset,cancel).map_err(validate)?;
    }
    require(offset==data.numbers.len())?;
    frozen.try_prepare_shared().map(Some).map_err(|(error,_)|error)
}

pub(in crate::algebraic::general) fn points<'l>(
    g:&Geometry<'_, '_>,a:&Arrangement<'_>,selected:&[bool],ledger:&'l ResourceLedger,
) -> Result<Option<PreparedResult<'l,u32>>> {
    let cancel=g.eval.cancel;
    let mut count=0;
    for &included in selected {
        observe(cancel)?;
        count+=usize::from(included);
    }
    if count==0 {return Ok(None);}
    let sources=||a.vertices.as_slice().iter().zip(selected);
    let mut draft=Draft::new(count,POINT,ledger)?;
    for (&p,&included) in sources() {
        observe(cancel)?;
        if included {draft.write(&g.numbers,p,cancel)?;}
    }
    let frozen=draft.finish(count,ledger,cancel)?;
    let data=Packed::read(frozen.as_slice(),POINT)?;
    require(data.table.len()/POINT==count)?;
    let (mut row,mut offset)=(0,0);
    let validate=cancel_at(ErrorStage::CandidateValidation);
    for (&p,&included) in sources() {
        observe(cancel).map_err(validate)?;
        if included {
            data.bind(data.record(row)?,&g.numbers,p,&mut offset,cancel).map_err(validate)?;
            row+=1;
        }
    }
    require(row==count && offset==data.numbers.len())?;
    frozen.try_prepare_shared().map(Some).map_err(|(error,_)|error)
}

struct Draft<'l> { table:Buffer<'l,u32>, numbers:Numbers<'l> }

impl<'l> Draft<'l> {
    fn new(n:usize,stride:usize,ledger:&'l ResourceLedger)->Result<Self> {
        let slots=n.checked_mul(stride).ok_or_else(capacity_error)?;
        Ok(Self {table:Buffer::new(ledger,slots)?,numbers:Numbers::new(ledger)?})
    }

    fn write<const N:usize>(&mut self,source:&Numbers<'_>,values:[Value;N],cancel:CancellationToken<'_>)->Result<()> {
        for value in values {
            self.table.push(self.numbers.copy(source,value,cancel)?.position(),cancel)?;
        }
        Ok(())
    }

    fn finish(self,n:usize,ledger:&'l ResourceLedger,cancel:CancellationToken<'_>)
        ->Result<BudgetedBuffer<'l,u32,cosmos_memory::Frozen>>
    {
        let size=self.table.len().checked_add(self.numbers.words().len())
            .and_then(|sum|sum.checked_add(1)).ok_or_else(capacity_error)?;
        let mut owner=BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(size as u64)?)?;
        let mut loan=owner.loan();
        loan.append(u32::try_from(n).map_err(|_|capacity_error())?)?;
        for chunk in self.table.as_slice().chunks(256).chain(self.numbers.words().chunks(256)) {
            observe(cancel)?;
            for &word in chunk {loan.append(word)?;}
        }
        owner.freeze(size).map_err(|(error,_)|error)
    }
}

struct Packed<'a> { table:&'a [u32], numbers:&'a [u32], stride:usize }

impl<'a> Packed<'a> {
    fn read(words:&'a [u32],stride:usize)->Result<Self> {
        let (&n,remaining)=words.split_first().ok_or_else(rejected)?;
        let size=(n as usize).checked_mul(stride).ok_or_else(capacity_error)?;
        let (table,numbers)=remaining.split_at_checked(size).ok_or_else(rejected)?;
        Ok(Self {table,numbers,stride})
    }

    fn record(&self,index:usize)->Result<&'a [u32]> {
        let start=index.checked_mul(self.stride).ok_or_else(rejected)?;
        self.table.get(start..start.checked_add(self.stride).ok_or_else(rejected)?).ok_or_else(rejected)
    }

    fn value(&self,id:u32)->Result<AlgebraicScalarView<'a>> {
        Numbers::from_words(self.numbers,id as usize).map(AlgebraicScalarView)
    }

    fn bind<const N:usize>(
        &self,ids:&[u32],source:&Numbers<'_>,values:[Value;N],offset:&mut usize,cancel:CancellationToken<'_>,
    ) -> Result<()> {
        require(ids.len()==N)?;
        for (&id,actual) in ids.iter().zip(values) {
            require(id as usize==*offset)?;
            let length=*self.numbers.get(*offset).ok_or_else(rejected)? as usize;
            *offset=offset.checked_add(length).and_then(|n|n.checked_add(1)).ok_or_else(capacity_error)?;
            self.value(id)?.0.exact_record(source.get(actual)?,cancel)?;
        }
        Ok(())
    }
}
