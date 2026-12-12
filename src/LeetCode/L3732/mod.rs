mod solution;
struct Solution;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case1() {
        let nums: Vec<i32> = vec![-5, 7, 0];
        let result = Solution::max_product(nums);

        assert_eq!(result, 3500000)
    }
    #[test]
    fn case2() {
        let nums: Vec<i32> = vec![-4, -2, -1, -3];
        let result = Solution::max_product(nums);

        assert_eq!(result, 1200000)
    }
    #[test]
    fn case3() {
        let nums: Vec<i32> = vec![0, 10, 0];
        let result = Solution::max_product(nums);

        assert_eq!(result, 0)
    }
}
