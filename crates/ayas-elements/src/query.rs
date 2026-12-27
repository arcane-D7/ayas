//! Lookups, validation helpers and nearest-name suggestions over the generated tables.

use crate::generated::{aria, elements};
use crate::model::{ElementDef, RoleDef};

/// Every known HTML element, sorted by name.
pub fn elements() -> &'static [ElementDef] {
    elements::ELEMENTS
}

/// Every concrete ARIA role, sorted by name.
pub fn roles() -> &'static [RoleDef] {
    aria::ROLES
}

/// Global HTML attributes accepted by every element, sorted by name.
pub fn global_attributes() -> &'static [&'static str] {
    elements::GLOBAL_ATTRIBUTES
}

/// Event handler attributes (`onclick`, `oninput`, ...), sorted by name.
pub fn event_attributes() -> &'static [&'static str] {
    elements::EVENT_ATTRIBUTES
}

/// Every ARIA attribute in the schema, sorted by name.
pub fn aria_attributes() -> &'static [&'static str] {
    aria::ARIA_ATTRIBUTES
}

/// Global ARIA attributes allowed on every role unless the role prohibits them.
pub fn global_aria_attributes() -> &'static [&'static str] {
    aria::GLOBAL_ARIA_ATTRIBUTES
}

/// Looks up an HTML element by its lowercase name.
pub fn element(name: &str) -> Option<&'static ElementDef> {
    elements::ELEMENTS
        .binary_search_by(|def| def.name.cmp(name))
        .ok()
        .map(|index| &elements::ELEMENTS[index])
}

/// Looks up a concrete ARIA role by name.
pub fn role(name: &str) -> Option<&'static RoleDef> {
    aria::ROLES
        .binary_search_by(|def| def.name.cmp(name))
        .ok()
        .map(|index| &aria::ROLES[index])
}

/// True when `name` is a known HTML element.
pub fn is_element(name: &str) -> bool {
    element(name).is_some()
}

/// True when `name` is a known concrete ARIA role.
pub fn is_role(name: &str) -> bool {
    role(name).is_some()
}

/// True when `name` is a global HTML attribute.
pub fn is_global_attribute(name: &str) -> bool {
    elements::GLOBAL_ATTRIBUTES.binary_search(&name).is_ok()
}

/// True when `name` is a known event handler attribute.
pub fn is_event_attribute(name: &str) -> bool {
    elements::EVENT_ATTRIBUTES.binary_search(&name).is_ok()
}

/// True when `name` is any ARIA attribute in the schema.
pub fn is_aria_attribute(name: &str) -> bool {
    aria::ARIA_ATTRIBUTES.binary_search(&name).is_ok()
}

/// True when `name` is a global ARIA attribute.
pub fn is_global_aria_attribute(name: &str) -> bool {
    aria::GLOBAL_ARIA_ATTRIBUTES.binary_search(&name).is_ok()
}

/// True when ARIA attribute `attr` is allowed on `role_name`.
///
/// Unknown roles allow only global ARIA attributes. A prohibited attribute always fails.
pub fn aria_attribute_allowed(role_name: &str, attr: &str) -> bool {
    match role(role_name) {
        Some(role) => {
            !role.prohibited_attributes.contains(&attr)
                && (is_global_aria_attribute(attr) || role.allowed_attributes.contains(&attr))
        }
        None => is_global_aria_attribute(attr),
    }
}

/// True when `attr` is syntactically accepted on `element_name`.
///
/// Global attributes, event handlers, `data-*` attributes, `aria-*` attributes and the
/// element's own attributes pass here. ARIA validity against a role is checked separately
/// with [`aria_attribute_allowed`].
pub fn attribute_allowed(element_name: &str, attr: &str) -> bool {
    is_global_attribute(attr)
        || is_event_attribute(attr)
        || (attr.starts_with("data-") && attr.len() > 5)
        || (attr.starts_with("aria-") && attr.len() > 5)
        || element(element_name).is_some_and(|def| def.has_attribute(attr))
}

/// Nearest known element name within edit distance 2, for unknown-element diagnostics.
pub fn suggest_element(input: &str) -> Option<&'static str> {
    closest(input, elements::ELEMENTS.iter().map(|def| def.name))
}

/// Nearest concrete ARIA role within edit distance 2, for unknown-role diagnostics.
pub fn suggest_role(input: &str) -> Option<&'static str> {
    closest(input, aria::ROLES.iter().map(|def| def.name))
}

/// Nearest attribute for `element_name` among its own, global, event and ARIA attributes.
pub fn suggest_attribute(element_name: &str, input: &str) -> Option<&'static str> {
    let own = element(element_name)
        .map(|def| def.attributes)
        .unwrap_or(&[]);
    closest(
        input,
        own.iter()
            .chain(elements::GLOBAL_ATTRIBUTES.iter())
            .chain(elements::EVENT_ATTRIBUTES.iter())
            .chain(aria::ARIA_ATTRIBUTES.iter())
            .copied(),
    )
}

fn closest<'a>(input: &str, candidates: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let mut best: Option<(usize, &'a str)> = None;
    for candidate in candidates {
        let distance = levenshtein(input, candidate);
        if distance == 0 || distance > 2 {
            continue;
        }
        if best.is_none_or(|(best_distance, _)| distance < best_distance) {
            best = Some((distance, candidate));
        }
    }
    best.map(|(_, candidate)| candidate)
}

fn levenshtein(left: &str, right: &str) -> usize {
    let right_chars: Vec<char> = right.chars().collect();
    let mut previous: Vec<usize> = (0..=right_chars.len()).collect();
    let mut current = vec![0usize; right_chars.len() + 1];
    for (i, left_char) in left.chars().enumerate() {
        current[0] = i + 1;
        for (j, right_char) in right_chars.iter().enumerate() {
            let cost = usize::from(left_char != *right_char);
            let deletion = previous[j + 1] + 1;
            let insertion = current[j] + 1;
            let substitution = previous[j] + cost;
            current[j + 1] = deletion.min(insertion).min(substitution);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[right_chars.len()]
}
