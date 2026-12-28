pub fn piglatin(str: &String) -> String {
    str.split_whitespace()
        .map(piglatin_word)
        .collect::<Vec<String>>()
        .join(" ")
}

enum PigLatinType {
    Vowel,
    Consonant,
}

fn piglatin_type(word: &str) -> Option<PigLatinType> {
    let first_char = word.chars().next()?;
    match first_char.to_ascii_lowercase() {
        'a' | 'e' | 'i' | 'o' | 'u' => Some(PigLatinType::Vowel),
        c if c.is_alphabetic() => Some(PigLatinType::Consonant),
        _ => None,
    }
}

fn piglatin_word(word: &str) -> String {
    let mut str = String::from(word);
    match piglatin_type(word) {
        None => String::from(word),
        Some(PigLatinType::Vowel) => str + "-hay",
        Some(PigLatinType::Consonant) => {
            let c = str.remove(0);
            format!("{str}-{c}ay")
        }
    }
}
