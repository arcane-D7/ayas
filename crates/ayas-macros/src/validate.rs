//! Compile-time validation of elements, attributes, roles and ARIA attributes.

use ayas_elements::{
    ElementDef, RoleRule, aria_attribute_allowed, attribute_allowed, is_aria_attribute,
    is_event_attribute, role, suggest_attribute, suggest_element, suggest_role,
};
use proc_macro2::Span;
use syn::LitStr;

use crate::parser::{RsxAttr, RsxAttrValue};

/// Rejects unknown elements and component tags, with a nearest-name suggestion.
pub fn validate_element(tag: &str, span: Span) -> syn::Result<&'static ElementDef> {
    if tag.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
        return Err(syn::Error::new(
            span,
            format!(
                "component `<{tag}>` is not supported in M0; use a function that returns a Node"
            ),
        ));
    }
    match ayas_elements::element(tag) {
        Some(def) => Ok(def),
        None => {
            let hint = suggest_element(tag)
                .map(|name| format!("; did you mean `<{name}>`?"))
                .unwrap_or_default();
            Err(syn::Error::new(
                span,
                format!("unknown element `<{tag}>`{hint}"),
            ))
        }
    }
}

fn suggestion_suffix(suggestion: Option<&str>, label: &str) -> String {
    suggestion
        .map(|candidate| format!("; {label} `{candidate}`?"))
        .unwrap_or_default()
}

/// The role context used to validate ARIA attributes.
struct RoleInfo {
    context: Option<&'static str>,
    dynamic: bool,
}

/// Validates every named attribute against the element schema and ARIA rules.
pub fn validate_attrs(def: &ElementDef, attrs: &[RsxAttr]) -> syn::Result<()> {
    let (explicit_role, dynamic_role) = role_context(attrs)?;
    let implicit = match &def.role {
        RoleRule::Fixed(role) => Some(*role),
        _ => None,
    };
    let role = RoleInfo {
        context: explicit_role.or(implicit),
        dynamic: dynamic_role,
    };
    for attr in attrs {
        let RsxAttr::Named { name, span, value } = attr else {
            continue;
        };
        validate_named(def, name, *span, value, &role)?;
    }
    Ok(())
}

/// Reads a literal `role` attribute and reports whether a dynamic role is present.
fn role_context(attrs: &[RsxAttr]) -> syn::Result<(Option<&'static str>, bool)> {
    let mut explicit = None;
    let mut dynamic = false;
    for attr in attrs {
        let RsxAttr::Named { name, span, value } = attr else {
            continue;
        };
        if name != "role" {
            continue;
        }
        match value {
            RsxAttrValue::Empty => {
                return Err(syn::Error::new(*span, "`role` needs a role name"));
            }
            RsxAttrValue::LitStr(lit) => {
                explicit = Some(parse_role(lit, *span)?);
            }
            RsxAttrValue::Expr(_) => dynamic = true,
        }
    }
    Ok((explicit, dynamic))
}

fn validate_named(
    def: &ElementDef,
    name: &str,
    span: Span,
    value: &RsxAttrValue,
    role: &RoleInfo,
) -> syn::Result<()> {
    if name == "role" {
        return Ok(());
    }
    if name == "key" {
        return match value {
            RsxAttrValue::Empty => Err(syn::Error::new(span, "`key` needs a value")),
            _ => Ok(()),
        };
    }
    if name.starts_with("aria-") {
        return validate_aria(def, name, span, role);
    }
    if is_event_attribute(name) {
        return event_value(name, span, value);
    }
    if attribute_allowed(def.name, name) {
        return Ok(());
    }
    let hint = suggestion_suffix(suggest_attribute(def.name, name), "did you mean");
    Err(syn::Error::new(
        span,
        format!(
            "attribute `{name}` is not allowed on `<{}>`{hint}",
            def.name
        ),
    ))
}

fn event_value(name: &str, span: Span, value: &RsxAttrValue) -> syn::Result<()> {
    if matches!(value, RsxAttrValue::Expr(_)) {
        return Ok(());
    }
    Err(syn::Error::new(
        span,
        format!("event attribute `{name}` needs a closure, for example `{name}={{ |event| ... }}`"),
    ))
}

fn parse_role(lit: &LitStr, span: Span) -> syn::Result<&'static str> {
    let value = lit.value();
    let mut tokens = value.split_whitespace();
    let Some(first) = tokens.next() else {
        return Err(syn::Error::new(span, "`role` needs a role name"));
    };
    let Some(def) = role(first) else {
        let hint = suggestion_suffix(suggest_role(first), "did you mean");
        return Err(syn::Error::new(
            span,
            format!("unknown role `{first}`{hint}"),
        ));
    };
    if tokens.next().is_some() {
        return Err(syn::Error::new(span, "use a single role token in `role`"));
    }
    Ok(def.name)
}

fn validate_aria(def: &ElementDef, name: &str, span: Span, role: &RoleInfo) -> syn::Result<()> {
    if !is_aria_attribute(name) {
        let hint = suggestion_suffix(suggest_attribute(def.name, name), "did you mean");
        return Err(syn::Error::new(
            span,
            format!("unknown ARIA attribute `{name}`{hint}"),
        ));
    }
    if role.dynamic {
        return Ok(());
    }
    let allowed = match role.context {
        Some(role) => aria_attribute_allowed(role, name),
        None => aria_attribute_allowed("", name),
    };
    if allowed {
        return Ok(());
    }
    let message = match role.context {
        Some(role) => format!(
            "`{name}` is not allowed on role `{role}` used by `<{}>`",
            def.name
        ),
        None => format!(
            "`{name}` needs an explicit `role` on `<{}>`: without a role only global ARIA attributes are allowed",
            def.name
        ),
    };
    Err(syn::Error::new(span, message))
}

/// True when the attribute name is an event handler (`onclick`, ...).
pub fn is_event(name: &str) -> bool {
    is_event_attribute(name)
}
