//! Host tests: hydration engine against an in-memory fake DOM.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use ayas_core::{Event, Node, NodeData};
use ayas_reactive::{Owner, signal};
use ayas_render_dom::{Dom, NodeKind, hydrate_root};

#[derive(Clone, Default)]
struct FakeDom {
    tree: Rc<RefCell<Vec<FakeNode>>>,
}

type EventHandler = Rc<dyn Fn(&Event)>;
type NamedHandler = (String, EventHandler);

#[derive(Clone)]
enum FakeKind {
    Element {
        tag: String,
        attrs: BTreeMap<String, String>,
        children: Vec<usize>,
        listeners: Vec<NamedHandler>,
    },
    Text(String),
}

struct FakeNode {
    kind: FakeKind,
}

impl FakeDom {
    fn new() -> Self {
        Self::default()
    }

    fn push(&self, kind: FakeKind) -> usize {
        let mut tree = self.tree.borrow_mut();
        tree.push(FakeNode { kind });
        tree.len() - 1
    }

    fn element(&self, tag: &str, attrs: &[(&str, &str)]) -> usize {
        let mut map = BTreeMap::new();
        for (name, value) in attrs {
            map.insert((*name).to_owned(), (*value).to_owned());
        }
        self.push(FakeKind::Element {
            tag: tag.to_owned(),
            attrs: map,
            children: Vec::new(),
            listeners: Vec::new(),
        })
    }

    fn text(&self, value: &str) -> usize {
        self.push(FakeKind::Text(value.to_owned()))
    }

    fn append(&self, parent: usize, child: usize) {
        let mut tree = self.tree.borrow_mut();
        if let FakeKind::Element { children, .. } = &mut tree[parent].kind {
            children.push(child);
        }
    }

    fn trigger(&self, node: usize, event: &str) {
        let handlers: Vec<EventHandler> = {
            let tree = self.tree.borrow();
            match &tree[node].kind {
                FakeKind::Element { listeners, .. } => listeners
                    .iter()
                    .filter(|(name, _)| name == event)
                    .map(|(_, handler)| Rc::clone(handler))
                    .collect(),
                FakeKind::Text(_) => Vec::new(),
            }
        };
        let event_data = Event::new("click");
        for handler in handlers {
            handler(&event_data);
        }
    }

    fn text_content(&self, node: usize) -> String {
        let tree = self.tree.borrow();
        match &tree[node].kind {
            FakeKind::Text(value) => value.clone(),
            FakeKind::Element { children, .. } => children
                .iter()
                .map(|child| Self::text_of(&tree, *child))
                .collect::<Vec<_>>()
                .join(""),
        }
    }

    fn text_of(tree: &[FakeNode], node: usize) -> String {
        match &tree[node].kind {
            FakeKind::Text(value) => value.clone(),
            FakeKind::Element { children, .. } => children
                .iter()
                .map(|child| Self::text_of(tree, *child))
                .collect::<Vec<_>>()
                .join(""),
        }
    }

    fn attr(&self, node: usize, name: &str) -> Option<String> {
        let tree = self.tree.borrow();
        match &tree[node].kind {
            FakeKind::Element { attrs, .. } => attrs.get(name).cloned(),
            FakeKind::Text(_) => None,
        }
    }
}

impl Dom for FakeDom {
    type Node = usize;

    fn kind(&self, node: &usize) -> NodeKind {
        match self.tree.borrow()[*node].kind {
            FakeKind::Element { .. } => NodeKind::Element,
            FakeKind::Text(_) => NodeKind::Text,
        }
    }

    fn tag(&self, node: &usize) -> Option<String> {
        let tree = self.tree.borrow();
        match &tree[*node].kind {
            FakeKind::Element { tag, .. } => Some(tag.clone()),
            FakeKind::Text(_) => None,
        }
    }

    fn children(&self, node: &usize) -> Vec<usize> {
        let tree = self.tree.borrow();
        match &tree[*node].kind {
            FakeKind::Element { children, .. } => children.clone(),
            FakeKind::Text(_) => Vec::new(),
        }
    }

    fn get_attr(&self, node: &usize, name: &str) -> Option<String> {
        self.attr(*node, name)
    }

    fn attr_names(&self, node: &usize) -> Vec<String> {
        match &self.tree.borrow()[*node].kind {
            FakeKind::Element { attrs, .. } => attrs.keys().cloned().collect(),
            FakeKind::Text(_) => vec![],
        }
    }
    fn text(&self, node: &usize) -> Option<String> {
        match &self.tree.borrow()[*node].kind {
            FakeKind::Text(value) => Some(value.clone()),
            _ => None,
        }
    }
    fn set_attr(&self, node: &usize, name: &str, value: &str) {
        let mut tree = self.tree.borrow_mut();
        if let FakeKind::Element { attrs, .. } = &mut tree[*node].kind {
            attrs.insert(name.to_owned(), value.to_owned());
        }
    }

    fn remove_attr(&self, node: &usize, name: &str) {
        let mut tree = self.tree.borrow_mut();
        if let FakeKind::Element { attrs, .. } = &mut tree[*node].kind {
            attrs.remove(name);
        }
    }

    fn create_element(&self, tag: &str) -> usize {
        self.element(tag, &[])
    }

    fn create_text(&self, text: &str) -> usize {
        self.text(text)
    }

