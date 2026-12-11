//! 全部实际H/Q与独立u128参考、严格来源和固定公开查询。

mod reference;
mod checked;
mod text_reference;

#[test]
fn shared_record_cost_complete_frames_queries_and_layout() {
    let held = reference::held();
    for (name, actual) in reference::actual_frames() {
        assert_eq!(actual.map(u128::from), Some(held[name]), "{name} H");
    }
    let queries = reference::queries();
    for (name, actual) in reference::actual_queries() {
        assert_eq!(actual.map(u128::from), Some(queries[name]), "{name} Q");
    }
    let text = text_reference::total();
    assert_eq!(text_reference::increment(), 553);
    assert_eq!(crate::record::text::TEXT_COST.map(u128::from), Some(text));
    const FORM: Option<u64> = crate::failure_record_control_cost();
    const REPORT: Option<u64> = crate::terminal_failure_report_control_cost();
    assert_eq!(FORM.map(u128::from), Some(text + queries["form_failure_record"]));
    assert_eq!(REPORT.map(u128::from), Some(text + queries["report_terminal_failure"]));
    std::println!("shared-record layout Facts={} Input={} Resource={} NumberFact={} Cursor={} Line={}",
        core::mem::size_of::<crate::TerminalFailureFacts>(), core::mem::size_of::<crate::Input>(),
        core::mem::size_of::<crate::Resource>(), core::mem::size_of::<crate::NumberFact>(),
        core::mem::size_of::<crate::record::storage::Cursor<'_>>(), core::mem::size_of::<crate::record::storage::Line>());
    for (name, value) in &held { std::println!("shared-record H {name}={value}"); }
    for (name, value) in &queries { std::println!("shared-record Q {name}={value}"); }
    std::println!("shared-record L_text={text} C_form={FORM:?} C_report={REPORT:?}");
}

#[test]
fn shared_record_cost_standard_and_strict_none_overflow() {
    checked::verify_standard();
    checked::verify_strict_sources();
}
