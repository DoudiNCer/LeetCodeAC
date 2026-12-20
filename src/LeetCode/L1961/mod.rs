mod solution;
struct Solution;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case1() {
        let s: String = "iloveleetcode".to_string();
        let words: Vec<String> = vec![
            "i".to_string(),
            "love".to_string(),
            "leetcode".to_string(),
            "apples".to_string(),
        ];
        let result = Solution::is_prefix_string(s, words);

        assert_eq!(result, true);
    }
    #[test]
    fn case2() {
        let s: String = "iloveleetcode".to_string();
        let words: Vec<String> = vec![
            "apples".to_string(),
            "i".to_string(),
            "love".to_string(),
            "leetcode".to_string(),
        ];
        let result = Solution::is_prefix_string(s, words);

        assert_eq!(result, false);
    }
}
