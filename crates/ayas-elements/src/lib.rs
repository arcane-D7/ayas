//! HTML and ARIA schema for Ayas.
//!
//! One generated schema feeds `rsx!` validation, the implicit-role mapping used by the
//! accessibility tree, and the ARIA attribute checks. The crate has no dependencies.
//!
//! ```
//! let button = ayas_elements::element("button").expect("button is in the schema");
//! assert_eq!(button.implicit_role(&|_| None), Some("button"));
//!
//! let input = ayas_elements::element("input").expect("input is in the schema");
//! let role = input.implicit_role(&|name| (name == "type").then(|| "checkbox".to_owned()));
//! assert_eq!(role, Some("checkbox"));
//!
//! assert!(ayas_elements::aria_attribute_allowed("button", "aria-pressed"));
//! assert!(!ayas_elements::aria_attribute_allowed("button", "aria-checked"));
//! ```

#![forbid(unsafe_code)]

mod generated;
mod model;
mod query;

pub use model::{ElementDef, RoleDef, RoleRule};
pub use query::{
    aria_attribute_allowed, aria_attributes, attribute_allowed, element, elements,
    event_attributes, global_aria_attributes, global_attributes, is_aria_attribute, is_element,
    is_event_attribute, is_global_aria_attribute, is_global_attribute, is_role, role, roles,
    suggest_attribute, suggest_element, suggest_role,
};
