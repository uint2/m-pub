pub trait Asciify {
    /// Retains only the ascii characters in a string.
    fn ascii_only(&self) -> String;
}

impl<S: AsRef<str>> Asciify for S {
    fn ascii_only(&self) -> String {
        let value = self.as_ref();
        let mut buffer = String::with_capacity(value.len());
        buffer.extend(value.chars().filter(|v| v.is_ascii()));
        buffer.trim().to_string()
    }
}

#[test]

fn asciify() {
    let emoji_string = "🚀 Hobbies/💪🏽 Exercise";
    assert_eq!(emoji_string.ascii_only(), "Hobbies/ Exercise")
}
