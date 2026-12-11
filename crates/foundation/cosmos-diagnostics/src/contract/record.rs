//! 实际形成路径的容量、核心、整行UTF-8和有限事实判别。

use std::string::String;
use cosmos_foundation::{ErrorCode, ErrorStage};
use crate::{facts::*, form_failure_record, FormOutcome, FormationFailure as F, RecordKind as K,
    record::{storage::{Cursor, Line}, context_input::form_input, context_resource::form_resource,
        bytes::{append_bytes, read_byte, write_byte}, text::{BEGIN, END, TRUNCATED}}};
use super::record_facts::{maximum, minimal};

fn formed(facts: &TerminalFailureFacts, capacity: usize) -> (String, K) {
    let mut output = [0xA5; 4096];
    let (bytes, kind) = match form_failure_record(facts, &mut output[..capacity]) {
        FormOutcome::Formed { bytes, kind } => (bytes.to_vec(), kind),
        other => panic!("形成未成功: {other:?}"),
    };
    assert!(bytes.starts_with(BEGIN));
    assert!(bytes.ends_with(END));
    assert!(!bytes.contains(&b'\r') && !bytes.contains(&0));
    assert!(output[bytes.len()..].iter().all(|byte| *byte == 0xA5)
        || kind == K::Simplified); // 简化会覆盖详细失败的未发布前缀，旧尾部不输出。
    (String::from_utf8(bytes).expect("整行UTF-8"), kind)
}

fn input_group(input: &Input) -> String {
    let mut output = [0u8; 2048];
    let mut cursor = Cursor { output: &mut output, used: 0, limit: 2048 };
    let mut line = Line { bytes: [0; 128], used: 0 };
    assert_eq!(form_input(input, &mut cursor, &mut line), Ok(true));
    String::from_utf8(cursor.output[..cursor.used].to_vec()).unwrap()
}

fn resource_group(resource: &Resource) -> String {
    let mut output = [0u8; 2048];
    let mut cursor = Cursor { output: &mut output, used: 0, limit: 2048 };
    let mut line = Line { bytes: [0; 128], used: 0 };
    assert_eq!(form_resource(resource, &mut cursor, &mut line), Ok(true));
    String::from_utf8(cursor.output[..cursor.used].to_vec()).unwrap()
}

#[test]
fn shared_record_original_four_capacities() {
    let facts = maximum(Operation::RationalNormalize, false);
    let (full, kind) = formed(&facts, 1850);
    assert_eq!((kind, full.len()), (K::Detailed, 1812));
    let (truncated, kind) = formed(&facts, 818);
    assert_eq!((kind, truncated.len()), (K::Truncated, 818));
    assert!(truncated.as_bytes().ends_with(&[TRUNCATED, END].concat()));
    assert!(!truncated.contains("触发依据:"));
    let (simple, kind) = formed(&facts, 702);
    assert_eq!((kind, simple.len()), (K::Simplified, 702));
    assert!(simple.contains("操作: Operation::RationalNormalize\n"));
    assert!(simple.contains("原始阶段: ErrorStage::CandidateConstruction=3\n"));
    assert!(simple.contains("机器表示或存储尺寸容量不足 [ErrorCode::RepresentationCapacityExceeded=4]"));
    let mut too_small = [0xA5; 701];
    assert_eq!(form_failure_record(&facts, &mut too_small), FormOutcome::NotFormed {
        detailed: F::RequiredCapacity, simplified: F::RequiredCapacity,
    });
}

#[test]
fn shared_record_new_maximum_and_reserved_boundary() {
    let facts = maximum(Operation::RationalSquare, true);
    for capacity in [2048, 1923, 4096] {
        let (text, kind) = formed(&facts, capacity);
        assert_eq!((kind, text.len()), (K::Detailed, 1885));
        assert!(text.contains("规划动态峰值字节(B): 18446744073709551615\n"));
    }
    let (text, kind) = formed(&facts, 1922);
    assert_eq!((kind, text.len()), (K::Truncated, 1874));
    assert!(!text.contains("发布:"));
    assert!(text.as_bytes().ends_with(&[TRUNCATED, END].concat()));
    assert!(text.contains("清理错误: 机器表示或存储尺寸容量不足"));
}

