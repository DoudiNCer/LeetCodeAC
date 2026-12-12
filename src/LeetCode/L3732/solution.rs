use super::Solution;

/*
    给你一个整数数组 nums。

    你 必须 将数组中的 恰好一个 元素替换为范围 [-105, 105]（包含边界）内的 任意 整数。

    在进行这一替换操作后，请确定从修改后的数组中选择 任意三个互不相同的下标 对应的元素所能得到的 最大乘积 。

    返回一个整数，表示可以达到的 最大乘积 。

    提示：

    3 <= nums.length <= 10^5
    -10^5 <= nums[i] <= 10^5
*/

impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let n = nums.len();
        let (mut n0, mut n1) = (nums[0].abs(), nums[1].abs());
        if n0 < n1 {
            (n0, n1) = (n1, n0);
        }
        for i in 2..n {
            let na = nums[i].abs();
            if na >= n0 {
                (n0, n1) = (na, n0);
            } else if na > n1 {
                n1 = na;
            }
        }
        let mut res = 100_000;
        res *= n0 as i64;
        res *= n1 as i64;
        res
    }
}
