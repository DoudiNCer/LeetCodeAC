mod solution;
struct Solution;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case1() {
        let bulbs = vec![10, 30, 20, 10];
        let result = Solution::toggle_light_bulbs(bulbs);
        let target = vec![20, 30];

        assert_eq!(result, target);
    }
    #[test]
    fn case2() {
        let bulbs = vec![100, 100];
        let result = Solution::toggle_light_bulbs(bulbs);
        let target = vec![];

        assert_eq!(result, target);
    }
}