    fn append(&self, parent: &usize, child: &usize) {
        FakeDom::append(self, *parent, *child);
    }

    fn same_node(&self, left: &usize, right: &usize) -> bool {
        left == right
    }
    fn remove_child(&self, parent: &usize, child: &usize) {
        let mut tree = self.tree.borrow_mut();
        if let FakeKind::Element { children, .. } = &mut tree[*parent].kind {
            children.retain(|id| id != child);
        }
    }

    fn insert_before(&self, parent: &usize, child: &usize, reference: &usize) {
        self.remove_child(parent, child);
        let mut tree = self.tree.borrow_mut();
        if let FakeKind::Element { children, .. } = &mut tree[*parent].kind {
            let index = children
                .iter()
                .position(|id| id == reference)
                .unwrap_or(children.len());
            children.insert(index, *child);
        }
    }

    fn clear(&self, parent: &usize) {
        let mut tree = self.tree.borrow_mut();
        if let FakeKind::Element { children, .. } = &mut tree[*parent].kind {
            children.clear();
        }
    }

    fn set_text(&self, node: &usize, text: &str) {
        let mut tree = self.tree.borrow_mut();
        if let FakeKind::Text(value) = &mut tree[*node].kind {
            *value = text.to_owned();
        }
    }

    fn add_listener(&self, node: &usize, event: &str, handler: Box<dyn Fn(&Event)>) {
        let mut tree = self.tree.borrow_mut();
        if let FakeKind::Element { listeners, .. } = &mut tree[*node].kind {
            listeners.push((event.to_owned(), Rc::from(handler)));
        }
    }
}

fn counter_node(count: ayas_reactive::Signal<u32>) -> Node {
    Node::element("button")
        .attr_text("class", "btn")
        .listener("onclick", move |_| count.update(|n| *n += 1))
        .child("Clicks: ")
        .child(Node::dynamic(move || Node::text(count.get().to_string())))
        .build()
}

#[test]
fn hydrates_slots_and_reacts_to_clicks() {
    let owner = Owner::new();
    owner.with(|| {
        let dom = FakeDom::new();
        let root = dom.element("ayas-island", &[("data-ay-island", "counter")]);
        let button = dom.element("button", &[("class", "btn")]);
        let label = dom.text("Clicks: ");
        let slot = dom.element("ayas-slot", &[("data-ay", "0")]);
        let initial = dom.text("Clicks: 3");
        dom.append(slot, initial);
        dom.append(button, label);
        dom.append(button, slot);
        dom.append(root, button);

        let count = signal(3u32);
        let node = counter_node(count);
        hydrate_root(&dom, &root, &node);
        assert_eq!(dom.text_content(root), "Clicks: 3");
        assert_eq!(dom.attr(button, "class").as_deref(), Some("btn"));

        dom.trigger(button, "click");
        assert_eq!(dom.text_content(root), "Clicks: 4");
        dom.trigger(button, "click");
        assert_eq!(dom.text_content(root), "Clicks: 5");
    });
}

#[test]
fn rebuilds_children_on_hydration_mismatch() {
    let owner = Owner::new();
    owner.with(|| {
        let dom = FakeDom::new();
        let root = dom.element("ayas-island", &[("data-ay-island", "counter")]);
        let wrong = dom.element("div", &[]);
        dom.append(root, wrong);

        let node = Node::element("p").child("fresh").build();
        hydrate_root(&dom, &root, &node);
        assert_eq!(dom.children(&root).len(), 1);
        assert_eq!(dom.tag(&dom.children(&root)[0]).as_deref(), Some("p"));
        assert_eq!(dom.text_content(root), "fresh");
    });
}

#[test]
fn dynamic_attributes_update_on_signal_change() {
    let owner = Owner::new();
    owner.with(|| {
        let dom = FakeDom::new();
        let root = dom.element("ayas-island", &[("data-ay-island", "widget")]);
        let span = dom.element("span", &[("data-state", "idle")]);
        dom.append(root, span);

        let active = signal(false);
        let button = Node::element("span")
            .attr(ayas_core::Attr::dynamic("data-state", move || {
                Some(if active.get() { "busy" } else { "idle" }.to_owned())
            }))
            .build();
        let NodeData::Element { .. } = button.data() else {
            unreachable!("element node");
        };
        hydrate_root(&dom, &root, &button);
        assert_eq!(dom.attr(span, "data-state").as_deref(), Some("idle"));
        active.set(true);
        assert_eq!(dom.attr(span, "data-state").as_deref(), Some("busy"));
    });
}

#[test]
fn static_tree_with_fragments_flattens() {
    let owner = Owner::new();
    owner.with(|| {
        let dom = FakeDom::new();
        let root = dom.element("ayas-island", &[("data-ay-island", "frag")]);
        let first = dom.text("a");
        let second = dom.element("b", &[]);
        let third = dom.text("c");
        dom.append(root, first);
        dom.append(root, second);
        dom.append(root, third);
        let node = Node::fragment(vec![
            Node::text("a"),
            Node::element("b").build(),
            Node::static_node(Node::text("c")),
        ]);
        hydrate_root(&dom, &root, &node);
        assert_eq!(dom.children(&root).len(), 3);
        assert_eq!(dom.text_content(root), "ac");
    });
}
