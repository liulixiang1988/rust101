//! # 谁拥有这些字节？
//!
//! 同一段文本可以产生两种结果：[首词](first_word) 是原文的一部分，
//! [词频表](word_counts) 则能在原文释放后继续使用。先预测下面哪些操作合法，
//! 再用 `cargo test --doc` 同时验证能运行的例子和标有 `compile_fail` 的反例。
//!
//! ## 移动不是复制
//!
//! 把 `String` 赋给新变量会转移所有权；原绑定不能再用来读它。
//!
//! ```compile_fail,E0382
//! let text = String::from("rust book");
//! let moved = text;
//! println!("{text}");
//! ```
//!
//! 如果只需要看内容，用 `&` 借用。`view` 没有接管释放字符串的责任。
//!
//! ```
//! let text = String::from("rust book");
//! let view: &str = &text;
//! assert_eq!(view, "rust book");
//! assert_eq!(text.len(), 9);
//! ```

use std::collections::HashMap;

/// 返回原文的切片，不分配新字符串；全是空白时没有首词。
///
/// ```
/// use ownership::first_word;
///
/// assert_eq!(first_word("  学习 Rust"), Some("学习"));
/// assert_eq!(first_word("\t\n"), None);
/// ```
///
/// ## 为什么不能先改后读？
///
/// `push_str` 需要独占访问，甚至可能重新分配缓冲区。修改后还打算使用旧切片，
/// 就会让共享借用与独占借用重叠。
///
/// ```compile_fail,E0502
/// use ownership::first_word;
///
/// let mut text = String::from("rust");
/// let first = first_word(&text);
/// text.push_str(" book");
/// assert_eq!(first, Some("rust"));
/// ```
///
/// 把最后一次读取移到修改之前，不必克隆，也不必等到整个作用域结束。
///
/// ```
/// use ownership::first_word;
///
/// let mut text = String::from("rust");
/// let first = first_word(&text);
/// assert_eq!(first, Some("rust"));
/// text.push_str(" book");
/// assert_eq!(text, "rust book");
/// ```
///
/// ## 切片的有效期
///
/// `first` 在外层，字符串却在内层的右花括号处释放。把变量移到外面并不能延长原文的寿命。
///
/// ```compile_fail,E0597
/// use ownership::first_word;
///
/// let first;
/// {
///     let text = String::from("rust book");
///     first = first_word(&text);
/// }
/// assert_eq!(first, Some("rust"));
/// ```
pub fn first_word(text: &str) -> Option<&str> {
    text.split_whitespace().next()
}

/// 按 Unicode 空白分词，保留大小写和标点。与 [`first_word`] 相反，键拥有自己的内容。
///
/// ```
/// use ownership::word_counts;
///
/// let counts = {
///     let text = String::from("rust book rust");
///     word_counts(&text)
/// };
/// assert_eq!(counts.get("rust"), Some(&2));
/// ```
pub fn word_counts(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        let count = counts.entry(word.to_owned()).or_insert(0);
        *count += 1;
    }
    counts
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

    #[test]
    fn splits_on_whitespace_not_punctuation_or_case() {
        assert!(word_counts(" \n\t").is_empty());
        let counts = word_counts("Rust\trust\u{3000}学习\n学习 Rust!");
        assert_eq!(counts.len(), 4);
        assert_eq!(counts.get("学习"), Some(&2));
        assert_eq!(counts.get("Rust"), Some(&1));
        assert_eq!(counts.get("rust"), Some(&1));
        assert_eq!(counts.get("Rust!"), Some(&1));
    }
}