#[test]
fn shared_record_pointset_signed_coordinates_and_full_body_boundary() {
    let mut facts = maximum(Operation::RationalSquare, true);
    facts.trigger = Trigger::CoordinateRange { x: i64::MIN, y: i64::MIN, axis_limit: u64::MAX };
    let (text, kind) = formed(&facts, 1995);
    assert_eq!((kind, text.len()), (K::Detailed, 1957));
    assert!(text.contains(concat!(
        "触发依据: 点坐标范围 [Trigger::CoordinateRange]\n",
        "原始横坐标（纳米）: -9223372036854775808\n",
        "原始纵坐标（纳米）: -9223372036854775808\n",
        "各轴允许的绝对值（纳米）: 18446744073709551615\n",
    )));
    let (text, kind) = formed(&facts, 1994);
    assert_eq!((kind, text.len()), (K::Truncated, 1946));
    assert!(!text.contains("发布:"));

    facts.position = Position::SignedResultIndex(i64::MIN);
    let (text, kind) = formed(&facts, 1988);
    assert_eq!((kind, text.len()), (K::Detailed, 1950));
    assert!(text.contains("结果读取 [Position::SignedResultIndex], 索引(从0起)=-9223372036854775808\n"));
    let (text, kind) = formed(&facts, 1987);
    assert_eq!((kind, text.len()), (K::Truncated, 1939));

    facts.operation = Operation::PointSetBuild;
    facts.module = Module::PointSet;
    facts.input = Input::PointSet { points: NumberFact::Known(u64::MAX) };
    let (text, kind) = formed(&facts, 2048);
    assert_eq!(kind, K::Detailed);
    assert!(text.contains("构造整纳米点集 [Operation::PointSetBuild]\n模块: PointSet\n"));
    assert!(text.contains("相关输入: 整纳米点数 [Input::PointSet]\n点数: 18446744073709551615\n"));
}

#[test]
fn shared_record_some_priority_zero_and_missing_are_distinct() {
    let mut facts = minimal();
    facts.original.error.stage = Some(ErrorStage::CandidateValidation);
    facts.original.error.input_index = Some(0);
    facts.original.stage_if_absent = MissingFact::NotApplicable;
    facts.original.index_if_absent = MissingFact::Unavailable;
    facts.input = Input::GraphEndpoints {
        declared_vertices: NumberFact::Known(0), sources_len: NumberFact::Unavailable,
        targets_len: NumberFact::NotApplicable,
    };
    let (text, _) = formed(&facts, 2048);
    assert!(text.contains("原始阶段: 候选检查 [ErrorStage::CandidateValidation=4]\n"));
    assert!(text.contains("原始输入索引(从0起): 0\n"));
    assert!(text.contains("声明顶点数: 0\n起点列项数: 未取得\n终点列项数: 不适用\n"));
    assert_eq!(facts.original.error.code, ErrorCode::CandidateRejected);
}

