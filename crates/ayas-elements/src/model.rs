//! Schema data types shared by the generated tables and the query functions.

/// Rule that resolves an element to its implicit ARIA role (HTML-AAM subset).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RoleRule {
    /// The element has no implicit role.
    None,
    /// The element always has this implicit role.
    Fixed(&'static str),
    /// The element has `then` when `attr` is present, otherwise `otherwise`.
    IfAttr {
        /// Attribute whose presence selects the role.
        attr: &'static str,
        /// Role when the attribute is present.
        then: &'static str,
        /// Role when the attribute is absent.
        otherwise: Option<&'static str>,
    },
    /// The element role depends on the value of `attr`.
    ByAttr {
        /// Attribute whose value selects the role.
        attr: &'static str,
        /// Value to role mapping; `None` means the value has no role.
        map: &'static [(&'static str, Option<&'static str>)],
        /// Role when the attribute is absent or the value is not in `map`.
        default: Option<&'static str>,
    },
}

impl RoleRule {
    /// Resolves the implicit role using an attribute lookup (name to optional value).
    ///
    /// Attribute names are matched case-sensitively; attribute values are matched ASCII
    /// case-insensitively (HTML keywords).
    pub fn resolve(&self, attr: &dyn Fn(&str) -> Option<String>) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Fixed(role) => Some(role),
            Self::IfAttr {
                attr: name,
                then,
                otherwise,
            } => {
                if attr(name).is_some() {
                    Some(then)
                } else {
                    *otherwise
                }
            }
            Self::ByAttr {
                attr: name,
                map,
                default,
            } => match attr(name) {
                Some(value) => map
                    .iter()
                    .find(|(key, _)| key.eq_ignore_ascii_case(&value))
                    .map_or(*default, |(_, role)| *role),
                None => *default,
            },
        }
    }
}

/// One HTML element from the schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElementDef {
    /// Lowercase element name, for example `button`.
    pub name: &'static str,
    /// Element-specific attributes (global and event attributes live in separate tables).
    pub attributes: &'static [&'static str],
    /// Implicit ARIA role rule.
    pub role: RoleRule,
    /// True for void elements (no closing tag and no children).
    pub void: bool,
}

impl ElementDef {
    /// True when the element accepts `attr` among its element-specific attributes.
    pub fn has_attribute(&self, attr: &str) -> bool {
        self.attributes.contains(&attr)
    }

    /// Resolves the implicit role given an attribute lookup.
    pub fn implicit_role(&self, attr: &dyn Fn(&str) -> Option<String>) -> Option<&'static str> {
        self.role.resolve(attr)
    }
}

/// One concrete ARIA role from the schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoleDef {
    /// Role token, for example `button`.
    pub name: &'static str,
    /// Role-specific ARIA attributes (global ARIA attributes are allowed unless prohibited).
    pub allowed_attributes: &'static [&'static str],
    /// ARIA attributes explicitly prohibited on this role, for example `aria-label` on `generic`.
    pub prohibited_attributes: &'static [&'static str],
    /// True when the role requires an accessible name (WAI-ARIA naming rule).
    pub name_required: bool,
}
