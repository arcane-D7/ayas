//! `gen-schema`: renders the `ayas-elements` tables from `tools/schema/*.json`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use crate::check::Outcome;

const HTML_SOURCE: &str = "tools/schema/html.json";
const ARIA_SOURCE: &str = "tools/schema/aria.json";
const ELEMENTS_OUT: &str = "crates/ayas-elements/src/generated/elements.rs";
const ARIA_OUT: &str = "crates/ayas-elements/src/generated/aria.rs";

#[derive(Deserialize)]
struct HtmlSchema {
    global_attributes: Vec<String>,
    event_attributes: Vec<String>,
    elements: Vec<HtmlElement>,
}

#[derive(Deserialize)]
struct HtmlElement {
    name: String,
    attributes: Vec<String>,
    #[serde(default)]
    role: Option<RoleSpec>,
    void: bool,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RoleSpec {
    Fixed(String),
    IfAttr {
        #[serde(rename = "if_attr")]
        attr: String,
        then: String,
        #[serde(default)]
        otherwise: Option<String>,
    },
    ByAttr {
        #[serde(rename = "by_attr")]
        attr: String,
        map: BTreeMap<String, Option<String>>,
        #[serde(default)]
        default: Option<String>,
    },
}

#[derive(Deserialize)]
struct AriaSchema {
    attributes: Vec<String>,
    global_attributes: Vec<String>,
    roles: Vec<AriaRole>,
}

#[derive(Deserialize)]
struct AriaRole {
    name: String,
    allowed: Vec<String>,
    #[serde(default)]
    prohibited: Vec<String>,
    #[serde(default)]
    name_required: bool,
}

/// Renders the HTML element tables (elements plus the global and event attribute lists).
fn render_elements(schema: &HtmlSchema) -> Result<String> {
    let mut out = String::new();
    out.push_str(&generated_header("tools/schema/html.json"));
    out.push_str("//! Generated HTML element tables.\n\n");
    out.push_str("use crate::model::{ElementDef, RoleRule};\n\n");
    out.push_str("/// Global HTML attributes accepted by every element.\n#[rustfmt::skip]\n");
    out.push_str(&format!(
        "pub static GLOBAL_ATTRIBUTES: &[&str] = {};\n\n",
        slice(&schema.global_attributes)?
    ));
    out.push_str("/// Event handler attributes accepted by every element.\n#[rustfmt::skip]\n");
    out.push_str(&format!(
        "pub static EVENT_ATTRIBUTES: &[&str] = {};\n\n",
        slice(&schema.event_attributes)?
    ));
    out.push_str("/// Every known HTML element, sorted by name.\n#[rustfmt::skip]\n");
    out.push_str("pub static ELEMENTS: &[ElementDef] = &[\n");
    for element in &schema.elements {
        out.push_str(&format!(
            "    ElementDef {{ name: {}, attributes: {}, role: {}, void: {} }},\n",
            lit(&element.name)?,
            slice(&element.attributes)?,
            role_rule(element.role.as_ref())?,
            element.void
        ));
    }
    out.push_str("];\n");
    Ok(out)
}

/// Renders the ARIA role table and the ARIA attribute lists.
fn render_aria(schema: &AriaSchema) -> Result<String> {
    let mut out = String::new();
    out.push_str(&generated_header("tools/schema/aria.json"));
    out.push_str("//! Generated ARIA role and attribute tables.\n\n");
    out.push_str("use crate::model::RoleDef;\n\n");
    out.push_str("/// Every ARIA attribute in the schema, sorted by name.\n#[rustfmt::skip]\n");
    out.push_str(&format!(
        "pub static ARIA_ATTRIBUTES: &[&str] = {};\n\n",
        slice(&schema.attributes)?
    ));
    out.push_str(
        "/// Global ARIA attributes allowed on every role unless the role prohibits them.\n#[rustfmt::skip]\n",
    );
    out.push_str(&format!(
        "pub static GLOBAL_ARIA_ATTRIBUTES: &[&str] = {};\n\n",
        slice(&schema.global_attributes)?
    ));
    out.push_str("/// Every concrete ARIA role, sorted by name.\n#[rustfmt::skip]\n");
    out.push_str("pub static ROLES: &[RoleDef] = &[\n");
    for role in &schema.roles {
        out.push_str(&format!(
            "    RoleDef {{ name: {}, allowed_attributes: {}, prohibited_attributes: {}, name_required: {} }},\n",
            lit(&role.name)?,
            slice(&role.allowed)?,
            slice(&role.prohibited)?,
            role.name_required
        ));
    }
    out.push_str("];\n");
    Ok(out)
}

fn generated_header(source: &str) -> String {
    format!(
        "// @generated - do not edit; source: {source}; regenerate with `cargo xtask gen-schema`.\n\n"
    )
}

fn role_rule(role: Option<&RoleSpec>) -> Result<String> {
    Ok(match role {
        None => "RoleRule::None".to_owned(),
        Some(RoleSpec::Fixed(name)) => format!("RoleRule::Fixed({})", lit(name)?),
        Some(RoleSpec::IfAttr {
            attr,
            then,
            otherwise,
        }) => format!(
            "RoleRule::IfAttr {{ attr: {}, then: {}, otherwise: {} }}",
            lit(attr)?,
            lit(then)?,
            opt_lit(otherwise.as_deref())?
        ),
        Some(RoleSpec::ByAttr { attr, map, default }) => {
            let entries: Vec<String> = map
                .iter()
                .map(|(key, value)| Ok(format!("({}, {})", lit(key)?, opt_lit(value.as_deref())?)))
                .collect::<Result<_>>()?;
            format!(
                "RoleRule::ByAttr {{ attr: {}, map: &[{}], default: {} }}",
                lit(attr)?,
                entries.join(", "),
                opt_lit(default.as_deref())?
            )
        }
    })
}

fn slice(items: &[String]) -> Result<String> {
    let parts: Vec<String> = items.iter().map(|item| lit(item)).collect::<Result<_>>()?;
    Ok(format!("&[{}]", parts.join(", ")))
}

fn opt_lit(value: Option<&str>) -> Result<String> {
    Ok(match value {
        Some(text) => format!("Some({})", lit(text)?),
        None => "None".to_owned(),
    })
}

fn lit(text: &str) -> Result<String> {
    if !text
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
    {
        bail!("invalid schema token `{text}`");
    }
    Ok(format!("\"{text}\""))
}

fn load_html(root: &Path) -> Result<HtmlSchema> {
    let path = root.join(HTML_SOURCE);
    let text =
        fs::read_to_string(&path).with_context(|| format!("failed to read {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("failed to parse {}", path.display()))
}

fn load_aria(root: &Path) -> Result<AriaSchema> {
    let path = root.join(ARIA_SOURCE);
    let text =
        fs::read_to_string(&path).with_context(|| format!("failed to read {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("failed to parse {}", path.display()))
}

/// Writes the generated files under `root` and returns their paths.
pub fn generate(root: &Path) -> Result<Vec<PathBuf>> {
    let files = [
        (root.join(ELEMENTS_OUT), render_elements(&load_html(root)?)?),
        (root.join(ARIA_OUT), render_aria(&load_aria(root)?)?),
    ];
    for (path, text) in &files {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("failed to create {}", parent.display()))?;
        }
        fs::write(path, text).with_context(|| format!("failed to write {}", path.display()))?;
    }
    Ok(files.iter().map(|(path, _)| path.clone()).collect())
}

/// Verifies that the generated files on disk match the schema sources.
pub fn check(root: &Path) -> Result<Outcome> {
    let expected = [
        (ELEMENTS_OUT, render_elements(&load_html(root)?)?),
        (ARIA_OUT, render_aria(&load_aria(root)?)?),
    ];
    let mut stale = Vec::new();
    for (relative, text) in expected {
        let path = root.join(relative);
        match fs::read_to_string(&path) {
            Ok(actual) if actual.replace("\r\n", "\n") == text => {}
            Ok(_) => stale.push(format!(
                "{relative}: out of date (run `cargo xtask gen-schema`)"
            )),
            Err(_) => stale.push(format!(
                "{relative}: missing (run `cargo xtask gen-schema`)"
            )),
        }
    }
    if stale.is_empty() {
        Ok(Outcome::pass(vec![
            "generated schema files are up to date".to_owned(),
        ]))
    } else {
        Ok(Outcome::fail(stale))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{TempDir, write};

    const HTML: &str = r#"{
        "global_attributes": ["class", "id"],
        "event_attributes": ["onclick"],
        "elements": [
            {"name": "button", "attributes": ["disabled", "type"], "role": "button", "void": false},
            {"name": "input", "attributes": ["type"], "role": {"by_attr": "type", "map": {"checkbox": "checkbox", "hidden": null}, "default": "textbox"}, "void": true}
        ]
    }"#;

    const ARIA: &str = r#"{
        "attributes": ["aria-checked", "aria-label"],
        "global_attributes": ["aria-label"],
        "roles": [
            {"name": "button", "allowed": ["aria-pressed"], "prohibited": [], "name_required": true},
            {"name": "generic", "allowed": [], "prohibited": ["aria-label"], "name_required": false}
        ]
    }"#;

    fn fixture() -> TempDir {
        let temp = TempDir::new("schema");
        write(&temp.path.join(HTML_SOURCE), HTML);
        write(&temp.path.join(ARIA_SOURCE), ARIA);
        temp
    }

    #[test]
    fn check_fails_before_generate_and_passes_after() {
        let temp = fixture();
        let before = check(&temp.path).expect("check");
        assert!(!before.ok);
        assert!(before.lines[0].contains("missing"));
        generate(&temp.path).expect("generate");
        let after = check(&temp.path).expect("check");
        assert!(after.ok, "{:?}", after.lines);
    }

    #[test]
    fn check_passes_when_generated_file_has_crlf_line_endings() {
        let temp = fixture();
        generate(&temp.path).expect("generate");
        let path = temp.path.join(ELEMENTS_OUT);
        let text = fs::read_to_string(&path).expect("read generated");
        fs::write(&path, text.replace('\n', "\r\n")).expect("write CRLF generated file");
        let outcome = check(&temp.path).expect("check");
        assert!(outcome.ok, "{:?}", outcome.lines);
    }

    #[test]
    fn check_fails_when_a_generated_file_drifts() {
        let temp = fixture();
        generate(&temp.path).expect("generate");
        let path = temp.path.join(ELEMENTS_OUT);
        let mut text = fs::read_to_string(&path).expect("read generated");
        text.push_str("// hand edit\n");
        fs::write(&path, text).expect("tamper");
        let outcome = check(&temp.path).expect("check");
        assert!(!outcome.ok);
        assert!(outcome.lines[0].contains("out of date"));
    }

    #[test]
    fn renders_roles_rules_and_tables() {
        let temp = fixture();
        let html = load_html(&temp.path).expect("html");
        let aria = load_aria(&temp.path).expect("aria");
        let elements = render_elements(&html).expect("render elements");
        assert!(elements.starts_with("// @generated"));
        assert!(elements.contains("RoleRule::Fixed(\"button\")"));
        assert!(elements.contains("RoleRule::ByAttr { attr: \"type\", map: &[(\"checkbox\", Some(\"checkbox\")), (\"hidden\", None)], default: Some(\"textbox\") }"));
        assert!(elements.contains("#[rustfmt::skip]"));
        let roles = render_aria(&aria).expect("render aria");
        assert!(roles.contains("prohibited_attributes: &[\"aria-label\"]"));
        assert!(roles.contains("name_required: true"));
    }

    #[test]
    fn rejects_an_invalid_schema_token() {
        let err = lit("bad name!\"").expect_err("must fail");
        assert!(err.to_string().contains("invalid schema token"));
    }
}
