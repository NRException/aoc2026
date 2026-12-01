/// Returns a full copy of contents of file seperated by \n
pub fn read_file(path: &str) -> Result<Vec<String>, std::io::Error> {
    let s: String = std::fs::read_to_string(path)?;
    let b: Vec<String> = s.trim().split("\n").map(|x| x.to_owned()).collect();
    Ok(b)
}
