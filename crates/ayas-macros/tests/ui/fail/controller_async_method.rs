use ayas_macros::controller;

#[controller("/api")]
impl Api {
    #[get("/")]
    async fn list(_ctx: &()) {}
}

fn main() {}
