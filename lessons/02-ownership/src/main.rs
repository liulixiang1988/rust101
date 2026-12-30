use ownership::{first_word, word_counts};

fn main() {
    let text = String::from("rust makes systems reliable rust makes learning fun");
    let first = first_word(&text);
    let counts = word_counts(&text);
    println!("原文: {text}");
    println!("首词: {first:?}");
    println!("rust 出现了 {:?} 次", counts.get("rust"));
}
