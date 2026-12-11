use super::{
    SimilarityOrientation, atoms::Atoms, circles::{Anchors, Circles}, draft::{CheckedImage, Draft},
    edges::Edges, incidence::{Incidence, Walk}, numeric::{self, BorrowedPoint, Image, Read}, output::Candidate,
    points::Points, split::SplitWork,
    super::{PreparedRegion, PublishedRegionEdge, RegionPoint, encode::Writer, payload::Payload,
        prepare_empty_region, separate::compare::{self, Keys}, shape::Shape},
};
use crate::error::{cancel_at, capacity_error, observe_at};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_intersection::{PointInput, RationalInputLimbs, RationalSimilarity};
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_numeric::{FieldStorage, RationalRef};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};
use core::mem::size_of;

/// @brief 构造并独立核对一般有理相似的规范区域，保持解析线弧、材料侧和同点经过。
/// @pre 各阶段同用一份受控账目。原区域冻结且已检。参数幅值保持不可变直到返回。
/// @post 先逆验全部实际像，再按目标必要点重组共同细分并核验冻结。无全局求交或重造面。
/// @complexity E 条源边、P 个源点、L 位实际操作数许可。排序及精确关系的保守耗时为
/// O((E+P)log(E+P+1)L³)，控制槽 O(E+P)，精确载荷按实际字数，数值暂存 O(L) 位复用。
#[inline(never)]
pub(super) fn prepare<'l>(
    source: &Payload<'_>, inputs: [RationalInputLimbs<'_>; 4], orientation: SimilarityOrientation,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>, before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedRegion<'l>> {
    let admitted = cancel_at(ErrorStage::ResourceAdmission);
    let validate_input = parameter_error;
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let parameter_bits = numeric::parameter_bits(inputs)?.max(1);
    let source_bits = numeric::input_bits(source, cancel).map_err(admitted)?;
    let mut read = Read::new(source_bits.max(parameter_bits), ledger, cancel).map_err(admitted)?;
    let [a, b, tx, ty] = numeric::parameters(inputs, &mut read).map_err(validate_input)?;
    let reverse = orientation == SimilarityOrientation::Reversing;
    let transform = RationalSimilarity::from_column([&a, &b], reverse, [&tx, &ty], cancel).map_err(validate_input)?;
    if source.shape.edges == 0 {
        return prepare_empty_region(ledger, cancel).map_err(construct);
    }

    let mut image = Image::new(source_bits, parameter_bits, ledger, cancel).map_err(admitted)?;
    let draft = Draft::build(source, &transform, &mut read, &mut image, ledger, cancel).map_err(construct)?;
    drop(read);
    let draft = draft.verify(source, &transform, parameter_bits, ledger, cancel).map_err(validate)?;

    let circles = Circles::classify(source, ledger, cancel).map_err(validate)?;
    let image_bits = numeric::input_bits(&draft.data, cancel).map_err(validate)?;
    let mut read = Read::new(image_bits, ledger, cancel).map_err(admitted)?;
    let anchors = Anchors::build(&circles, &draft, &mut read, &mut image, ledger, cancel).map_err(construct)?;
    drop(image);
    drop(read);

    let anchor_data = anchors.payload();
    let bits = image_bits.max(numeric::input_bits(&anchor_data, cancel).map_err(validate)?);
    {
        let mut read = Read::new(bits, ledger, cancel).map_err(admitted)?;
        anchors.verify(&circles, &draft, bits, &mut read, ledger, cancel).map_err(validate)?;
    }
    let mut keys = Keys::new(&[
        Payload { shape: draft.data.shape, words: draft.data.words },
        Payload { shape: anchor_data.shape, words: anchor_data.words },
    ], ledger, cancel).map_err(admitted)?;
    let points = Points::build([&draft.data, &anchor_data], &circles, &mut keys, ledger, cancel).map_err(construct)?;
    let atoms = {
        let mut work = SplitWork::new(bits, ledger, cancel).map_err(admitted)?;
        let atoms = Atoms::build(&draft, &points, &circles, &mut work, ledger, cancel).map_err(construct)?;
        atoms.check(&draft, &points, &circles, &mut work, cancel).map_err(validate)?;
        atoms
    };
    let edges = Edges::build(&draft, &points, &atoms, &mut keys, ledger, cancel).map_err(construct)?;
    let incidence = Incidence::build(&draft, &points, &atoms, &edges, ledger, cancel).map_err(construct)?;
    observe_at(cancel, ErrorStage::CandidateConstruction)?;
    Candidate { image: &draft, circles: &circles, points: &points, atoms: &atoms, edges: &edges, incidence: &incidence }
        .prepare(&mut keys, ledger, cancel, before_freeze)
}

pub(super) fn control() -> Result<u64> {
    let local = size_of::<(
        [Draft<'_>; 3], [CheckedImage<'_>; 3], [Shape; 12], [Payload<'_>; 12],
        [Read<'_, '_>; 7], [Image<'_>; 5], [FieldStorage<'_, 16>; 4], [RationalRef<'_, '_>; 90],
        [RationalSimilarity<'_, '_, '_>; 5], [RationalInputLimbs<'_>; 16], [PointInput<'_, '_, '_>; 16],
        [BorrowedPoint<'_>; 12], [RegionPoint<'_>; 12], [PublishedRegionEdge<'_>; 16],
        [Anchors<'_>; 4], [Circles<'_>; 4], [Points<'_, '_>; 4], [SplitWork<'_, '_>; 4],
        [Atoms<'_>; 4], [Edges<'_>; 4], [Walk; 8], [Incidence<'_>; 4], [Candidate<'_, '_, '_>; 4],
        [BudgetedScratch<'_, u32>; 16], [Writer<'_, '_>; 6],
        [BudgetedBuffer<'_, u32, Building>; 4], [BudgetedBuffer<'_, u32, Frozen>; 4],
        [BufferLayout<u32>; 5], [usize; 160], [CancellationToken<'_>; 20],
    )>() as u64;
    local.checked_add(compare::control_bytes())
        .and_then(|n| n.checked_add(cosmos_support_checker::contour_event_numeric_leaf_bytes()?))
        .ok_or_else(capacity_error)
}

fn parameter_error(mut error: Error) -> Error {
    if error.code == ErrorCode::ContractMismatch && error.stage.is_none() {
        error.stage = Some(ErrorStage::InputValidation);
    }
    cancel_at(ErrorStage::InputValidation)(error)
}