use ayas_macros::rsx;

fn main() {
    let _ = rsx! { <button aria-checked="true">"x"</button> };
}
