use ayas_macros::rsx;

fn main() {
    let _ = rsx! { <Suspense><p>"ready"</p></Suspense> };
}
