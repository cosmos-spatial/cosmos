//! RBF01 单一合同宿主：固定值/数学与存储尺寸失败分组。
//! 期望值来自手列边界或 u128 数学参考，不依赖待测 helper。

use cosmos_foundation::checked::*;
use cosmos_foundation::{Error, ErrorCode, ErrorStage, Result, StorageExtent, checked_storage_extent};

mod values_and_math {
    use super::*;

    #[test]
    fn error_and_native_result_values() {
        fn assert_value_traits<T: Copy + Clone + core::fmt::Debug + PartialEq + Eq>() {}
        assert_value_traits::<ErrorCode>();
        assert_value_traits::<ErrorStage>();
        assert_value_traits::<Error>();
        assert_value_traits::<StorageExtent>();
        assert!(!core::mem::needs_drop::<Error>());
        assert!(!core::mem::needs_drop::<StorageExtent>());

        let codes = [
            ErrorCode::CoordinateOutOfRange, ErrorCode::ContractMismatch,
            ErrorCode::InputSizeExceeded, ErrorCode::RepresentationCapacityExceeded,
            ErrorCode::BudgetExceeded, ErrorCode::AllocationFailed, ErrorCode::Cancelled,
            ErrorCode::CandidateRejected, ErrorCode::InternalInvariantViolation,
            ErrorCode::ResultIndexOutOfRange,
        ];
        for (i, code) in codes.into_iter().enumerate() {
            assert_eq!(code as u32, i as u32 + 1);
            let error = Error::new(code);
            assert_eq!(error, Error { code, stage: None, input_index: None });
        }
        let stages = [
            ErrorStage::InputValidation, ErrorStage::ResourceAdmission,
            ErrorStage::CandidateConstruction, ErrorStage::CandidateValidation, ErrorStage::Commit,
        ];
        for (i, stage) in stages.into_iter().enumerate() {
            assert_eq!(stage as u32, i as u32 + 1);
        }
        let original = Error {
            code: ErrorCode::CandidateRejected,
            stage: Some(ErrorStage::CandidateValidation),
            input_index: Some(u64::MAX),
        };
        let copied = original;
        let failure: Result<u64> = Err(copied);
        let native: core::result::Result<u64, Error> = failure;
        assert_eq!(native, Err(original));
        let success: Result<u64> = Ok(u64::MAX);
        assert_eq!(success, Ok(u64::MAX));

        if cfg!(debug_assertions) {
            fn show<T>(name: &str) {
                println!("layout {name}: size={} align={}", core::mem::size_of::<T>(), core::mem::align_of::<T>());
            }
            show::<ErrorCode>("ErrorCode");
            show::<ErrorStage>("ErrorStage");
            show::<Option<ErrorStage>>("Option<ErrorStage>");
            show::<Option<u64>>("Option<u64>");
            show::<Error>("Error");
            show::<Result<u64>>("Result<u64>");
            show::<StorageExtent>("StorageExtent");
            println!("platform usize_bits={} isize_max={}", usize::BITS, isize::MAX);
        }
    }

    #[test]
    fn integer_boundaries_and_non_power_of_two_alignment() {
        let max = u64::MAX;
        assert_eq!(checked_add(0, max), Some(max));
        assert_eq!(checked_add(max - 1, 1), Some(max));
        assert_eq!(checked_add(max, 1), None);
        assert_eq!(checked_sub(max, max), Some(0));
        assert_eq!(checked_sub(0, 1), None);
        assert_eq!(checked_mul(0, max), Some(0));
        assert_eq!(checked_mul(max, 1), Some(max));
        assert_eq!(checked_mul(max / 2, 2), Some(max - 1));
        assert_eq!(checked_mul(max / 2 + 1, 2), None);
        assert_eq!(checked_ceil_div(7, 3), Some(3));
        assert_eq!(checked_ceil_div(6, 3), Some(2));
        assert_eq!(checked_ceil_div(0, 1), Some(0));
        assert_eq!(checked_ceil_div(0, 0), None);
        assert_eq!(checked_ceil_div(max, 0), None);
        assert_eq!(checked_ceil_div(max, 1), Some(max));
        assert_eq!(checked_ceil_div(max, 2), Some(1 << 63));
        assert_eq!(checked_ceil_div(max, max), Some(1));
        assert_eq!(checked_align_up(0, 3), Some(0));
        assert_eq!(checked_align_up(7, 3), Some(9));
        assert_eq!(checked_align_up(7, 6), Some(12));
        assert_eq!(checked_align_up(12, 6), Some(12));
        assert_eq!(checked_align_up(0, 0), None);
        assert_eq!(checked_align_up(max, 1), Some(max));
        assert_eq!(checked_align_up(max - 1, 2), Some(max - 1));
        assert_eq!(checked_align_up(max, 2), None);
        assert_eq!(checked_align_up(max, 3), Some(max));
        assert_eq!(checked_align_up(max, 6), None);
        assert_eq!(checked_align_up(1, max), Some(max));
    }

