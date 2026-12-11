//! 一般规划的宽整数独参；期望只依赖声明长度、手写公式及公开共享控制布局。
use cosmos_foundation::CancellationState;
use cosmos_memory::SharedControlLayout;
use super::{add, narrow};
use super::super::super::{planning, planning_types::PlanningProgress, raw::RawGraphInputs};

/// 核三个有限形状的十一布局、动态峰值和真实调用计划。
/// expected_control 由上层完整逐父独参提供，不读取被测费用查询生成期望。
/// 片中的零只服务长度规划；这里不构造 Source、Request 或签发图语义资格。
/// 所有乘加先在 u128 中完成，再检验 u64 可表达性；时间与空间 O(1)。
/// 本地输入与 state 在调用期间存活；只验证规划，不取得业务存储或账目资格。
pub(super) fn verify_general_plans(expected_control: u128) {
    let words = [0_u64; 10];
    let bytes = [0_u8; 9];
    let state = CancellationState::new();
    let c = u128::from(SharedControlLayout::<u64>::for_type().unwrap().allocation_bytes());
    for (shape, n, m, lv, le) in [
        ("empty", 0_u64, 0_u64, 0_u64, 0_u64),
        ("rich", 4, 4, 5, 3),
        ("scalar", 9, 3, 0, 0),
    ] {
        let (n_wide, m_wide, lv_wide, le_wide) =
            (u128::from(n), u128::from(m), u128::from(lv), u128::from(le));
        let v = 8 * n_wide;
        let e = 8 * m_wide;
        let bitmap = (n_wide.max(m_wide) + 7) / 8;
        let f = 8 * (9 * n_wide + 10 * m_wide + lv_wide + le_wide + 8);
        let s = add(&[v, e, bitmap, n_wide, m_wide]);
        let scalar = 2 * v + 2 * e;
        let origins = 8 * (n_wide + 1 + lv_wide + m_wide + 1 + le_wide);
        let references = v + e;
        let work = add(&[s, f, 2 * e, scalar.max(origins).max(references)]);
        let publication = add(&[f, c]);
        let d = work.max(publication);
        let expected_layouts = [
            v, e, bitmap, n_wide, m_wide,
            8 * (n_wide + 1), 8 * lv_wide,
            8 * (m_wide + 1), 8 * le_wide, f, c,
        ];
        let workspace = planning::workspace_plan(n, m, lv, le).unwrap();
        let actual_layouts = [
            workspace.0.allocation_bytes(), workspace.1.allocation_bytes(),
            workspace.2.allocation_bytes(), workspace.3.allocation_bytes(),
            workspace.4.allocation_bytes(), workspace.5.allocation_bytes(),
            workspace.6.allocation_bytes(), workspace.7.allocation_bytes(),
            workspace.8.allocation_bytes(), workspace.9.allocation_layout().allocation_bytes(),
            workspace.10.allocation_bytes(),
        ];
        for (at, (actual, expected)) in actual_layouts.into_iter().zip(expected_layouts).enumerate() {
            assert_eq!(actual, narrow(expected), "{shape}一般布局槽{at}");
        }
        assert_eq!(planning::dynamic_bound(&workspace).unwrap(), narrow(d), "{shape}一般D");
        // 同一有效借入数组合法别名；完整地址并集由既有半开区间独参计算。
        let mut raw = RawGraphInputs {
            n, r: 7,
            sources: &words[..m as usize], targets: &words[..m as usize],
            p_v: &words[..n as usize], p_e: &words[..m as usize],
            vertex_full: &words[..n as usize], vertex_present: &bytes[..n as usize],
            vertex_partial: &words[..n as usize], edge_full: &words[..m as usize],
            edge_present: &bytes[..m as usize], edge_partial: &words[..m as usize],
            vertex_origin_offsets: &words[..(n + 1) as usize],
            vertex_origin_targets: &words[..lv as usize],
            edge_origin_offsets: &words[..(m + 1) as usize],
            edge_origin_targets: &words[..le as usize],
            edge_vertex_targets: &words[..m as usize],
            vertex_edge_present: &bytes[..n as usize], vertex_edge_targets: &words[..n as usize],
        };
        let b = u128::from(super::super::borrowed::reference(&raw, Some(&state)));
        let limit = add(&[b, expected_control, d]);
        for r in [7, 11] {
            raw.r = r;
            let mut progress = PlanningProgress {
                borrowed: None, control: None, dynamic_peak: None, limit: None,
            };
            let mut observed = None;
            let actual = planning::plan_call(&raw, Some(&state), &mut progress, &mut observed).unwrap();
            assert!(observed.is_none(), "{shape}/r={r}不应记录失败事实");
            assert_eq!(actual.borrowed, narrow(b), "{shape}/r={r}完整B");
            assert_eq!(actual.control, narrow(expected_control), "{shape}/r={r}完整E");
            assert_eq!(actual.dynamic_peak, narrow(d), "{shape}/r={r}完整D");
            // EntryPlan.limit 同时供真实入口的 reservation 与 limit，即 R=L。
            assert_eq!(actual.limit, narrow(limit), "{shape}/r={r} R=L=B+E+D");
            assert_eq!(progress.borrowed, Some(narrow(b)));
            assert_eq!(progress.control, Some(narrow(expected_control)));
            assert_eq!(progress.dynamic_peak, Some(narrow(d)));
            assert_eq!(progress.limit, Some(narrow(limit)));
            super::std::println!(
                "GRAPH_TERMINAL_DYNAMIC shape={shape} n={n} m={m} LV={lv} LE={le} r={r} v={v} e={e} bitmap={bitmap} f={f} s={s} scalar={scalar} origins={origins} references={references} work={work} publication={publication} B={b} E={expected_control} D={d} R={limit} L={limit}"
            );
        }
    }
}
