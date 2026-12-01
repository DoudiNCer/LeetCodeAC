use super::Solution;

/*
    丑数 就是只包含质因数 2、3 和 5 的 正 整数。

    给你一个整数 n ，请你判断 n 是否为 丑数 。如果是，返回 true ；否则，返回 false 。


    提示：

    -2^31 <= n <= 2^31 - 1
*/

impl Solution {
    pub fn is_ugly(n: i32) -> bool {
        if n <= 0 {
            return false;
        }
        let mut n = n;
        for p in [2, 3, 5] {
            while n % p == 0 {
                n /= p;
            }
        }
        n == 1
    }
}
