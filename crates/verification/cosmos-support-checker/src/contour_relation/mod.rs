mod capacity;
mod classify;
mod incidence;
mod kind;
mod passage_key;
mod payload;
mod raw;
mod result;
mod run;
mod visits;

#[cfg(test)]
mod tests;

pub use capacity::{ContourRelationCapacity, contour_relation_capacity};
pub use kind::{
    ContourPassageKind, ContourRelationConclusionKind, ContourRelationKind,
    ContourSelfRelationConclusionKind,
};
pub use result::{
    ContourPassage, ContourRelationConclusion, ContourRelationReport, OriginalFragmentPosition,
};
pub use run::{ContourRelationStorage, recognize_contour_relation};
pub use raw::{
    ContourSelfRelationConclusion, RawContourBatch, recognize_raw_contour_relation,
    recognize_integer_cross_contour_relation, recognize_integer_self_relation, recognize_raw_self_relation,
};
