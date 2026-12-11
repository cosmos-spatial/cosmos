#![no_std]
#![forbid(unsafe_code)]

//! 共享的稠密精确多项式、低次实根候选与代数覆盖核对。

mod arithmetic;
mod coverage;
mod dense;
mod identity;
mod lift;
mod modular;
mod modulus;
mod normalize;
mod prime;
mod produce;
mod recombine;
mod roots;
mod seed;
mod square_free;
mod verify;
mod workspace;

pub use arithmetic::{add, derivative, div_rem_monic, multiply, subtract};
pub use coverage::{Coverage, LowDegreeCandidates, low_degree_words};
pub use dense::Polynomial;
pub use identity::{ProductTerm, Rectangle, check_identity};
pub use modular::{modular_div_rem_monic, modular_multiply, modular_power};
pub use produce::low_degree_candidates;
pub use roots::{RootCandidate, Roots};
pub use verify::check_low_degree_coverage;
pub use workspace::Workspace;
