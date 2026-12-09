#[cfg(test)]
mod tests {
    #[test]
    fn vietnamese_utf8_roundtrip() {
        let bytes = "Tiếng Việt e\u{0301}".as_bytes();
        let decoded = std::str::from_utf8(bytes).expect("valid UTF-8");
        assert_eq!(decoded.as_bytes(), bytes);
    }

    #[test]
    #[ignore = "intentional negative control"]
    fn negative_control() {
        panic!("S00_EXPECTED_FAILURE");
    }
}

fn main() {
    println!("AWS_SMOKE_OK");
}
