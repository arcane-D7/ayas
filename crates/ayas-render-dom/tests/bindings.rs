//! Counting DOM tests for guarded attributes, text slots, nested dynamics, and cleanup.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use ayas_core::{Attr, Event, EventPayload, Modifiers, Node};
use ayas_reactive::{effect, signal};
use ayas_render_dom::{Dom, NodeKind, hydrate_root};

#[derive(Clone, Default)]
struct CountingDom {
    nodes: Rc<RefCell<Vec<Entry>>>,
    counts: Rc<Counts>,
}
#[derive(Default)]
struct Counts {
    create_text: Cell<usize>,
    create_element: Cell<usize>,
    set_text: Cell<usize>,
    set_attr: Cell<usize>,
    remove_attr: Cell<usize>,
    clear: Cell<usize>,
    remove_listeners: Cell<usize>,
    insert_before: Cell<usize>,
    remove_child: Cell<usize>,
    add_listener: Cell<usize>,
}
type EventHandler = Rc<dyn Fn(&Event)>;
type NamedHandler = (String, EventHandler);

#[derive(Clone)]
enum Kind {
    Element {
        tag: String,
        attrs: BTreeMap<String, String>,
        children: Vec<usize>,
        listeners: Vec<NamedHandler>,
    },
    Text(String),
}
struct Entry {
    kind: Kind,
}
impl CountingDom {
    fn add(&self, kind: Kind) -> usize {
        let mut n = self.nodes.borrow_mut();
        n.push(Entry { kind });
        n.len() - 1
    }
    fn element(&self, tag: &str, attrs: &[(&str, &str)]) -> usize {
        let mut a = BTreeMap::new();
        for (k, v) in attrs {
            a.insert((*k).into(), (*v).into());
        }
        self.add(Kind::Element {
            tag: tag.into(),
            attrs: a,
            children: vec![],
            listeners: vec![],
        })
    }
    fn text(&self, value: &str) -> usize {
        self.add(Kind::Text(value.into()))
    }
    fn link(&self, p: usize, c: usize) {
        if let Kind::Element { children, .. } = &mut self.nodes.borrow_mut()[p].kind {
            children.push(c);
        }
    }
    fn attr(&self, id: usize, name: &str) -> Option<String> {
        match &self.nodes.borrow()[id].kind {
            Kind::Element { attrs, .. } => attrs.get(name).cloned(),
            _ => None,
        }
    }
    fn fire(&self, node: usize) {
        self.fire_event(node, &Event::new("click"));
    }
    fn fire_event(&self, node: usize, event: &Event) {
        let handlers = match &self.nodes.borrow()[node].kind {
            Kind::Element { listeners, .. } => listeners
                .iter()
                .filter(|(kind, _)| kind == event.kind())
                .map(|(_, handler)| Rc::clone(handler))
                .collect(),
            _ => Vec::new(),
        };
        for handler in handlers {
            handler(event);
        }
    }
    fn order(&self, parent: usize) -> Vec<String> {
        self.children(&parent)
            .iter()
            .map(|id| self.attr(*id, "data-ay-key").unwrap_or_default())
            .collect()
    }
    fn reset(&self) {
        self.counts.create_text.set(0);
        self.counts.create_element.set(0);
        self.counts.set_text.set(0);
        self.counts.set_attr.set(0);
        self.counts.remove_attr.set(0);
        self.counts.clear.set(0);
        self.counts.remove_listeners.set(0);
        self.counts.insert_before.set(0);
        self.counts.remove_child.set(0);
        self.counts.add_listener.set(0);
    }
    fn text_value(&self, id: usize) -> String {
        match &self.nodes.borrow()[id].kind {
            Kind::Text(v) => v.clone(),
            _ => String::new(),
        }
    }
}
impl Dom for CountingDom {
    type Node = usize;
    fn kind(&self, n: &usize) -> NodeKind {
        match self.nodes.borrow()[*n].kind {
            Kind::Text(_) => NodeKind::Text,
            _ => NodeKind::Element,
        }
    }
    fn tag(&self, n: &usize) -> Option<String> {
        match &self.nodes.borrow()[*n].kind {
            Kind::Element { tag, .. } => Some(tag.clone()),
            _ => None,
        }
    }
    fn children(&self, n: &usize) -> Vec<usize> {
        match &self.nodes.borrow()[*n].kind {
            Kind::Element { children, .. } => children.clone(),
            _ => vec![],
        }
    }
    fn get_attr(&self, n: &usize, k: &str) -> Option<String> {
        self.attr(*n, k)
    }
    fn attr_names(&self, n: &usize) -> Vec<String> {
        match &self.nodes.borrow()[*n].kind {
            Kind::Element { attrs, .. } => attrs.keys().cloned().collect(),
            Kind::Text(_) => vec![],
        }
    }
    fn text(&self, n: &usize) -> Option<String> {
        match &self.nodes.borrow()[*n].kind {
            Kind::Text(value) => Some(value.clone()),
            _ => None,
        }
    }
    fn set_attr(&self, n: &usize, k: &str, v: &str) {
        self.counts.set_attr.set(self.counts.set_attr.get() + 1);
        if let Kind::Element { attrs, .. } = &mut self.nodes.borrow_mut()[*n].kind {
            attrs.insert(k.into(), v.into());
        }
    }
    fn remove_attr(&self, n: &usize, k: &str) {
        self.counts
            .remove_attr
            .set(self.counts.remove_attr.get() + 1);
        if let Kind::Element { attrs, .. } = &mut self.nodes.borrow_mut()[*n].kind {
            attrs.remove(k);
        }
    }
    fn create_element(&self, t: &str) -> usize {
        self.counts
            .create_element
            .set(self.counts.create_element.get() + 1);
        self.element(t, &[])
    }
    fn create_text(&self, t: &str) -> usize {
        self.counts
            .create_text
            .set(self.counts.create_text.get() + 1);
        self.text(t)
    }
    fn append(&self, p: &usize, c: &usize) {
        self.link(*p, *c);
    }
    fn same_node(&self, left: &usize, right: &usize) -> bool {
        left == right
    }
    fn remove_child(&self, parent: &usize, child: &usize) {
        self.counts
            .remove_child
            .set(self.counts.remove_child.get() + 1);
        if let Kind::Element { children, .. } = &mut self.nodes.borrow_mut()[*parent].kind {
            children.retain(|id| id != child);
        }
    }
    fn insert_before(&self, parent: &usize, child: &usize, reference: &usize) {
        self.counts
            .insert_before
            .set(self.counts.insert_before.get() + 1);
        if let Kind::Element { children, .. } = &mut self.nodes.borrow_mut()[*parent].kind {
            children.retain(|id| id != child);
            let index = children
                .iter()
                .position(|id| id == reference)
                .unwrap_or(children.len());
            children.insert(index, *child);
        }
    }
    fn clear(&self, p: &usize) {
        self.counts.clear.set(self.counts.clear.get() + 1);
        if let Kind::Element { children, .. } = &mut self.nodes.borrow_mut()[*p].kind {
            children.clear();
        }
    }
    fn set_text(&self, n: &usize, t: &str) {
        self.counts.set_text.set(self.counts.set_text.get() + 1);
        if let Kind::Text(v) = &mut self.nodes.borrow_mut()[*n].kind {
            *v = t.into();
        }
    }
    fn add_listener(&self, n: &usize, event: &str, h: Box<dyn Fn(&Event)>) {
        self.counts
            .add_listener
            .set(self.counts.add_listener.get() + 1);
        if let Kind::Element { listeners, .. } = &mut self.nodes.borrow_mut()[*n].kind {
            listeners.push((event.to_owned(), Rc::from(h)));
        }
    }
    fn remove_listeners(&self, n: &usize) {
        self.counts
            .remove_listeners
            .set(self.counts.remove_listeners.get() + 1);
        if let Kind::Element { listeners, .. } = &mut self.nodes.borrow_mut()[*n].kind {
            listeners.clear();
        }
    }
}

