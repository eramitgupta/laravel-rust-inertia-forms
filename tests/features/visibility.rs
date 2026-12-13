//! Visibility conditions: every operator, the shorthand forms, negation and nested names.

use erag_inertia_forms::{Condition, Op, When};
use serde_json::{Value, json};

fn passes(when: impl When, actual: &Value) -> bool {
    Condition::new("field", when, false).passes(&json!({ "field": actual }))
}

#[test]
fn operators_compare_like_the_browser() {
    let cases: Vec<(bool, bool)> = vec![
        (passes(Op::Eq.value("phone"), &json!("phone")), true),
        (passes(Op::Eq.value(1), &json!("1")), true),
        (passes(Op::Eq.value(true), &json!(true)), true),
        (passes(Op::Eq.value("phone"), &json!("email")), false),
        (passes(Op::NotEq.value("phone"), &json!("email")), true),
        (passes(Op::Gt.value(18), &json!("21")), true),
        (passes(Op::Gt.value(18), &json!("abc")), false),
        (passes(Op::Gte.value(18), &json!(18)), true),
        (passes(Op::Lt.value(5), &json!(3)), true),
        (passes(Op::Lte.value(5), &json!(6)), false),
        (passes(Op::In.value(["IN", "US"]), &json!("US")), true),
        (passes(Op::NotIn.value(["IN", "US"]), &json!("GB")), true),
        (passes(Op::Contains.value("vip"), &json!(["vip", "new"])), true),
        (passes(Op::Contains.value("ell"), &json!("hello")), true),
        (passes(Op::Empty, &json!("")), true),
        (passes(Op::Empty, &json!([])), true),
        (passes(Op::NotEmpty, &json!("x")), true),
        (passes(Op::Truthy, &json!("yes")), true),
        (passes(Op::Truthy, &json!("0")), false),
        (passes(Op::Falsy, &json!(false)), true),
    ];

    for (index, (actual, expected)) in cases.into_iter().enumerate() {
        assert_eq!(actual, expected, "case {index}");
    }
}

#[test]
fn the_shorthand_picks_the_operator() {
    assert_eq!(Condition::new("country", ["IN", "US"], false).operator(), Op::In);
    assert_eq!(Condition::new("age", Op::Gte.value(18), false).operator(), Op::Gte);
    assert_eq!(Condition::new("type", "business", false).operator(), Op::Eq);
}

#[test]
fn conditions_can_be_negated_and_read_nested_names() {
    let condition = Condition::new("address.country", "IN", true);

    assert!(!condition.passes(&json!({"address": {"country": "IN"}})));
    assert!(condition.passes(&json!({"address": {"country": "US"}})));
}

#[test]
fn operator_names_in_text_are_values() {
    let condition = Condition::new("field", "like", false);

    assert_eq!(condition.operator(), Op::Eq);
    assert_eq!(condition.value(), "like");
}

#[test]
fn operators_without_a_value_check_the_value_alone() {
    let condition = Condition::new("bio", Op::NotEmpty, false);

    assert_eq!(condition.operator(), Op::NotEmpty);
    assert!(condition.passes(&json!({"bio": "Hello"})));
    assert!(!condition.passes(&json!({"bio": ""})));
    assert!(Condition::new("bio", Op::Falsy, false).passes(&json!({"bio": 0.0})));
}
