use super::Solution;

/*
    给你一个整数数组 nums 。nums 中，子数组的 范围 是子数组中最大元素和最小元素的差值。

    返回 nums 中 所有 子数组范围的 和 。

    子数组是数组中一个连续 非空 的元素序列。

    提示：

    1 <= nums.length <= 1000
    -10^9 <= nums[i] <= 10^9

    进阶：你可以设计一种时间复杂度为 O(n) 的解决方案吗？
*/

impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let n = nums.len();
        let mut res = 0i64;
        for i in 0..n {
            let (mut mi, mut mx) = (nums[i], nums[i]);
            for j in i..n {
                mi = mi.min(nums[j]);
                mx = mx.max(nums[j]);
                res += (mx as i64 - mi as i64);
            }
        }
        res
    }
}
