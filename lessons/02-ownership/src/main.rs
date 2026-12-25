use std::collections::HashMap;

fn word_counts(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_owned()).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let text = String::from("rust makes systems reliable rust makes learning fun");
    let counts = word_counts(&text);
    println!("原文: {text}");
    println!("rust 出现了 {:?} 次", counts.get("rust"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_without_consuming_the_input() {
        let text = String::from("rust rust safe");
        let counts = word_counts(&text);
        assert_eq!(counts.get("rust"), Some(&2));
        assert_eq!(counts.get("safe"), Some(&1));
        assert_eq!(counts.get("missing"), None);
        assert_eq!(text, "rust rust safe");
    }
}
