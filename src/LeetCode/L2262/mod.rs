mod solution;
struct Solution;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case1() {
        let s: String = "abbca".to_string();
        let result = Solution::appeal_sum(s);

        assert_eq!(result, 28)
    }
    #[test]
    fn case2() {
        let s: String = "code".to_string();
        let result = Solution::appeal_sum(s);

        assert_eq!(result, 20)
    }
}
