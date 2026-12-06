use dcask::DCask;
use dcask::errors;
fn main() -> Result<(), errors::DCaskErr> {
    let mut db = DCask::new()?;
    println!("{:?}", db.get("key"));
    Ok(())
}
