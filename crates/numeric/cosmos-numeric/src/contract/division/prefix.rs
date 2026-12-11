//! 高位余数前缀的独立恒等式、跨字位界和两种输出模式。
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use crate::{
    div_rem_prefix::init_div_prefix, div_rem_work::divide_work,
    natural_from_canonical_limbs as natural,
};

fn words(value: u128) -> std::vec::Vec<u32> {
    let bytes = value.to_le_bytes();
    let mut words: std::vec::Vec<_> = bytes.chunks_exact(4)
        .map(|word| u32::from_le_bytes(word.try_into().unwrap())).collect();
    while words.last() == Some(&0) {
        words.pop();
    }
    words
}

#[test]
fn prefix_handles_zero_one_and_cross_word_remaining_bits() {
    let token = CancellationToken::empty();
    let d = 0x1_cafe_1234_5678_9abc_u128;
    for (q, r) in [
        (0, 1_u128 << 63), (0, d - 1), (1, 0), (1, 37),
        (1 << 30, (1_u128 << 64) - 41),
        (1 << 31, (1_u128 << 64) - 41),
        (1 << 32, (1_u128 << 64) - 41),
    ] {
        let u_words = words(q*d + r);
        let d_words = words(d);
        let q_words = words(q);
        let r_words = words(r);
        let u = natural(&u_words, token).unwrap();
        let d = natural(&d_words, token).unwrap();
        let r_work = 3;
        let mut quotient = [17; 5];
        let mut remainder = [19; 4];
        let (q_used, r_used) = divide_work(
            &u, &d, Some(&mut quotient), &mut remainder, r_work, token,
        ).unwrap();
        assert_eq!((q_used, r_used), (q_words.len(), r_words.len()));
        assert_eq!((&quotient[..q_used], &remainder[..r_used]), (q_words.as_slice(), r_words.as_slice()));
        assert!(quotient[q_used..u_words.len()].iter().all(|&word| word == 0));
        assert!(quotient[u_words.len()..].iter().all(|&word| word == 17));
        assert!(remainder[r_used..r_work].iter().all(|&word| word == 0));
        assert_eq!(remainder[r_work], 19);

        let expected = remainder;
        remainder.fill(19);
        assert_eq!(divide_work(&u, &d, None, &mut remainder, r_work, token).unwrap(), (0, r_used));
        assert_eq!(remainder, expected);
    }
}

#[test]
fn prefix_crosses_the_256_word_boundary_and_keeps_dirty_tails() {
    let token = CancellationToken::empty();
    // d = 2^8224−1，u = 2^8224+5，故 q=1、r=6。
    let d_words = [u32::MAX; 257];
    let mut u_words = [0; 258];
    u_words[0] = 5;
    u_words[257] = 1;
    let d = natural(&d_words, token).unwrap();
    let u = natural(&u_words, token).unwrap();
    let mut quotient = [17; 259];
    let mut remainder = [19; 259];
    assert_eq!(
        divide_work(&u, &d, Some(&mut quotient), &mut remainder, 258, token).unwrap(),
        (1, 1),
    );
    assert_eq!((quotient[0], remainder[0]), (1, 6));
    assert!(quotient[1..258].iter().all(|&word| word == 0));
    assert!(remainder[1..258].iter().all(|&word| word == 0));
    assert_eq!((quotient[258], remainder[258]), (17, 19));

    let expected = remainder;
    remainder.fill(19);
    assert_eq!(divide_work(&u, &d, None, &mut remainder, 258, token).unwrap(), (0, 1));
    assert_eq!(remainder, expected);

    let state = CancellationState::new();
    state.request_cancel();
    remainder[..258].fill(0);
    let error = init_div_prefix(&u_words, 2, 8223, &mut remainder, 258, state.token()).unwrap_err();
    assert_eq!(error.code, ErrorCode::Cancelled);
    assert!(remainder[..258].iter().all(|&word| word == 0));
    assert_eq!(remainder[258], 19);
}
