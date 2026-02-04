pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greet_formats_name() {
        let message = greet("Rust");
        assert_eq!(message, "Hello, Rust!");
    }
}