#[test]
fn shared_record_new_input_and_resource_group_bounds() {
    let n = || NumberFact::Known(u64::MAX);
    let endpoints = input_group(&Input::GraphEndpoints { declared_vertices: n(), sources_len: n(), targets_len: n() });
    assert_eq!(endpoints.len(), 165);
    for carrier in [GraphOriginCarrier::Vertex, GraphOriginCarrier::Edge] {
        let group = input_group(&Input::GraphOriginColumn {
            carrier, carrier_count: n(), original_count: n(), offsets_len: n(), targets_len: n(),
        });
        assert_eq!(group.len(), if carrier == GraphOriginCarrier::Vertex { 256 } else { 251 });
        assert!(group.contains(if carrier == GraphOriginCarrier::Vertex {
            "来源载体: 顶点 [GraphOriginCarrier::Vertex]\n"
        } else { "来源载体: 边 [GraphOriginCarrier::Edge]\n" }));
    }
    for (kind, presence, expected) in [
        (GraphReferenceKind::EdgeToVertexFull, n(), 287),
        (GraphReferenceKind::EdgeToVertexFull, NumberFact::NotApplicable, 276),
        (GraphReferenceKind::VertexToEdgePartial, n(), 290),
    ] {
        let group = input_group(&Input::GraphReferenceColumn {
            kind, carrier_count: n(), target_count: n(), values_len: n(), presence_len: presence,
        });
        assert_eq!(group.len(), expected);
        assert!(group.contains(if kind == GraphReferenceKind::EdgeToVertexFull {
            "边到顶点全量 [GraphReferenceKind::EdgeToVertexFull]"
        } else { "顶点到边部分 [GraphReferenceKind::VertexToEdgePartial]" }));
    }
    let plan = resource_group(&Resource::WorkingSetPlan {
        borrowed: n(), control: n(), dynamic_peak: n(), reserved: n(), limit: n(),
    });
    assert_eq!(plan.len(), 283);
    let observed = maximum(Operation::RationalSquare, true);
    assert_eq!(resource_group(&observed.resource).len(), 572);
}

#[test]
fn shared_record_whole_line_utf8_and_first_omission_stops() {
    let facts = maximum(Operation::RationalNormalize, false);
    let (full, _) = formed(&facts, 1850);
    let core = 762;
    let first_optional = full[core..].find('\n').unwrap() + 1;
    let (text, kind) = formed(&facts, core + 56 + first_optional - 1);
    assert_eq!(kind, K::Truncated);
    assert!(!text.contains("触发依据:"));
    assert!(!text.contains("发布:"));
    assert!(text.contains("清理错误:"));
    assert_eq!(text.len(), 818);
    // 在全部可达到的合法容量上，每个成功前缀都须为完整UTF-8且保留边界。
    // 这是同一有限最长事实的实际边界域，不是历史场景或大矩阵。
    for capacity in [0, 1, 41, 42, 55, 56, 660, 701, 702, 703, 817, 818, 819, 1849, 1850] {
        let mut output = [0xA5; 2048];
        if let FormOutcome::Formed { bytes, .. } = form_failure_record(&facts, &mut output[..capacity]) {
            let _ = core::str::from_utf8(bytes).unwrap();
            assert!(bytes.starts_with(BEGIN) && bytes.ends_with(END));
        }
    }
}

#[test]
fn shared_record_checked_bytes_classify_without_partial_commit() {
    assert_eq!(read_byte(&[], 0), Err(F::StorageInvariant));
    assert_eq!(write_byte(&mut [], 0, 1), Err(F::StorageInvariant));
    let mut output = [0xA5; 2];
    let mut used = 0;
    assert_eq!(append_bytes(&mut output, &mut used, 2, b"XYZ"), Err(F::RequiredCapacity));
    assert_eq!((used, output), (0, [0xA5; 2]));
    used = 3;
    assert_eq!(append_bytes(&mut output, &mut used, 2, b""), Err(F::StorageInvariant));
}

