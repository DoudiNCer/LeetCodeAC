mod solution;
struct Solution;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case1() {
        let nums: Vec<i32> = vec![1, 2, 3, 1, 2];
        let result = Solution::longest_subarray(nums);

        assert_eq!(result, 4);
    }
    #[test]
    fn case2() {
        let nums: Vec<i32> = vec![2, 2, 2, 2, 2];
        let result = Solution::longest_subarray(nums);

        assert_eq!(result, 5);
    }
    #[test]
    fn case3() {
        let nums: Vec<i32> = vec![4];
        let result = Solution::longest_subarray(nums);

        assert_eq!(result, 1);
    }
    #[test]
    fn case4() {
        let nums: Vec<i32> = vec![8, -8];
        let result = Solution::longest_subarray(nums);

        assert_eq!(result, 2);
    }
    #[test]
    fn case5() {
        let nums: Vec<i32> = vec![-3, 8, -7];
        let result = Solution::longest_subarray(nums);

        assert_eq!(result, 3);
    }
}
