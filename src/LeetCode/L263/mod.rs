mod solution;
struct Solution;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case1() {
        let n = 6;
        let result = Solution::is_ugly(n);

        assert_eq!(result, true);
    }
    #[test]
    fn case2() {
        let n = 1;
        let result = Solution::is_ugly(n);

        assert_eq!(result, true);
    }
    #[test]
    fn case3() {
        let n = 14;
        let result = Solution::is_ugly(n);

        assert_eq!(result, false);
    }
}