    fn bounded_u64(value: u128) -> Option<u64> {
        if value <= u64::MAX as u128 { Some(value as u64) } else { None }
    }

    fn compare_arithmetic_to_u128(a: u64, b: u64) {
        let wide_a = a as u128;
        let wide_b = b as u128;
        assert_eq!(checked_add(a, b), bounded_u64(wide_a + wide_b), "add {a} {b}");
        let difference = if a >= b { Some((wide_a - wide_b) as u64) } else { None };
        assert_eq!(checked_sub(a, b), difference, "sub {a} {b}");
        assert_eq!(checked_mul(a, b), bounded_u64(wide_a * wide_b), "mul {a} {b}");
        let ceil = if b == 0 { None } else { bounded_u64((wide_a + wide_b - 1) / wide_b) };
        assert_eq!(checked_ceil_div(a, b), ceil, "ceil {a} {b}");
        let aligned = if b == 0 { None } else { bounded_u64(((wide_a + wide_b - 1) / wide_b) * wide_b) };
        assert_eq!(checked_align_up(a, b), aligned, "align {a} {b}");
    }

    #[test]
    fn independent_u128_reference_for_small_domain_and_extremes() {
        for a in 0..=32 {
            for b in 0..=16 {
                compare_arithmetic_to_u128(a, b);
            }
        }
        for a in [0, 1, 2, u64::MAX / 2, u64::MAX - 1, u64::MAX] {
            for b in [0, 1, 2, 3, 6, u64::MAX] {
                compare_arithmetic_to_u128(a, b);
            }
        }
    }

    #[test]
    fn platform_conversions_and_subrange_boundaries() {
        for value in [0, 1, u64::MAX] {
            let expected = if value as u128 <= usize::MAX as u128 { Some(value as usize) } else { None };
            assert_eq!(checked_u64_to_usize(value), expected);
        }
        for value in [0, 1, usize::MAX] {
            let expected = if value as u128 <= u64::MAX as u128 { Some(value as u64) } else { None };
            assert_eq!(checked_usize_to_u64(value), expected);
        }
        assert_eq!(checked_subrange(0, 0, 0), Some(0));
        assert_eq!(checked_subrange(5, 5, 0), Some(5));
        assert_eq!(checked_subrange(5, 3, 2), Some(5));
        assert_eq!(checked_subrange(5, 6, 0), None);
        assert_eq!(checked_subrange(5, 3, 3), None);
        assert_eq!(checked_subrange(u64::MAX, u64::MAX, 0), Some(u64::MAX));
        assert_eq!(checked_subrange(u64::MAX, u64::MAX, 1), None);
        assert_eq!(checked_subrange(u64::MAX, 1, u64::MAX), None);
    }
}

mod extent {
    use super::*;

    fn capacity_failure(stage: Option<ErrorStage>) -> Error {
        Error { code: ErrorCode::RepresentationCapacityExceeded, stage, input_index: None }
    }

    fn assert_sizes(result: Result<StorageExtent>, payload: u64, rounded: u64, request: usize) {
        match result {
            Ok(extent) => {
                let copied = extent;
                assert_eq!(extent, copied);
                assert_eq!(extent.payload_bytes(), payload);
                assert_eq!(extent.rounded_bytes(), rounded);
                assert_eq!(extent.request_size(), request);
            }
            Err(error) => panic!("期望完整尺寸，实际失败：{error:?}"),
        }
    }

    #[test]
    fn successful_extents_and_zero_count() {
        let failure = capacity_failure(Some(ErrorStage::ResourceAdmission));
        assert_sizes(checked_storage_extent(3, 5, 6, 18, failure), 15, 18, 18);
        assert_sizes(checked_storage_extent(3, 2, 3, 6, failure), 6, 6, 6);
        assert_sizes(checked_storage_extent(0, u64::MAX, 6, 0, failure), 0, 0, 0);
        assert_sizes(checked_storage_extent(0, 1, u64::MAX, 0, failure), 0, 0, 0);
        let invariant_failure = Error::new(ErrorCode::InternalInvariantViolation);
        assert_sizes(checked_storage_extent(1, 1, 1, 1, invariant_failure), 1, 1, 1);
    }

