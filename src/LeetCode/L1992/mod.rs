mod solution;
struct Solution;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case1() {
        let land: Vec<Vec<i32>> = vec![vec![1, 0, 0], vec![0, 1, 1], vec![0, 1, 1]];
        let result = Solution::find_farmland(land);

        assert_eq!(result, vec![vec![0, 0, 0, 0], vec![1, 1, 2, 2]]);
    }
    #[test]
    fn case2() {
        let land: Vec<Vec<i32>> = vec![vec![1, 1], vec![1, 1]];
        let result = Solution::find_farmland(land);

        assert_eq!(result, vec![vec![0, 0, 1, 1]]);
    }
    #[test]
    fn case3() {
        let land: Vec<Vec<i32>> = vec![vec![0]];
        let result = Solution::find_farmland(land);

        assert_eq!(result, Vec::<Vec<i32>>::new());
    }
}
