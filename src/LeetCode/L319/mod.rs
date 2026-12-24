mod solution;
struct Solution;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case1() {
        let n: i32 = 3;
        let result = Solution::bulb_switch(n);

        assert_eq!(result, 1);
    }
    #[test]
    fn case2() {
        let n: i32 = 0;
        let result = Solution::bulb_switch(n);

        assert_eq!(result, 0);
    }
    #[test]
    fn case3() {
        let n: i32 = 1;
        let result = Solution::bulb_switch(n);

        assert_eq!(result, 1);
    }
    #[test]
    fn case4() {
        let n: i32 = 99999999;
        let result = Solution::bulb_switch(n);

        assert_eq!(result, 9999);
    }
}
