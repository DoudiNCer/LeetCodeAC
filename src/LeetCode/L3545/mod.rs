mod solution;
struct Solution;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case1() {
        let s: String = "abc".to_string();
        let k: i32 = 2;
        let result = Solution::min_deletion(s, k);

        assert_eq!(result, 1);
    }
    #[test]
    fn case2() {
        let s: String = "aabb".to_string();
        let k: i32 = 2;
        let result = Solution::min_deletion(s, k);

        assert_eq!(result, 0);
    }
    #[test]
    fn case3() {
        let s: String = "yyyzz".to_string();
        let k: i32 = 1;
        let result = Solution::min_deletion(s, k);

        assert_eq!(result, 2);
    }
}
