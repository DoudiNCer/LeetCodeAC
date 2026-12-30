mod solution;
struct Solution;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case1() {
        let arr: Vec<String> = vec![
            "d".to_string(),
            "b".to_string(),
            "c".to_string(),
            "b".to_string(),
            "c".to_string(),
            "a".to_string(),
        ];
        let k: i32 = 2;
        let result = Solution::kth_distinct(arr, k);

        assert_eq!(result, "a".to_string());
    }
    #[test]
    fn case2() {
        let arr: Vec<String> = vec!["aaa".to_string(), "aa".to_string(), "a".to_string()];
        let k: i32 = 1;
        let result = Solution::kth_distinct(arr, k);

        assert_eq!(result, "aaa".to_string());
    }
    #[test]
    fn case3() {
        let arr: Vec<String> = vec!["a".to_string(), "b".to_string(), "a".to_string()];
        let k: i32 = 3;
        let result = Solution::kth_distinct(arr, k);

        assert_eq!(result, "".to_string());
    }
}
