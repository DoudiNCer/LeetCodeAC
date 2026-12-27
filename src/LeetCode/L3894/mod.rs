mod solution;
struct Solution;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case1() {
        let timer: i32 = 60;
        let result = Solution::traffic_signal(timer);

        assert_eq!(result, "Red".to_string());
    }
    #[test]
    fn case2() {
        let timer: i32 = 5;
        let result = Solution::traffic_signal(timer);

        assert_eq!(result, "Invalid".to_string());
    }
}
