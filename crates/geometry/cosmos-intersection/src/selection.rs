//! 候选点按值消费，全部裁决完成才形成可交付集合。
use crate::{CandidatePoints, ExactPoint, candidate_kind::CandidateKind};
use cosmos_foundation::Result;

pub(crate) fn select<'o>(
    candidates: CandidatePoints<'o>,
    mut contains: impl FnMut(&ExactPoint<'o>) -> Result<bool>,
) -> Result<CandidatePoints<'o>> {
    let points = match candidates.points {
        CandidateKind::Empty => CandidateKind::Empty,
        CandidateKind::One(p) => {
            if contains(&p)? {
                CandidateKind::One(p)
            } else {
                CandidateKind::Empty
            }
        }
        CandidateKind::Two(p, q) => {
            let keep_p = contains(&p)?;
            let keep_q = contains(&q)?;
            match (keep_p, keep_q) {
                (true, true) => CandidateKind::Two(p, q),
                (true, false) => CandidateKind::One(p),
                (false, true) => CandidateKind::One(q),
                (false, false) => CandidateKind::Empty,
            }
        }
    };
    Ok(CandidatePoints { points })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        LineCircleInput, line_circle_candidates, line_circle_capacity,
        rational_steps::constant,
        storage::{chunks, work},
    };
    use cosmos_foundation::{CancellationToken, Error, ErrorCode};
    use cosmos_numeric::RationalSlot;

    #[test]
    fn second_filter_failure_discards_first_retained_point() {
        let token = CancellationToken::empty();
        let mut scratch = [0u32; 64];
        let mut arithmetic = work(chunks::<8>(&mut scratch, 8));
        let (mut zn, mut zd, mut on, mut od) = ([0; 1], [0; 1], [0; 1], [0; 1]);
        let z = constant(
            0,
            RationalSlot {
                numerator: &mut zn,
                denominator: &mut zd,
            },
            &mut arithmetic,
            token,
        )
        .unwrap();
        let o = constant(
            1,
            RationalSlot {
                numerator: &mut on,
                denominator: &mut od,
            },
            &mut arithmetic,
            token,
        )
        .unwrap();
        let capacity = line_circle_capacity(1).unwrap();
        let mut buffer = [0; 512];
        let mut output = [0; 128];
        let candidates = line_circle_candidates(
            LineCircleInput {
                a: &o,
                b: &z,
                c: &z,
                h: &z,
                k: &z,
                radius_squared: &o,
            },
            &mut buffer,
            &mut output,
            &capacity,
            token,
        )
        .unwrap();
        assert_eq!(candidates.len(), 2);
        let mut visits = 0;
        let failure = select(candidates, |_| {
            visits += 1;
            if visits == 1 {
                Ok(true)
            } else {
                Err(Error::new(ErrorCode::Cancelled))
            }
        })
        .err()
        .unwrap();
        assert_eq!(visits, 2);
        assert_eq!(failure.code, ErrorCode::Cancelled);
    }
}