#[test]
fn attribute_binding_skips_equal_and_writes_only_changed_value() {
    let dom = CountingDom::default();
    let root = dom.element("root", &[]);
    let span = dom.element("span", &[("state", "idle")]);
    dom.link(root, span);
    let state = signal(0u32);
    let node = Node::element("span")
        .attr(Attr::dynamic("state", move || match state.get() {
            0 | 1 => Some("idle".into()),
            2 => Some("busy".into()),
            _ => None,
        }))
        .build();
    hydrate_root(&dom, &root, &node);
    state.set(1);
    assert_eq!(dom.counts.set_attr.get(), 0);
    state.set(2);
    assert_eq!(dom.counts.set_attr.get(), 1);
    assert_eq!(dom.attr(span, "state").as_deref(), Some("busy"));
    state.set(3);
    assert_eq!(dom.counts.remove_attr.get(), 1);
    state.set(4);
    assert_eq!(dom.counts.remove_attr.get(), 1);
}

#[test]
fn dynamic_single_text_reuses_dom_text_node() {
    let dom = CountingDom::default();
    let root = dom.element("root", &[]);
    let slot = dom.element("ayas-slot", &[]);
    let text = dom.text("first");
    dom.link(slot, text);
    dom.link(root, slot);
    let value = signal("first".to_string());
    let node = Node::dynamic(move || Node::text(value.get()));
    hydrate_root(&dom, &root, &node);
    dom.reset();
    value.set("second".into());
    assert_eq!(dom.counts.set_text.get(), 1);
    assert_eq!(dom.counts.create_text.get(), 0);
    assert_eq!(dom.counts.create_element.get(), 0);
    assert_eq!(dom.counts.clear.get(), 0);
    assert_eq!(dom.text_value(text), "second");
}

