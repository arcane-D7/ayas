//! Integration tests for the generated schema and the query helpers.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use ayas_elements::{
    aria_attribute_allowed, attribute_allowed, element, event_attributes, global_attributes,
    is_aria_attribute, is_element, is_event_attribute, is_global_aria_attribute,
    is_global_attribute, is_role, role, roles, suggest_attribute, suggest_element, suggest_role,
};

#[test]
fn looks_up_an_element_and_its_attributes() {
    let anchor = element("a").expect("a is in the schema");
    assert!(!anchor.void);
    assert!(anchor.has_attribute("href"));
    assert!(anchor.has_attribute("target"));
    assert!(!anchor.has_attribute("disabled"));
}

#[test]
fn knows_void_elements() {
    assert!(element("br").expect("br").void);
    assert!(element("img").expect("img").void);
    assert!(!element("div").expect("div").void);
}

#[test]
fn returns_none_for_unknown_elements() {
    assert!(element("not-an-element").is_none());
    assert!(!is_element("not-an-element"));
    assert!(is_element("div"));
}

#[test]
fn resolves_fixed_implicit_roles() {
    let button = element("button").expect("button");
    assert_eq!(button.implicit_role(&|_| None), Some("button"));
    let nav = element("nav").expect("nav");
    assert_eq!(nav.implicit_role(&|_| None), Some("navigation"));
}

#[test]
fn resolves_conditional_implicit_roles() {
    let anchor = element("a").expect("a");
    assert_eq!(
        anchor.implicit_role(&|name| (name == "href").then_some("#".to_owned())),
        Some("link")
    );
    assert_eq!(anchor.implicit_role(&|_| None), Some("generic"));
}

#[test]
fn resolves_role_maps_by_attribute_value() {
    let input = element("input").expect("input");
    assert_eq!(
        input.implicit_role(&|name| (name == "type").then_some("CHECKBOX".to_owned())),
        Some("checkbox")
    );
    assert_eq!(
        input.implicit_role(&|name| (name == "type").then_some("range".to_owned())),
        Some("slider")
    );
    assert_eq!(input.implicit_role(&|_| None), Some("textbox"));
    assert_eq!(
        input.implicit_role(&|name| (name == "type").then_some("hidden".to_owned())),
        None
    );
}

#[test]
fn resolves_alt_role_for_images() {
    let img = element("img").expect("img");
    assert_eq!(
        img.implicit_role(&|name| (name == "alt").then_some(String::new())),
        Some("presentation")
    );
    assert_eq!(
        img.implicit_role(&|name| (name == "alt").then_some("Logo".to_owned())),
        Some("img")
    );
    assert_eq!(img.implicit_role(&|_| None), Some("img"));
}

#[test]
fn looks_up_roles() {
    let button = role("button").expect("button role");
    assert!(button.name_required);
    assert!(button.allowed_attributes.contains(&"aria-pressed"));
    assert!(!button.allowed_attributes.contains(&"aria-checked"));
    assert!(role("abstract-does-not-exist").is_none());
    assert!(is_role("dialog"));
    assert!(roles().len() >= 100);
}

#[test]
fn validates_aria_attributes_against_roles() {
    assert!(aria_attribute_allowed("button", "aria-pressed"));
    assert!(aria_attribute_allowed("button", "aria-label"));
    assert!(!aria_attribute_allowed("button", "aria-checked"));
    assert!(aria_attribute_allowed("checkbox", "aria-checked"));
    assert!(aria_attribute_allowed("unknown-role", "aria-label"));
    assert!(!aria_attribute_allowed("unknown-role", "aria-checked"));
    assert!(!aria_attribute_allowed("generic", "aria-label"));
    assert!(!aria_attribute_allowed("generic", "aria-labelledby"));
}

#[test]
fn knows_global_and_event_attributes() {
    assert!(is_global_attribute("class"));
    assert!(is_global_attribute("id"));
    assert!(is_global_attribute("role"));
    assert!(!is_global_attribute("href"));
    assert!(is_event_attribute("onclick"));
    assert!(is_event_attribute("oninput"));
    assert!(!is_event_attribute("onclicked"));
    assert!(global_attributes().contains(&"style"));
    assert!(event_attributes().contains(&"onkeydown"));
}

#[test]
fn knows_aria_attributes() {
    assert!(is_aria_attribute("aria-label"));
    assert!(is_aria_attribute("aria-pressed"));
    assert!(!is_aria_attribute("aria-nope"));
    assert!(is_global_aria_attribute("aria-label"));
    assert!(is_global_aria_attribute("aria-describedby"));
    assert!(!is_global_aria_attribute("aria-checked"));
}

#[test]
fn accepts_global_event_data_aria_and_element_attributes() {
    assert!(attribute_allowed("a", "href"));
    assert!(attribute_allowed("a", "class"));
    assert!(attribute_allowed("a", "onclick"));
    assert!(attribute_allowed("a", "data-testid"));
    assert!(attribute_allowed("a", "aria-label"));
    assert!(!attribute_allowed("a", "disabled"));
    assert!(!attribute_allowed("a", "data-"));
    assert!(!attribute_allowed("unknown", "href"));
}

#[test]
fn suggests_close_names() {
    assert_eq!(suggest_element("buton"), Some("button"));
    assert_eq!(suggest_element("butoon"), Some("button"));
    assert_eq!(suggest_element("completely-different"), None);
    assert_eq!(suggest_role("buttom"), Some("button"));
    assert_eq!(suggest_attribute("a", "hreff"), Some("href"));
    assert_eq!(suggest_attribute("a", "clas"), Some("class"));
    assert_eq!(suggest_attribute("a", "nonsense"), None);
}

#[test]
fn tables_are_sorted_and_unique() {
    let element_names: Vec<&str> = ayas_elements::elements().iter().map(|d| d.name).collect();
    assert!(element_names.windows(2).all(|pair| pair[0] < pair[1]));
    let role_names: Vec<&str> = roles().iter().map(|d| d.name).collect();
    assert!(role_names.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(global_attributes().windows(2).all(|pair| pair[0] < pair[1]));
    assert!(event_attributes().windows(2).all(|pair| pair[0] < pair[1]));
    let aria: Vec<&str> = ayas_elements::aria_attributes().to_vec();
    assert!(aria.windows(2).all(|pair| pair[0] < pair[1]));
    for def in ayas_elements::elements() {
        assert!(
            def.attributes.windows(2).all(|pair| pair[0] < pair[1]),
            "attributes of {} are not sorted",
            def.name
        );
    }
}
