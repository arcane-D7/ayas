//! Conversion of scene accessibility semantics to AccessKit nodes.

use accesskit::{Action, Node, NodeId, Rect, Role, TreeInfo, TreeUpdate};
use ayas_scene::{SceneNodeId, a11y::SceneA11yNode};

/// Builds a complete AccessKit tree update using physical-pixel bounds.
/// Scene bounds are logical pixels and are multiplied by the window scale factor.
pub fn build_tree_update(
    root: &SceneA11yNode,
    scale: f64,
    focused: Option<SceneNodeId>,
) -> TreeUpdate {
    let mut nodes = Vec::new();
    convert(root, scale, focused, &mut nodes);
    TreeUpdate {
        nodes,
        tree: Some(TreeInfo::new(id(root.id))),
        tree_id: accesskit::TreeId::ROOT,
        focus: focused.map(id).unwrap_or_else(|| id(root.id)),
    }
}
fn id(id: SceneNodeId) -> NodeId {
    NodeId(id.0)
}
fn convert(
    source: &SceneA11yNode,
    scale: f64,
    focused: Option<SceneNodeId>,
    nodes: &mut Vec<(NodeId, Node)>,
) {
    nodes.push((id(source.id), build_node(source, scale, focused)));
    for child in &source.children {
        convert(child, scale, focused, nodes);
    }
}

fn build_node(source: &SceneA11yNode, scale: f64, focused: Option<SceneNodeId>) -> Node {
    let mut node = Node::new(role(&source.role));
    if !source.name.is_empty() {
        node.set_label(source.name.clone());
    }
    if let Some(value) = &source.value {
        node.set_value(value.clone());
    }
    node.set_bounds(Rect {
        x0: f64::from(source.bounds.x) * scale,
        y0: f64::from(source.bounds.y) * scale,
        x1: f64::from(source.bounds.right()) * scale,
        y1: f64::from(source.bounds.bottom()) * scale,
    });
    node.set_children(
        source
            .children
            .iter()
            .map(|child| id(child.id))
            .collect::<Vec<_>>(),
    );
    set_actions_and_states(&mut node, source, focused);
    node
}

fn set_actions_and_states(node: &mut Node, source: &SceneA11yNode, focused: Option<SceneNodeId>) {
    if source.focusable || focused == Some(source.id) {
        node.add_action(Action::Focus);
    }
    if matches!(source.role.as_str(), "button" | "link") {
        node.add_action(Action::Click);
    }
    if matches!(source.role.as_str(), "textbox" | "searchbox") {
        node.add_action(Action::SetValue);
    }
    for state in &source.states {
        match state.as_str() {
            "disabled=true" => node.set_disabled(),
            "expanded=true" => node.set_expanded(true),
            "selected=true" => node.set_selected(true),
            "checked=true" => node.set_toggled(accesskit::Toggled::True),
            _ => {}
        }
    }
}
fn role(role: &str) -> Role {
    match role {
        "button" => Role::Button,
        "link" => Role::Link,
        "heading" => Role::Heading,
        "textbox" => Role::TextInput,
        "multiline-textbox" => Role::MultilineTextInput,
        "searchbox" => Role::SearchInput,
        "combobox" => Role::ComboBox,
        "list" => Role::List,
        "listitem" => Role::ListItem,
        "img" => Role::Image,
        "navigation" => Role::Navigation,
        "main" => Role::Main,
        "banner" => Role::Header,
        "contentinfo" => Role::Footer,
        "label" => Role::Label,
        _ => Role::GenericContainer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ayas_scene::Rect as SceneRect;
    #[test]
    fn creates_scaled_button_tree() {
        let root = SceneA11yNode {
            id: SceneNodeId(1),
            role: "button".into(),
            name: "Save".into(),
            value: None,
            bounds: SceneRect {
                x: 2.0,
                y: 3.0,
                width: 10.0,
                height: 8.0,
            },
            focusable: true,
            states: vec![],
            children: vec![],
        };
        let update = build_tree_update(&root, 2.0, Some(root.id));
        assert_eq!(update.nodes.len(), 1);
        let node = &update.nodes[0].1;
        assert_eq!(node.role(), Role::Button);
        assert_eq!(node.label(), Some("Save"));
        assert!(node.supports_action(Action::Click));
        assert!(node.supports_action(Action::Focus));
        assert_eq!(
            node.bounds(),
            Some(Rect {
                x0: 4.0,
                y0: 6.0,
                x1: 24.0,
                y1: 22.0,
            })
        );
    }

    #[test]
    fn maps_input_role_value_and_states() {
        let root = SceneA11yNode {
            id: SceneNodeId(2),
            role: "textbox".into(),
            name: "Title".into(),
            value: Some("Draft".into()),
            bounds: SceneRect::default(),
            focusable: true,
            states: vec!["disabled=true".into(), "selected=true".into()],
            children: vec![],
        };
        let update = build_tree_update(&root, 1.0, None);
        let node = &update.nodes[0].1;
        assert_eq!(node.role(), Role::TextInput);
        assert_eq!(node.label(), Some("Title"));
        assert_eq!(node.value(), Some("Draft"));
        assert!(node.supports_action(Action::SetValue));
        assert!(node.is_disabled());
        assert_eq!(node.is_selected(), Some(true));
    }
}
