use super::Solution;
/*
    给你一个下标从 0 开始长度为 n 的整数数组 nums 。

    下标 i 处的 平均差 指的是 nums 中 前 i + 1 个元素平均值和 后 n - i - 1 个元素平均值的 绝对差 。两个平均值都需要 向下取整 到最近的整数。

    请你返回产生 最小平均差 的下标。如果有多个下标最小平均差相等，请你返回 最小 的一个下标。

    注意：

    两个数的 绝对差 是两者差的绝对值。
    n 个元素的平均值是 n 个元素之 和 除以（整数除法） n 。
    0 个元素的平均值视为 0 。

    提示：

    1 <= nums.length <= 10^5
    0 <= nums[i] <= 10^5
*/

impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        if n == 1 {
            return 0;
        }
        let mut suf_sum = 0i64;
        for i in 1..n {
            suf_sum += nums[i] as i64;
        }
        let (mut min_avg, mut min_idx) = (0i64, 0usize);
        let mut pre_sum = nums[0] as i64;
        min_avg = (pre_sum - suf_sum / (n - 1) as i64).abs();
        for i in 1..n {
            pre_sum += nums[i] as i64;
            suf_sum -= nums[i] as i64;
            let mut avg = 0;
            if i < n - 1 {
                avg = (pre_sum / (i + 1) as i64 - suf_sum / (n - i - 1) as i64).abs()
            } else { 
                avg = pre_sum / (i + 1) as i64;
            }
            if avg < min_avg {
                min_avg = avg;
                min_idx = i;
            }
        }
        min_idx as i32
    }
}
