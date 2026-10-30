fn main() {
    let text = String::from(" hello world");
    println!("{}", first_word(&text))
}

fn first_word(text: &str) -> &str {
    let bytes = text.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &text[..i];
        }
    }
    &text[..]
}
