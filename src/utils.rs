use std::io::{self, Write};

//clear screen
pub fn clear() {
    clearscreen::clear().expect("screen cant be cleared")
}

//user_input
pub fn user_input(prompt: &str) -> Option<String> {
    print!("{prompt}");
    io::stdout().flush().ok()?;
    let mut buf = String::new();
    match io::stdin().read_line(&mut buf) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(buf.trim().to_string()),
    }
}
