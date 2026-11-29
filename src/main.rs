use dcask::DCask;
fn main() {
    let mut db = DCask::new("name").unwrap();
    db.set("key", 1);
    db.get("key");
}
