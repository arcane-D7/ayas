use ayas_macros::rsx;

fn main() {
    let _ = rsx! { <Suspense fallback={ayas_core::Node::text("loading")} extra="no"><p>"ready"</p></Suspense> };
}
