use dcask::DCask;

fn main() {
    let mut db = DCask::new("name");
    db.set("key", 13);
    println!("{:?}", db.get("key"));
}