#[test]
fn shared_record_finite_mapping_values_are_exact_utf8() {
    use crate::record::{mapping_location::*, mapping_context::*, mapping_error::*};
    let n = || NumberFact::Known(0);
    let check = |text: crate::record::storage::EnumText, chinese: &str, qualified: &str| {
        assert_eq!(text.chinese, chinese.as_bytes());
        assert_eq!(text.qualified, qualified.as_bytes());
        for bytes in [text.chinese, text.qualified] {
            core::str::from_utf8(bytes).unwrap();
            assert!(!bytes.iter().any(|b| [b'\n', b'\r', 0, b'\\'].contains(b)));
            assert!(!bytes.windows(BEGIN.len()).any(|part| part == BEGIN));
        }
    };
    check(map_operation(Operation::GraphRenumbering), "来源图重编号", "Operation::GraphRenumbering");
    check(map_operation(Operation::SourceTree), "静态源层次树", "Operation::SourceTree");
    check(map_operation(Operation::RationalNormalize), "有理数规范化", "Operation::RationalNormalize");
    check(map_operation(Operation::RationalCompare), "有理数精确比较", "Operation::RationalCompare");
    check(map_operation(Operation::NaturalSquare), "自然数完全平方判定", "Operation::NaturalSquare");
    check(map_operation(Operation::RationalSquare), "有理数完全平方判定", "Operation::RationalSquare");
    check(map_site(Site::Unavailable), "未取得", "Site::Unavailable");
    check(map_site(Site::InputPreparation), "输入准备", "Site::InputPreparation");
    check(map_site(Site::ResourcePlanning), "资源规划", "Site::ResourcePlanning");
    check(map_site(Site::ResourceAdmission), "资源准入", "Site::ResourceAdmission");
    check(map_site(Site::Construction), "候选构造", "Site::Construction");
    check(map_site(Site::Validation), "独立检查", "Site::Validation");
    check(map_site(Site::Commit), "提交", "Site::Commit");
    check(map_site(Site::ResultRead), "结果读取", "Site::ResultRead");
    check(map_site(Site::Cleanup), "清理", "Site::Cleanup");
    check(map_position(&Position::Unavailable), "未取得", "Position::Unavailable");
    check(map_position(&Position::NotApplicable), "不适用", "Position::NotApplicable");
    check(map_position(&Position::GraphVertex(0)), "图顶点", "Position::GraphVertex");
    check(map_position(&Position::GraphEdge(0)), "图边", "Position::GraphEdge");
    check(map_position(&Position::OriginalOccurrence(0)), "原始来源出现", "Position::OriginalOccurrence");
    check(map_position(&Position::TreeNode(0)), "树节点", "Position::TreeNode");
    check(map_position(&Position::NumericLimb(0)), "数值limb", "Position::NumericLimb");
    check(map_position(&Position::ResultIndex(0)), "结果读取", "Position::ResultIndex");
    check(map_publication(Publication::Unavailable), "未取得", "Publication::Unavailable");
    check(map_publication(Publication::NotPublished), "尚未发布", "Publication::NotPublished");
    check(map_publication(Publication::Published), "已经发布", "Publication::Published");
    check(map_cleanup(&Cleanup::Unavailable), "未取得", "Cleanup::Unavailable");
    check(map_cleanup(&Cleanup::NotStarted), "尚未开始", "Cleanup::NotStarted");
    check(map_cleanup(&Cleanup::InProgress), "正在进行", "Cleanup::InProgress");
    check(map_cleanup(&Cleanup::NoStorageAcquired), "未取得动态存储", "Cleanup::NoStorageAcquired");
    check(map_cleanup(&Cleanup::Completed), "已完成", "Cleanup::Completed");
    check(map_cleanup(&Cleanup::ErrorReturned(super::record_facts::error(ErrorCode::CandidateRejected))), "返回错误", "Cleanup::ErrorReturned");
    check(map_property_domain(PropertyDomain::Vertex), "顶点", "PropertyDomain::Vertex");
    check(map_property_domain(PropertyDomain::Edge), "边", "PropertyDomain::Edge");
    check(map_property_coverage(PropertyCoverage::Full), "全量", "PropertyCoverage::Full");
    check(map_property_coverage(PropertyCoverage::Partial), "部分", "PropertyCoverage::Partial");
    check(map_ledger_state(LedgerStateFact::Open), "打开", "LedgerStateFact::Open");
    check(map_ledger_state(LedgerStateFact::Sealed), "已封闭", "LedgerStateFact::Sealed");
    check(map_ledger_state(LedgerStateFact::ClosedWithResult), "已随结果关闭", "LedgerStateFact::ClosedWithResult");
    check(map_snapshot_moment(SnapshotMoment::AtFailure), "失败时", "SnapshotMoment::AtFailure");
    check(map_snapshot_moment(SnapshotMoment::AfterCleanup), "清理后", "SnapshotMoment::AfterCleanup");
    check(map_graph_origin_carrier(GraphOriginCarrier::Vertex), "顶点", "GraphOriginCarrier::Vertex");
    check(map_graph_origin_carrier(GraphOriginCarrier::Edge), "边", "GraphOriginCarrier::Edge");
    check(map_graph_reference_kind(GraphReferenceKind::EdgeToVertexFull), "边到顶点全量", "GraphReferenceKind::EdgeToVertexFull");
    check(map_graph_reference_kind(GraphReferenceKind::VertexToEdgePartial), "顶点到边部分", "GraphReferenceKind::VertexToEdgePartial");
    check(map_trigger(&Trigger::Unavailable), "未取得", "Trigger::Unavailable");
    check(map_trigger(&Trigger::NotApplicable), "不适用", "Trigger::NotApplicable");
    check(map_trigger(&Trigger::CheckedAddOverflow { left: 0, right: 0 }), "受检加法不可表示", "Trigger::CheckedAddOverflow");
    check(map_trigger(&Trigger::CheckedMultiplyOverflow { left: 0, right: 0 }), "受检乘法不可表示", "Trigger::CheckedMultiplyOverflow");
    check(map_trigger(&Trigger::BitCapacity { actual: NumberFact::Known(0), allowed: NumberFact::Known(0) }), "位容量约束", "Trigger::BitCapacity");
    check(map_trigger(&Trigger::SlotCapacity { actual: NumberFact::Known(0), allowed: NumberFact::Known(0) }), "槽容量约束", "Trigger::SlotCapacity");
    check(map_trigger(&Trigger::ElementCount { actual: NumberFact::Known(0), allowed: NumberFact::Known(0) }), "元素数量约束", "Trigger::ElementCount");
    check(map_trigger(&Trigger::ByteBudget { requested: NumberFact::Known(0), available: NumberFact::Known(0) }), "资源字节约束", "Trigger::ByteBudget");
    check(map_trigger(&Trigger::AllocationRequest { bytes: NumberFact::Known(0) }), "实际存储申请", "Trigger::AllocationRequest");
    check(map_trigger(&Trigger::CandidateCheck), "候选检查未通过", "Trigger::CandidateCheck");
    check(map_trigger(&Trigger::ZeroDivisor), "除数为零", "Trigger::ZeroDivisor");
    check(map_input(&Input::Unavailable), "未取得", "Input::Unavailable");
    check(map_input(&Input::NotApplicable), "不适用", "Input::NotApplicable");
    check(map_input(&Input::GraphTopology { old_vertices: n(), new_vertices: n(), old_edges: n(), new_edges: n(), vertex_permutation_len: n(), edge_permutation_len: n() }), "图拓扑与排列", "Input::GraphTopology");
    check(map_input(&Input::GraphOrigins { vertices: n(), edges: n(), original_count: n(), vertex_occurrences: n(), edge_occurrences: n() }), "图来源关系", "Input::GraphOrigins");
    check(map_input(&Input::GraphProperty { domain: PropertyDomain::Vertex, coverage: PropertyCoverage::Full, domain_len: n(), values_len: n(), presence_len: n() }), "图标量属性", "Input::GraphProperty");
    check(map_input(&Input::SourceTree { source_occurrences: n(), nodes: n(), parents_len: n(), bitmap_bytes: n() }), "静态源层次树", "Input::SourceTree");
    check(map_input(&Input::NaturalPair { left_bits: n(), right_bits: n(), left_limbs: n(), right_limbs: n(), output_bit_limit: n(), output_slots: n(), initialized_slots: n() }), "自然数及输出存储", "Input::NaturalPair");
    check(map_input(&Input::GraphEndpoints { declared_vertices: n(), sources_len: n(), targets_len: n() }), "图端点列", "Input::GraphEndpoints");
    check(map_input(&Input::GraphOriginColumn { carrier: GraphOriginCarrier::Vertex, carrier_count: n(), original_count: n(), offsets_len: n(), targets_len: n() }), "图来源列", "Input::GraphOriginColumn");
    check(map_input(&Input::GraphReferenceColumn { kind: GraphReferenceKind::EdgeToVertexFull, carrier_count: n(), target_count: n(), values_len: n(), presence_len: n() }), "图实体引用列", "Input::GraphReferenceColumn");
    check(map_resource(&Resource::Unavailable), "未取得", "Resource::Unavailable");
    check(map_resource(&Resource::NotApplicable), "不适用", "Resource::NotApplicable");
    check(map_resource(&Resource::Planned { borrowed: n(), control: n(), payload: n(), reserved: n(), limit: n() }), "账目前规划", "Resource::Planned");
    check(map_resource(&Resource::Observed { state: LedgerStateFact::Open, moment: SnapshotMoment::AtFailure, borrowed: 0, control: 0, used: 0, pending: 0, reserved: 0, high_water: 0, limit: 0, current_request: n() }), "真实账目快照", "Resource::Observed");
    check(map_resource(&Resource::WorkingSetPlan { borrowed: n(), control: n(), dynamic_peak: n(), reserved: n(), limit: n() }), "工作集规划", "Resource::WorkingSetPlan");
    check(map_resource(&Resource::ObservedWithPlan { state: LedgerStateFact::Open, moment: SnapshotMoment::AtFailure, borrowed: 0, control: 0, used: 0, pending: 0, reserved: 0, high_water: 0, limit: 0, current_request: n(), planned_dynamic_peak: n() }), "真实账目与动态规划", "Resource::ObservedWithPlan");
    check(map_error_code(ErrorCode::CoordinateOutOfRange), "输入坐标超出声明范围", "ErrorCode::CoordinateOutOfRange");
    check(map_error_code(ErrorCode::ContractMismatch), "输入或调用合同不匹配", "ErrorCode::ContractMismatch");
    check(map_error_code(ErrorCode::InputSizeExceeded), "输入规模超出声明上限", "ErrorCode::InputSizeExceeded");
    check(map_error_code(ErrorCode::RepresentationCapacityExceeded), "机器表示或存储尺寸容量不足", "ErrorCode::RepresentationCapacityExceeded");
    check(map_error_code(ErrorCode::BudgetExceeded), "操作资源预算不足", "ErrorCode::BudgetExceeded");
    check(map_error_code(ErrorCode::AllocationFailed), "实际分配失败", "ErrorCode::AllocationFailed");
    check(map_error_code(ErrorCode::Cancelled), "已响应外部取消", "ErrorCode::Cancelled");
    check(map_error_code(ErrorCode::CandidateRejected), "候选未通过检查", "ErrorCode::CandidateRejected");
    check(map_error_code(ErrorCode::InternalInvariantViolation), "库内不变量或调用上下文被违反", "ErrorCode::InternalInvariantViolation");
    check(map_error_code(ErrorCode::ResultIndexOutOfRange), "结果读取索引越界", "ErrorCode::ResultIndexOutOfRange");
    check(map_error_stage(ErrorStage::InputValidation), "输入检查", "ErrorStage::InputValidation");
    check(map_error_stage(ErrorStage::ResourceAdmission), "资源准入", "ErrorStage::ResourceAdmission");
    check(map_error_stage(ErrorStage::CandidateConstruction), "候选构造", "ErrorStage::CandidateConstruction");
    check(map_error_stage(ErrorStage::CandidateValidation), "候选检查", "ErrorStage::CandidateValidation");
    check(map_error_stage(ErrorStage::Commit), "提交", "ErrorStage::Commit");
    assert_eq!(map_missing(MissingFact::Unavailable), "未取得".as_bytes());
    assert_eq!(map_missing(MissingFact::NotApplicable), "不适用".as_bytes());
    assert_eq!(map_module(Module::Unavailable), "未取得".as_bytes());
    assert_eq!(map_module(Module::Base), "cosmos-foundation".as_bytes());
    assert_eq!(map_module(Module::Memory), "cosmos-memory".as_bytes());
    assert_eq!(map_module(Module::Runtime), "cosmos-runtime".as_bytes());
    assert_eq!(map_module(Module::Index), "cosmos-index".as_bytes());
    assert_eq!(map_module(Module::GraphSchema), "cosmos-graph-schema".as_bytes());
    assert_eq!(map_module(Module::GraphProducer), "cosmos-graph-producer".as_bytes());
    assert_eq!(map_module(Module::GraphChecker), "cosmos-graph-checker".as_bytes());
    assert_eq!(map_module(Module::GraphOps), "cosmos-graph-ops".as_bytes());
    assert_eq!(map_module(Module::Numeric), "cosmos-numeric".as_bytes());
}

