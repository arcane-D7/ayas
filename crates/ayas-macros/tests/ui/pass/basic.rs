use ayas_macros::rsx;

fn main() {
    let node = rsx! {
        <div class="card">
            <p>"Hello"</p>
            <br>
        </div>
    };
    assert!(format!("{node:?}").contains("<div"));
}
