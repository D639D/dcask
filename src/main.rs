use dcask::DCask;
use dcask::errors;
use dcask::utils::create_data_file;
fn main() -> Result<(), errors::DCaskErr> {
    create_data_file(2);
    Ok(())
}
