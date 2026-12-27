use ayas_macros::rsx;

fn main() {
    let _node = rsx! {
        <Suspense fallback={ayas_core::Node::text("loading")}>
            <p>"ready"</p>
        </Suspense>
    };
}
