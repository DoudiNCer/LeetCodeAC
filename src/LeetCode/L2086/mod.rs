mod solution;
struct Solution;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case1() {
        let hamsters = String::from("H..H");
        let result = Solution::minimum_buckets(hamsters);

        assert_eq!(result, 2)
    }
    #[test]
    fn case2() {
        let hamsters = String::from(".H.H.");
        let result = Solution::minimum_buckets(hamsters);

        assert_eq!(result, 1)
    }
    #[test]
    fn case3() {
        let hamsters = String::from(".HHH.");
        let result = Solution::minimum_buckets(hamsters);

        assert_eq!(result, -1)
    }
    #[test]
    fn case4() {
        let hamsters = String::from("H");
        let result = Solution::minimum_buckets(hamsters);

        assert_eq!(result, -1)
    }
    #[test]
    fn case5() {
        let hamsters = String::from(".HH.H.H.H..");
        let result = Solution::minimum_buckets(hamsters);

        assert_eq!(result, 3)
    }
}
