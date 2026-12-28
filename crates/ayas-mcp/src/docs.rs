//! Bundled Ayas documentation topics and diagnostic explanations.

/// Returns the available topic names and short descriptions.
pub fn topics() -> &'static [(&'static str, &'static str)] {
    &[
        ("overview", "Ayas framework overview and project structure."),
        ("cli", "Command line commands and common workflows."),
        ("routing", "Application routes and rendering modes."),
        ("cache", "Build and runtime cache behavior."),
        ("dev", "Development server, HMR, overlay, lock and token."),
        ("agent", "Read-only MCP tools and agent setup."),
    ]
}

/// Returns one bundled documentation topic by its exact name.
pub fn topic(name: &str) -> Option<&'static str> {
    match name {
        "overview" => Some(include_str!("../docs/overview.md")),
        "cli" => Some(include_str!("../docs/cli.md")),
        "routing" => Some(include_str!("../docs/routing.md")),
        "cache" => Some(include_str!("../docs/cache.md")),
        "dev" => Some(include_str!("../docs/dev.md")),
        "agent" => Some(include_str!("../docs/agent.md")),
        _ => None,
    }
}

/// Returns a topic index with one-line descriptions.
pub fn index() -> String {
    topics()
        .iter()
        .map(|(name, description)| format!("{name}: {description}\n"))
        .collect()
}

/// Returns all bundled topics in index order.
pub fn all() -> String {
    topics()
        .iter()
        .filter_map(|(name, _)| topic(name))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A cause, fixes and documentation link for a known diagnostic code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Explain {
    /// Stable diagnostic code.
    pub code: &'static str,
    /// Typical cause of the diagnostic.
    pub cause: &'static str,
    /// Suggested corrective actions.
    pub fixes: &'static [&'static str],
    /// URL or bundled topic identifier for further reading.
    pub learn_more: &'static str,
}

const EXPLANATIONS: [Explain; 8] = [
    Explain {
        code: "AYAS-BUILD-EMPTYAPI",
        cause: "The application has no discoverable page route.",
        fixes: &[
            "Add app/page.rs or another app route.",
            "Check that route source files are under app/.",
        ],
        learn_more: "docs:routing",
    },
    Explain {
        code: "AYAS-BUILD-PPR-DYNAMIC",
        cause: "A prerendered route depends on request-time data.",
        fixes: &[
            "Use a static data source for prerendering.",
            "Switch the route to a dynamic rendering mode.",
        ],
        learn_more: "docs:routing",
    },
    Explain {
        code: "AYAS-CACHE-KEY",
        cause: "A cached operation does not define a stable key.",
        fixes: &[
            "Provide a deterministic key for the cached value.",
            "Include every input that changes the result.",
        ],
        learn_more: "docs:cache",
    },
    Explain {
        code: "AYAS-DEV-PORT",
        cause: "The requested development port is unavailable.",
        fixes: &[
            "Choose another port with ayas dev --port.",
            "Stop the process currently using that port.",
        ],
        learn_more: "docs:dev",
    },
    Explain {
        code: "E0308",
        cause: "A value has a different type from the type expected here.",
        fixes: &[
            "Make the expression produce the expected type.",
            "Convert or borrow the value explicitly.",
        ],
        learn_more: "https://doc.rust-lang.org/error_codes/E0308.html",
    },
    Explain {
        code: "E0425",
        cause: "A name is not in scope or does not exist.",
        fixes: &[
            "Check spelling and module visibility.",
            "Import the item or define it in this scope.",
        ],
        learn_more: "https://doc.rust-lang.org/error_codes/E0425.html",
    },
    Explain {
        code: "E0599",
        cause: "The requested method or associated item is unavailable for this type.",
        fixes: &[
            "Check the receiver type and available methods.",
            "Import the trait that provides the method.",
        ],
        learn_more: "https://doc.rust-lang.org/error_codes/E0599.html",
    },
    Explain {
        code: "E0603",
        cause: "Code refers to a private item outside its visibility boundary.",
        fixes: &[
            "Use a public re-export if one exists.",
            "Change the defining item's visibility when appropriate.",
        ],
        learn_more: "https://doc.rust-lang.org/error_codes/E0603.html",
    },
];

/// Looks up a framework or Rust compiler diagnostic explanation.
pub fn explain(code: &str) -> Option<Explain> {
    EXPLANATIONS.iter().find(|item| item.code == code).copied()
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn lists_six_topics_and_rejects_unknown_topics() {
        assert_eq!(topics().len(), 6);
        assert!(topic("absent").is_none());
        assert!(topic("overview").is_some_and(|text| !text.trim().is_empty()));
    }

    #[test]
    fn explains_known_and_unknown_codes() {
        let explanation = explain("E0308").expect("known code");
        assert_eq!(explanation.fixes.len(), 2);
        assert!(explain("E9999").is_none());
    }

    #[test]
    fn bundled_docs_are_nonempty_and_have_no_em_dash() {
        for (name, _) in topics() {
            let text = topic(name).expect("bundled topic");
            assert!(!text.trim().is_empty());
            assert!(!text.contains('—'));
        }
    }
}
