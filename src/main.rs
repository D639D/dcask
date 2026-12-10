use dcask::DCask;
use dcask::errors;
fn main() -> Result<(), errors::DCaskErr> {
    let mut db = DCask::new()?;
    db.set("key1", 1)?;
    db.set("key2", 2.0)?;
    db.set("key2", 2)?;
    db.delete("key1")?;
    println!("{:?}", db.get("key2"));
    Ok(())
}
