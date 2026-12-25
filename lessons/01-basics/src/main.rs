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
    for score in [42, 73, 100] {
        println!("{score}: {:?}", classify(score));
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
