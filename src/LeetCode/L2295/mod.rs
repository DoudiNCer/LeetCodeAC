mod solution;

struct Solution;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case1() {
        let nums: Vec<i32> = vec![1, 2, 4, 6];
        let operations: Vec<Vec<i32>> = vec![vec![1, 3], vec![4, 7], vec![6, 1]];
        let result = Solution::array_change(nums, operations);
        let target = vec![3, 2, 7, 1];

        assert_eq!(result, target)
    }
    #[test]
    fn case2() {
        let nums: Vec<i32> = vec![1, 2];
        let operations: Vec<Vec<i32>> = vec![vec![1, 3], vec![2, 1], vec![3, 2]];
        let result = Solution::array_change(nums, operations);
        let target = vec![2, 1];

        assert_eq!(result, target)
    }
}