#[test]
fn keyed_children_move_insert_remove_and_patch_minimally() {
    let (dom, items, list, original) = keyed_fixture();
    verify_keyed_reorder(&dom, &items, list, &original);
    verify_keyed_text_update(&dom, &items);
    verify_keyed_noop(&dom, &items);
}

type KeyedItems = ayas_reactive::Signal<Vec<(&'static str, &'static str)>>;
type KeyedFixture = (CountingDom, KeyedItems, usize, Vec<usize>);

fn keyed_fixture() -> KeyedFixture {
    let dom = CountingDom::default();
    let root = dom.element("root", &[]);
    let items = signal(vec![("a", "A"), ("b", "B"), ("c", "C")]);
    let tree = Node::dynamic(move || {
        Node::element("ul")
            .children(items.get().into_iter().map(|(key, label)| {
                Node::element("li")
                    .key(key.to_string())
                    .child(label)
                    .build()
            }))
            .build()
    });
    hydrate_root(&dom, &root, &tree);
    let slot = dom.children(&root)[0];
    let list = dom.children(&slot)[0];
    let original = dom.children(&list);
    (dom, items, list, original)
}

fn verify_keyed_reorder(dom: &CountingDom, items: &KeyedItems, list: usize, original: &[usize]) {
    dom.reset();
    items.set(vec![("c", "C"), ("a", "A"), ("d", "D")]);
    assert_eq!(dom.counts.create_element.get(), 1);
    assert_eq!(dom.counts.create_text.get(), 1);
    assert_eq!(dom.counts.remove_child.get(), 1);
    assert_eq!(dom.counts.insert_before.get(), 1);
    assert_eq!(dom.order(list), vec!["c", "a", "d"]);
    assert_eq!(dom.children(&list)[0], original[2]);
    assert_eq!(dom.children(&list)[1], original[0]);
}

fn verify_keyed_text_update(dom: &CountingDom, items: &KeyedItems) {
    dom.reset();
    items.set(vec![("c", "C"), ("a", "A updated"), ("d", "D")]);
    assert_eq!(dom.counts.set_text.get(), 1);
    assert_eq!(dom.counts.create_element.get(), 0);
    assert_eq!(dom.counts.create_text.get(), 0);
    assert_eq!(dom.counts.remove_child.get(), 0);
    assert_eq!(dom.counts.insert_before.get(), 0);
}

fn verify_keyed_noop(dom: &CountingDom, items: &KeyedItems) {
    dom.reset();
    items.set(items.get());
    assert_eq!(dom.counts.create_element.get(), 0);
    assert_eq!(dom.counts.create_text.get(), 0);
    assert_eq!(dom.counts.set_text.get(), 0);
    assert_eq!(dom.counts.set_attr.get(), 0);
    assert_eq!(dom.counts.remove_attr.get(), 0);
    assert_eq!(dom.counts.clear.get(), 0);
    assert_eq!(dom.counts.remove_child.get(), 0);
    assert_eq!(dom.counts.insert_before.get(), 0);
}

