//! wasm32 web backend: `Dom` implemented with `web-sys`.

use std::cell::RefCell;
use std::rc::Rc;

use ayas_core::Node;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Document, Element, EventTarget, Node as WebNode, Request, RequestInit, Response};

use crate::dom::{Dom, NodeKind};
use crate::error::ServerError;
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

/// POSTs a JSON body to a server function endpoint and returns the response text.
pub async fn fetch_text(path: &str, body: &str) -> Result<String, ServerError> {
    let window = web_sys::window().ok_or_else(|| ServerError::internal("no window"))?;
    let options = RequestInit::new();
    options.set_method("POST");
    options.set_body(&JsValue::from_str(body));
    let request = Request::new_with_str_and_init(path, &options)
        .map_err(|err| ServerError::internal(format!("fetch failed: {}", js_error(&err))))?;
    let promise = window.fetch_with_request(&request);
    let value = JsFuture::from(promise)
        .await
        .map_err(|err| ServerError::internal(format!("fetch failed: {}", js_error(&err))))?;
    let response: Response = value
        .dyn_into()
        .map_err(|_| ServerError::internal("fetch did not return a response"))?;
    let status = response.status();
    let text = JsFuture::from(response.text().map_err(|err| {
        ServerError::internal(format!("failed to read response: {}", js_error(&err)))
    })?)
    .await
    .map_err(|err| ServerError::internal(format!("failed to read response: {}", js_error(&err))))?;
    let text = text.as_string().unwrap_or_default();
    if !response.ok() {
        return Err(ServerError::new(status, text));
    }
    Ok(text)
}

fn js_error(value: &JsValue) -> String {
    value.as_string().unwrap_or_else(|| format!("{value:?}"))
}

/// Spawns a detached async task on the browser event loop.
pub fn spawn(future: impl std::future::Future<Output = ()> + 'static) {
    wasm_bindgen_futures::spawn_local(future);
}
