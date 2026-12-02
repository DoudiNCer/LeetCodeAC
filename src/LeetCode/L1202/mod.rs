mod solution;
struct Solution;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case1() {
        let s = String::from("dcab");
        let pairs = vec![vec![0, 3], vec![1, 2]];
        let result = Solution::smallest_string_with_swaps(s, pairs);
        let result = String::from("bacd");

        assert_eq!(result, result);
    }
    #[test]
    fn case2() {
        let s = String::from("dcab");
        let pairs = vec![vec![0, 3], vec![1, 2], vec![0, 2]];
        let result = Solution::smallest_string_with_swaps(s, pairs);
        let result = String::from("abcd");

        assert_eq!(result, result);
    }
    #[test]
    fn case3() {
        let s = String::from("cba");
        let pairs = vec![vec![0, 1], vec![1, 2]];
        let result = Solution::smallest_string_with_swaps(s, pairs);
        let result = String::from("abc");

        assert_eq!(result, result);
    }
}
