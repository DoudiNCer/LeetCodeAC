mod solution;
struct Solution;
#[cfg(test)]
mod tests {
    use std::num::FpCategory::Nan;
    use super::*;
    #[test]
    fn case1() {
        let nums: Vec<i32> = vec![1, 2, 3];
        let result = Solution::sub_array_ranges(nums);

        assert_eq!(result, 4)
    }
    #[test]
    fn case2() {
        let nums: Vec<i32> = vec![1, 3, 3];
        let result = Solution::sub_array_ranges(nums);

        assert_eq!(result, 4)
    }
    #[test]
    fn case3() {
        let nums: Vec<i32> = vec![4, -2, -3, 4, 1];
        let result = Solution::sub_array_ranges(nums);

        assert_eq!(result, 59)
    }
}
