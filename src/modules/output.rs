use std::fs::OpenOptions;
use std::io::Write;

pub fn write_to_file(filepath: &str, content: &str) -> Result<(), std::io::Error> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(filepath)?;

    writeln!(file, "{}", content)?;
    Ok(())
}