#[test]
fn event_handlers_batch_signal_writes_and_nest_with_manual_batch() {
    let dom = CountingDom::default();
    let root = dom.element("root", &[]);
    let left = signal(0);
    let right = signal(0);
    let runs = Rc::new(Cell::new(0));
    let observed = Rc::clone(&runs);
    let _effect = effect(move || {
        let _ = left.get() + right.get();
        observed.set(observed.get() + 1);
    });
    let node = Node::element("button")
        .listener("onclick", move |_| {
            ayas_reactive::batch(|| {
                left.set(1);
                ayas_reactive::batch(|| right.set(1));
            });
        })
        .build();
    hydrate_root(&dom, &root, &node);
    let button = dom.children(&root)[0];
    runs.set(0);
    dom.fire(button);
    assert_eq!(runs.get(), 1);

    let untouched = signal(0);
    let untouched_runs = Rc::new(Cell::new(0));
    let observed = Rc::clone(&untouched_runs);
    let _untouched_effect = effect(move || {
        let _ = untouched.get();
        observed.set(observed.get() + 1);
    });
    let quiet_root = dom.element("root", &[]);
    let quiet = Node::element("button").listener("onclick", |_| {}).build();
    hydrate_root(&dom, &quiet_root, &quiet);
    untouched_runs.set(0);
    dom.fire(dom.children(&quiet_root)[0]);
    assert_eq!(untouched_runs.get(), 0);
}

#[test]
fn event_handlers_receive_input_and_key_payloads_inside_batch() {
    let dom = CountingDom::default();
    let root = dom.element("root", &[]);
    let left = signal(0);
    let right = signal(0);
    let runs = Rc::new(Cell::new(0));
    let observed = Rc::clone(&runs);
    let _effect = effect(move || {
        let _ = left.get() + right.get();
        observed.set(observed.get() + 1);
    });
    let received_key = Rc::new(RefCell::new(None));
    let key_target = Rc::clone(&received_key);
    let node = Node::element("input")
        .listener("oninput", move |event| {
            assert_eq!(event.input_value(), Some("typed"));
            left.set(1);
            right.set(1);
        })
        .listener("onkeydown", move |event| {
            *key_target.borrow_mut() = event.key().map(str::to_owned);
        })
        .build();
    hydrate_root(&dom, &root, &node);
    let input = dom.children(&root)[0];
    runs.set(0);
    dom.fire_event(
        input,
        &Event::with_payload(
            "input",
            EventPayload::Input {
                value: "typed".into(),
            },
        ),
    );
    assert_eq!(runs.get(), 1);
    dom.fire_event(
        input,
        &Event::with_payload(
            "keydown",
            EventPayload::Key {
                key: "Enter".into(),
                code: "Enter".into(),
                repeat: false,
                modifiers: Modifiers::default(),
            },
        ),
    );
    assert_eq!(received_key.borrow().as_deref(), Some("Enter"));
}

#[test]
fn rebuilt_slot_binds_nested_dynamics_and_cleans_old_effects_and_listeners() {
    let dom = CountingDom::default();
    let root = dom.element("root", &[]);
    let slot = dom.element("ayas-slot", &[]);
    dom.link(root, slot);
    let show = signal(false);
    let nested = signal("a".to_string());
    let old = signal("old".to_string());
    let node = Node::dynamic(move || {
        if show.get() {
            Node::element("button")
                .listener("onclick", |_| {})
                .child(Node::dynamic(move || Node::text(nested.get())))
                .build()
        } else {
            Node::element("p")
                .listener("onclick", |_| {})
                .child(Node::dynamic(move || Node::text(old.get())))
                .build()
        }
    });
    hydrate_root(&dom, &root, &node);
    let old_text = dom.children(&dom.children(&slot)[0])[0];
    show.set(true);
    assert!(dom.counts.remove_listeners.get() > 0);
    let button = dom.children(&slot)[0];
    let inner_slot = dom.children(&button)[0];
    let nested_text = dom.children(&inner_slot)[0];
    dom.reset();
    nested.set("b".into());
    assert_eq!(dom.text_value(nested_text), "b");
    assert_eq!(dom.counts.set_text.get(), 1);
    dom.reset();
    old.set("stale".into());
    assert_eq!(dom.counts.set_text.get(), 0);
    assert_eq!(dom.counts.create_text.get(), 0);
    assert_eq!(dom.counts.create_element.get(), 0);
    assert_ne!(old_text, nested_text);
}
