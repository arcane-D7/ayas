use ayas_macros::controller;

#[controller("/api")]
impl Api {
    #[get("/")]
    fn list(&self, _ctx: &()) {}
}

fn main() {}
