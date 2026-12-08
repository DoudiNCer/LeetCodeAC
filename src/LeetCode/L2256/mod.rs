mod solution;

struct Solution;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case1() {
        let nums: Vec<i32> = vec![2, 5, 3, 9, 5, 3];
        let result = Solution::minimum_average_difference(nums);

        assert_eq!(result, 3)
    }
    #[test]
    fn case2() {
        let nums: Vec<i32> = vec![0];
        let result = Solution::minimum_average_difference(nums);

        assert_eq!(result, 0)
    }
    #[test]
    fn case3() {
        let nums: Vec<i32> = vec![1, 1, 1, 1, 1];
        let result = Solution::minimum_average_difference(nums);

        assert_eq!(result, 0)
    }
    #[test]
    fn case4() {
        let nums: Vec<i32> = vec![0, 1, 0, 1, 0, 1];
        let result = Solution::minimum_average_difference(nums);

        assert_eq!(result, 0)
    }
}
