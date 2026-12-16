use super::Solution;

/*
    给你一个整数数组 nums。

    你被允许 最多 将数组中的一个元素替换为任何其他整数值。

    返回在执行至多一次替换后，可以获得的 最长非递减子数组 的长度。

    子数组 是数组中的一段连续的元素序列。

    如果数组中的每个元素都大于或等于其前一个元素（如果存在），则称该数组为 非递减 的。

    提示:

    1 <= nums.length <= 10^5
    -10^9 <= nums[i] <= 10^9
*/

impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let (mut pre_cnt, mut suf_cnt) = (vec![1; n], vec![1; n]);
        let mut res = 1;
        for i in 1..n {
            if nums[i] >= nums[i - 1] {
                pre_cnt[i] = pre_cnt[i - 1] + 1;
                res = res.max(pre_cnt[i]);
            } else {
                pre_cnt[i] = 1;
            }
        }
        for i in (0..n - 1).rev() {
            if nums[i] <= nums[i + 1] {
                suf_cnt[i] = suf_cnt[i + 1] + 1;
                res = res.max(suf_cnt[i]);
            } else {
                suf_cnt[i] = 1;
            }
        }
        for i in 0..n {
            if i > 0 && i < n - 1 && nums[i - 1] <= nums[i + 1] {
                res = res.max(pre_cnt[i - 1] + suf_cnt[i + 1] + 1);
            }
            if i > 0 {
                res = res.max(pre_cnt[i - 1] + 1);
            }
            if i < n - 1 {
                res = res.max(suf_cnt[i + 1] + 1);
            }
        }
        res
    }
}
