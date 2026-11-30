use dcask::DCask;
use dcask::errors;
fn main() -> Result<(), errors::DCaskErr> {
    let mut db = DCask::new("name").unwrap();
    db.set("key", 1)?;
    db.set("key2", 2)?;
    Ok(())
}
