//! 仅登记五个真实资源阶段；不建立运行期模式enum或回调。
mod fill;
pub(super) use fill::fill_round_trip;
mod after_gcd;
pub(super) use after_gcd::after_gcd_round_trip;
mod after_numerator;
pub(super) use after_numerator::after_numerator_round_trip;
mod after_denominator;
pub(super) use after_denominator::after_denominator_round_trip;
mod inexact;
pub(super) use inexact::inexact_round_trip;
