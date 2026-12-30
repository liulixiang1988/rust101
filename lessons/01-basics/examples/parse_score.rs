//! 为什么 `classify` 的 `None` 不够用了？命令行用户需要知道如何改正输入。
//!
//! 依次试 `cargo run --example parse_score -- 73`、把 `73` 换成 `-1` 或 `abc`。
//! 观察哪一种错误还保留了原来的数值。用 `cargo test --example parse_score` 验证。

use std::process::ExitCode;

#[derive(Debug, PartialEq)]
struct Score {
    points: i32,
}

#[derive(Debug, PartialEq)]
enum ScoreError {
    InvalidInteger,
    OutOfRange(i32),
}

fn parse_score(raw: &str) -> Result<Score, ScoreError> {
    // 先处理表示问题（能否读成整数），再处理业务规则（是否在百分制内）。
    let points = raw
        .trim()
        .parse::<i32>()
        .map_err(|_| ScoreError::InvalidInteger)?;
    if !(0..=100).contains(&points) {
        return Err(ScoreError::OutOfRange(points));
    }
    Ok(Score { points })
}

fn main() -> ExitCode {
    let Some(raw) = std::env::args().nth(1) else {
        eprintln!("用法：cargo run --example parse_score -- <分数>");
        return ExitCode::FAILURE;
    };
    match parse_score(&raw) {
        Ok(score) => {
            println!("有效分数：{}", score.points);
            return ExitCode::SUCCESS;
        }
        Err(ScoreError::InvalidInteger) => eprintln!("请输入 i32 范围内的整数"),
        Err(ScoreError::OutOfRange(n)) => eprintln!("{n} 不在 0 到 100 之间"),
    }
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_trimmed_scores_including_endpoints() {
        assert_eq!(parse_score(" 0 "), Ok(Score { points: 0 }));
        assert_eq!(parse_score("100"), Ok(Score { points: 100 }));
    }

    #[test]
    fn distinguishes_integer_errors_from_range_errors() {
        for raw in ["", "abc", "59.5", "2147483648"] {
            assert_eq!(parse_score(raw), Err(ScoreError::InvalidInteger));
        }
        for n in [-1, 101] {
            assert_eq!(parse_score(&n.to_string()), Err(ScoreError::OutOfRange(n)));
        }
    }
}
