use super::{aggregate, inputs::Inputs, u64_cost};

const BASE: Inputs = Inputs {
    scalar: [Some(0);14], domain: [Some(0);8], layout: [Some(0);3],
    loan: [Some(0);3], two_buffer_cost_query: Some(17),
};

#[test]
fn every_actual_aggregate_slot_can_dominate_and_unknown_rejects_whole_record() {
    for index in 0..BASE.scalar.len() {
        let mut sample = BASE; sample.scalar[index] = Some(1000);
        assert_eq!(aggregate::compute(sample).unwrap().scalar,1000,"scalar候选{index}必须参与max");
        sample.scalar[0] = Some(u64::MAX); sample.scalar[index] = None;
        assert!(aggregate::compute(sample).is_none(),"scalar未知{index}不能被已知主导项掩盖");
    }
    for index in 0..BASE.domain.len() {
        let mut sample = BASE; sample.domain[index] = Some(1000);
        assert_eq!(aggregate::compute(sample).unwrap().domain,1000,"domain候选{index}必须参与max");
        sample.domain[0] = Some(u64::MAX); sample.domain[index] = None;
        assert!(aggregate::compute(sample).is_none(),"domain未知{index}必须使完整投影拒绝");
    }
    for index in 0..BASE.layout.len() {
        let mut sample = BASE; sample.layout[index] = Some(1000);
        assert_eq!(aggregate::compute(sample).unwrap().layout,1000,"layout候选{index}必须参与max");
        sample.layout[0] = Some(u64::MAX); sample.layout[index] = None;
        assert!(aggregate::compute(sample).is_none(),"layout未知{index}必须使完整投影拒绝");
    }
    for index in 0..BASE.loan.len() {
        let mut sample = BASE; sample.loan[index] = Some(1000);
        assert_eq!(aggregate::compute(sample).unwrap().loan,1000,"loan候选{index}必须参与max");
        sample.loan[0] = Some(u64::MAX); sample.loan[index] = None;
        assert!(aggregate::compute(sample).is_none(),"loan未知{index}必须使完整投影拒绝");
    }
    let mut sample = BASE; sample.two_buffer_cost_query = None;
    assert!(aggregate::compute(sample).is_none(),"查询未知必须拒绝完整投影");
    sample.two_buffer_cost_query = Some(u64::MAX);
    assert_eq!(aggregate::compute(sample).unwrap().two_buffer_cost_query,u64::MAX);
}

/// 合成受检乘法前件：先传播未知，再乘；不声称真实平台sizeof已失败。
const fn synthetic_scale(value: Option<u64>, count: u64) -> Option<u64> {
    u64_cost::arithmetic::multiply(take_cost!(value),count)
}

#[test]
fn checked_add_multiply_and_zero_times_unknown_reach_real_aggregate() {
    const ADD: Option<u64> = u64_cost::arithmetic::add(u64::MAX,1);
    const MULTIPLY: Option<u64> = u64_cost::arithmetic::multiply(u64::MAX,2);
    const ZERO_UNKNOWN: Option<u64> = synthetic_scale(ADD,0);
    for missing in [ADD,MULTIPLY,ZERO_UNKNOWN] {
        let mut sample = BASE;
        sample.scalar[0] = Some(u64::MAX); sample.scalar[1] = missing;
        assert!(aggregate::compute(sample).is_none(),"真实聚合不得吞掉非主导受检失败");
    }
    assert_eq!(ZERO_UNKNOWN,None,"零乘未知必须保持未知");
    assert_eq!(synthetic_scale(Some(7),0),Some(0),"零乘已知仍是精确零");
    let mut sample = BASE;
    sample.scalar[0] = u64_cost::arithmetic::add(u64::MAX,0);
    assert_eq!(aggregate::compute(sample).unwrap().scalar,u64::MAX);
    let mut leaf = u64_cost::leaves::compute().unwrap(); leaf.error = u64::MAX;
    assert!(u64_cost::domain::compute::<super::VertexKind>(&leaf).is_none());
    assert!(u64_cost::planning_leaves::compute(&leaf).is_none());
}
