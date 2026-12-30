//! 成绩分类：把“怎么判定”和“怎么展示”分开。
//!
//! 先运行 `cargo run`，再把 `scores` 改为 `[59, 60, 101]`。
//! `classify` 不打印、不读输入，因此 `cargo test` 可以直接验证它的返回值。

fn classify(score: u8) -> Option<&'static str> {
    if score > 100 {
        None
    } else if score >= 60 {
        Some("及格")
    } else {
        Some("不及格")
    }
}

fn main() {
    let scores: [u8; 3] = [42, 73, 100];
    for score in scores {
        let label = classify(score);
        println!("{score}: {label:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_boundary_scores() {
        assert_eq!(classify(0), Some("不及格"));
        assert_eq!(classify(59), Some("不及格"));
        assert_eq!(classify(60), Some("及格"));
        assert_eq!(classify(100), Some("及格"));
        assert_eq!(classify(101), None);
    }
}
