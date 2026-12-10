use super::Solution;
/*
    给你一个下标从 0 开始的数组 nums ，它包含 n 个 互不相同 的正整数。请你对这个数组执行 m 个操作，在第 i 个操作中，你需要将数字 operations[i][0] 替换成 operations[i][1] 。

    题目保证在第 i 个操作中：

    operations[i][0] 在 nums 中存在。
    operations[i][1] 在 nums 中不存在。
    请你返回执行完所有操作后的数组。

    提示：

    n == nums.length
    m == operations.length
    1 <= n, m <= 10^5
    nums 中所有数字 互不相同 。
    operations[i].length == 2
    1 <= nums[i], operations[i][0], operations[i][1] <= 10^6
    在执行第 i 个操作时，operations[i][0] 在 nums 中存在。
    在执行第 i 个操作时，operations[i][1] 在 nums 中不存在。
*/

impl Solution {
    pub fn array_change(nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let n = nums.len();
        let mut kv_map = std::collections::HashMap::with_capacity(n);
        for i in 0..n {
            kv_map.insert(nums[i], i);
        }
        for op in operations {
            let i = kv_map.get(&op[0]).unwrap();
            kv_map.insert(op[1], *i);
            kv_map.remove(&op[0]);
        }
        let mut res = vec![0; n];
        for (num, i) in kv_map {
            res[i] = num;
        }
        res
    }
}
