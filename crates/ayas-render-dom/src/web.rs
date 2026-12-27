//! wasm32 web backend: `Dom` implemented with `web-sys`.

use std::cell::RefCell;
use std::rc::Rc;

use ayas_core::Node;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, EventTarget, Node as WebNode};

use crate::dom::{Dom, NodeKind};
use crate::hydrate::hydrate_root;

/// Hydrates one island root element against the component's rebuilt node tree.
pub fn hydrate_component(root: &Element, node: Node) {
    let dom = WebDom::new();
    let root_node: WebNode = root.clone().into();
    hydrate_root(&dom, &root_node, &node);
}

#[derive(Clone)]
struct WebDom {
    keep: Rc<RefCell<Vec<Closure<dyn FnMut()>>>>,
}

impl WebDom {
    fn new() -> Self {
        Self {
            keep: Rc::new(RefCell::new(Vec::new())),
        }
    }
}

fn document() -> Option<Document> {
    web_sys::window()?.document()
}

fn null_node() -> WebNode {
    JsValue::NULL.unchecked_into()
}

impl Dom for WebDom {
    type Node = WebNode;

    fn kind(&self, node: &WebNode) -> NodeKind {
        match node.node_type() {
            1 => NodeKind::Element,
            3 => NodeKind::Text,
            8 => NodeKind::Comment,
            _ => NodeKind::Other,
        }
    }

    fn tag(&self, node: &WebNode) -> Option<String> {
        node.dyn_ref::<Element>()
            .map(|element| element.tag_name().to_ascii_lowercase())
    }

    fn children(&self, node: &WebNode) -> Vec<WebNode> {
        let list = node.child_nodes();
        let mut out = Vec::new();
        for index in 0..list.length() {
            if let Some(child) = list.item(index) {
                out.push(child);
            }
        }
        out
    }

    fn get_attr(&self, node: &WebNode, name: &str) -> Option<String> {
        node.dyn_ref::<Element>()?.get_attribute(name)
    }

    fn set_attr(&self, node: &WebNode, name: &str, value: &str) {
        if let Some(element) = node.dyn_ref::<Element>() {
            let _ = element.set_attribute(name, value);
        }
    }

    fn remove_attr(&self, node: &WebNode, name: &str) {
        if let Some(element) = node.dyn_ref::<Element>() {
            let _ = element.remove_attribute(name);
        }
    }

    fn create_element(&self, tag: &str) -> WebNode {
        match document() {
            Some(document) => match document.create_element(tag) {
                Ok(element) => element.into(),
                Err(_) => null_node(),
            },
            None => null_node(),
        }
    }

    fn create_text(&self, text: &str) -> WebNode {
        match document() {
            Some(document) => document.create_text_node(text).into(),
            None => null_node(),
        }
    }

    fn append(&self, parent: &WebNode, child: &WebNode) {
        let _ = parent.append_child(child);
    }

    fn clear(&self, parent: &WebNode) {
        while let Some(child) = parent.first_child() {
            let _ = parent.remove_child(&child);
        }
    }

    fn set_text(&self, node: &WebNode, text: &str) {
        node.set_text_content(Some(text));
    }

    fn add_listener(&self, node: &WebNode, event: &str, handler: Box<dyn Fn()>) {
        let Some(target) = node.dyn_ref::<EventTarget>() else {
            return;
        };
        let closure = Closure::wrap(Box::new(move || handler()) as Box<dyn FnMut()>);
        let _ = target.add_event_listener_with_callback(event, closure.as_ref().unchecked_ref());
        self.keep.borrow_mut().push(closure);
    }
}
