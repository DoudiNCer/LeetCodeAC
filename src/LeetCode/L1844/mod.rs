mod solution;
struct Solution;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case1() {
        let s: String = "a1c1e1".to_string();
        let result = Solution::replace_digits(s);

        assert_eq!(result, "abcdef".to_string())
    }
    #[test]
    fn case2() {
        let s: String = "a1b2c3d4e".to_string();
        let result = Solution::replace_digits(s);

        assert_eq!(result, "abbdcfdhe".to_string())
    }
}