#[test]
fn shared_record_all_context_group_bounds() {
    use crate::record::context_trigger::form_trigger;
    let n = || NumberFact::Known(u64::MAX);
    for (trigger, expected) in [
        (Trigger::Unavailable, 47), (Trigger::NotApplicable, 49),
        (Trigger::CheckedAddOverflow { left: u64::MAX, right: u64::MAX }, 139),
        (Trigger::CheckedMultiplyOverflow { left: u64::MAX, right: u64::MAX }, 144),
        (Trigger::BitCapacity { actual: n(), allowed: n() }, 123),
        (Trigger::SlotCapacity { actual: n(), allowed: n() }, 124),
        (Trigger::ElementCount { actual: n(), allowed: n() }, 133),
        (Trigger::ByteBudget { requested: n(), available: n() }, 131),
        (Trigger::AllocationRequest { bytes: n() }, 100),
        (Trigger::CandidateCheck, 62), (Trigger::ZeroDivisor, 50),
    ] {
        let mut buffer = [0; 2048];
        let mut cursor = Cursor { output: &mut buffer, used: 0, limit: 2048 };
        let mut line = Line { bytes: [0;128], used: 0 };
        assert_eq!(form_trigger(&trigger, &mut cursor, &mut line), Ok(true));
        assert_eq!(cursor.used, expected);
    }
    for (input, expected) in [
        (Input::Unavailable, 45), (Input::NotApplicable, 47),
        (Input::GraphTopology { old_vertices: n(), new_vertices: n(), old_edges: n(), new_edges: n(), vertex_permutation_len: n(), edge_permutation_len: n() }, 269),
        (Input::GraphOrigins { vertices: n(), edges: n(), original_count: n(), vertex_occurrences: n(), edge_occurrences: n() }, 236),
        (Input::GraphProperty { domain: PropertyDomain::Vertex, coverage: PropertyCoverage::Partial, domain_len: n(), values_len: n(), presence_len: n() }, 256),
        (Input::SourceTree { source_occurrences: n(), nodes: n(), parents_len: n(), bitmap_bytes: n() }, 196),
    ] {
        assert_eq!(input_group(&input).len(), expected);
    }
    for (resource, expected) in [
        (Resource::Unavailable, 51), (Resource::NotApplicable, 53),
        (Resource::Planned { borrowed: n(), control: n(), payload: n(), reserved: n(), limit: n() }, 270),
    ] {
        assert_eq!(resource_group(&resource).len(), expected);
    }
    assert_eq!(resource_group(&maximum(Operation::RationalNormalize, false).resource).len(), 505);
    let mixed = resource_group(&Resource::WorkingSetPlan {
        borrowed: NumberFact::Known(0), control: NumberFact::Unavailable,
        dynamic_peak: NumberFact::NotApplicable, reserved: n(), limit: n(),
    });
    assert!(mixed.contains("规划借用字节(B): 0\n规划控制字节(B): 未取得\n规划动态峰值字节(B): 不适用\n"));
}
