//! Suspense facade integration tests.

use ayas::NodeData;
use ayas::prelude::*;

#[test]
fn rsx_suspense_renders_content_not_fallback() {
    let node = rsx! {
        <main>
            <h1>"Title"</h1>
            <Suspense fallback={rsx! { <p>"loading"</p> }}>
                <p>"ready"</p>
            </Suspense>
        </main>
    };
    let html = ayas::render(&node);
    assert!(html.contains("ready"));
    assert!(!html.contains("loading"));
    let NodeData::Element { children, .. } = node.data() else {
        panic!("main should be an element");
    };
    assert!(
        children
            .iter()
            .any(|child| matches!(child.data(), NodeData::Suspense { .. }))
    );
}
