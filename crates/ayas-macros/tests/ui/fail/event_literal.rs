use ayas_macros::rsx;

fn main() {
    let _ = rsx! { <button onclick="alert(1)">"x"</button> };
}
