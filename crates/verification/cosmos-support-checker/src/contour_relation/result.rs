use super::{
    kind::{ContourPassageKind, ContourRelationConclusionKind, ContourRelationKind},
    payload::{Passage, Relation},
};
use crate::error::{overflow, rejected};
use cosmos_foundation::Result;
use cosmos_intersection::EventMerge;

/// 本次原输入内从零开始的轮廓和该轮廓内的片段位置。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OriginalFragmentPosition {
    contour: u64,
    fragment: u64,
}

impl OriginalFragmentPosition {
    pub(super) fn from_source(events: &EventMerge<'_, '_, '_, '_, '_>, source: usize) -> Result<Self> {
        let original = events.source(source).ok_or_else(rejected)?;
        Ok(Self {
            contour: u64::try_from(original.contour()).map_err(|_| overflow())?,
            fragment: u64::try_from(original.fragment_index()).map_err(|_| overflow())?,
        })
    }

    pub fn contour(&self) -> u64 {
        self.contour
    }

    pub fn fragment(&self) -> u64 {
        self.fragment
    }
}

/// 整批已核轮廓的识别结论。持有来源的值，可脱离本次输入和暂存保存。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ContourRelationConclusion(pub(super) Option<ContourRelationReport>);

impl ContourRelationConclusion {
    pub fn kind(&self) -> ContourRelationConclusionKind {
        match self.0 {
            Some(_) => ContourRelationConclusionKind::HasRelation,
            None => ContourRelationConclusionKind::NoRelation,
        }
    }

    pub fn report(&self) -> Option<ContourRelationReport> {
        self.0
    }
}

/// 一处实际关系的自持只读来源。序号按识别时的提交次序解释。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ContourRelationReport(pub(super) Relation);

impl ContourRelationReport {
    /// 同一轮廓的局部报告移回批次目录，片段位置和有序连接保持原样。
    pub(super) fn at_batch_contour(self, contour: u64) -> Self {
        let position = |mut position: OriginalFragmentPosition| {
            position.contour = contour;
            position
        };
        let passage = |ContourPassage(passage)| ContourPassage(match passage {
            Passage::Interior(fragment) => Passage::Interior(position(fragment)),
            Passage::Join(pair) => Passage::Join(pair.map(position)),
            Passage::OpenStart(fragment) => Passage::OpenStart(position(fragment)),
            Passage::OpenEnd(fragment) => Passage::OpenEnd(position(fragment)),
        });
        Self(match self.0 {
            Relation::Crossing(pair) => Relation::Crossing(pair.map(passage)),
            Relation::Contact(pair) => Relation::Contact(pair.map(passage)),
            Relation::Overlap(pair) => Relation::Overlap(pair.map(position)),
        })
    }

    pub fn kind(&self) -> ContourRelationKind {
        match self.0 {
            Relation::Crossing(_) => ContourRelationKind::Crossing,
            Relation::Contact(_) => ContourRelationKind::Contact,
            Relation::Overlap(_) => ContourRelationKind::Overlap,
        }
    }

    /// 穿越或接触处的两次经过。两者之间没有输出次序保证。
    pub fn passages(&self) -> Option<[ContourPassage; 2]> {
        match self.0 {
            Relation::Crossing(pair) | Relation::Contact(pair) => Some(pair),
            Relation::Overlap(_) => None,
        }
    }

    /// 同一非零开边的两个不同原始出现。两者之间没有输出次序保证。
    pub fn overlap(&self) -> Option<[OriginalFragmentPosition; 2]> {
        match self.0 {
            Relation::Overlap(pair) => Some(pair),
            Relation::Crossing(_) | Relation::Contact(_) => None,
        }
    }
}

/// 一次真实经过的自持只读来源。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ContourPassage(pub(super) Passage);

impl ContourPassage {
    pub fn kind(&self) -> ContourPassageKind {
        match self.0 {
            Passage::Interior(_) => ContourPassageKind::Interior,
            Passage::Join(_) => ContourPassageKind::Join,
            Passage::OpenStart(_) => ContourPassageKind::OpenStart,
            Passage::OpenEnd(_) => ContourPassageKind::OpenEnd,
        }
    }

    /// 片段内部或真实开放端部的单个原始出现。
    pub fn fragment(&self) -> Option<OriginalFragmentPosition> {
        match self.0 {
            Passage::Interior(position) | Passage::OpenStart(position) | Passage::OpenEnd(position) => {
                Some(position)
            }
            Passage::Join(_) => None,
        }
    }

    /// 顺序接头的原始出现，先前片段、后续片段，保持闭合末首次序。
    pub fn join(&self) -> Option<[OriginalFragmentPosition; 2]> {
        match self.0 {
            Passage::Join(pair) => Some(pair),
            Passage::Interior(_) | Passage::OpenStart(_) | Passage::OpenEnd(_) => None,
        }
    }
}