    #[test]
    fn every_size_failure_preserves_complete_allowed_error() {
        let stages = [
            None, Some(ErrorStage::InputValidation), Some(ErrorStage::ResourceAdmission),
            Some(ErrorStage::CandidateConstruction), Some(ErrorStage::CandidateValidation),
            Some(ErrorStage::Commit),
        ];
        for code in [ErrorCode::RepresentationCapacityExceeded, ErrorCode::InternalInvariantViolation] {
            for stage in stages {
                let failure = Error { code, stage, input_index: None };
                assert_eq!(checked_storage_extent(u64::MAX, 2, 1, u64::MAX, failure), Err(failure));
                assert_eq!(checked_storage_extent(u64::MAX, 1, 2, u64::MAX, failure), Err(failure));
                assert_eq!(checked_storage_extent(3, 5, 6, 17, failure), Err(failure));
                if let Ok(max) = u64::try_from(isize::MAX) {
                    assert_eq!(checked_storage_extent(max + 1, 1, 1, u64::MAX, failure), Err(failure));
                }
            }
        }
    }

    #[test]
    fn platform_storage_limit_is_distinct_from_unsigned_capacity() {
        let failure = capacity_failure(Some(ErrorStage::CandidateConstruction));
        if let Ok(max) = u64::try_from(isize::MAX) {
            assert_sizes(checked_storage_extent(max, 1, 1, max, failure), max, max, isize::MAX as usize);
            assert_eq!(checked_u64_to_usize(max + 1), Some(isize::MAX as usize + 1));
            assert_eq!(checked_storage_extent(max + 1, 1, 1, u64::MAX, failure), Err(failure));
            assert_eq!(checked_storage_extent(max, 1, 2, u64::MAX, failure), Err(failure));
        }
        if usize::BITS < 64 {
            let outside_usize = (usize::MAX as u128 + 1) as u64;
            assert_eq!(checked_u64_to_usize(outside_usize), None);
            assert_eq!(checked_storage_extent(outside_usize, 1, 1, u64::MAX, failure), Err(failure));
        }
    }

    #[test]
    fn invalid_parameters_are_checked_even_for_zero_count() {
        let failure = capacity_failure(Some(ErrorStage::Commit));
        let expected = Error { code: ErrorCode::InternalInvariantViolation, stage: failure.stage, input_index: None };
        for count in [0, u64::MAX] {
            assert_eq!(checked_storage_extent(count, 0, 1, 0, failure), Err(expected));
            assert_eq!(checked_storage_extent(count, 2, 0, 0, failure), Err(expected));
            assert_eq!(checked_storage_extent(count, 0, 0, 0, failure), Err(expected));
        }
    }

    #[test]
    fn invalid_failure_context_precedes_arithmetic_overflow() {
        let invalid_codes = [
            ErrorCode::CoordinateOutOfRange, ErrorCode::ContractMismatch, ErrorCode::InputSizeExceeded,
            ErrorCode::BudgetExceeded, ErrorCode::AllocationFailed, ErrorCode::Cancelled,
            ErrorCode::CandidateRejected, ErrorCode::ResultIndexOutOfRange,
        ];
        for code in invalid_codes {
            let failure = Error { code, stage: Some(ErrorStage::CandidateValidation), input_index: None };
            let expected = Error { code: ErrorCode::InternalInvariantViolation, stage: failure.stage, input_index: None };
            assert_eq!(checked_storage_extent(0, 1, 1, u64::MAX, failure), Err(expected));
            assert_eq!(checked_storage_extent(u64::MAX, 2, 1, u64::MAX, failure), Err(expected));
        }
        for code in [ErrorCode::RepresentationCapacityExceeded, ErrorCode::InternalInvariantViolation] {
            for index in [0, u64::MAX] {
                for stage in [None, Some(ErrorStage::ResourceAdmission)] {
                    let failure = Error { code, stage, input_index: Some(index) };
                    let expected = Error { code: ErrorCode::InternalInvariantViolation, stage, input_index: None };
                    assert_eq!(checked_storage_extent(0, 1, 1, u64::MAX, failure), Err(expected));
                    assert_eq!(checked_storage_extent(u64::MAX, 2, 1, u64::MAX, failure), Err(expected));
                }
            }
        }
    }
}
