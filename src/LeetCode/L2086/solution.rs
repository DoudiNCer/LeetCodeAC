use super::Solution;

/*
    给你一个下标从 0 开始的字符串 hamsters ，其中 hamsters[i]  要么是：

    'H' 表示有一个仓鼠在下标 i ，或者
    '.' 表示下标 i 是空的。
    你将要在空的位置上添加一定数量的食物桶来喂养仓鼠。如果仓鼠的左边或右边至少有一个食物桶，就可以喂食它。更正式地说，如果你在位置 i - 1 或者 i + 1 放置一个食物桶，就可以喂养位置为 i 处的仓鼠。

    在 空的位置 放置食物桶以喂养所有仓鼠的前提下，请你返回需要的 最少 食物桶数。如果无解请返回 -1 。

    提示：

    1 <= hamsters.length <= 10^5
    hamsters[i] 要么是 'H' ，要么是 '.' 。
*/

impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        let hamsters = hamsters.into_bytes();
        let n = hamsters.len();
        let mut res = 0;
        let mut last_cat = -1;
        for i in 0..n {
            if hamsters[i] == b'.' {
                continue;
            }
            if i > 0 && i as i32 == last_cat + 1 {
                // reuse available food (i - 1)
                continue;
            }
            if i + 1 < n && hamsters[i + 1] == b'.' {
                // the next location is available
                res += 1;
                last_cat = (i + 1) as i32;
                continue;
            }
            if i > 0 && hamsters[i - 1] == b'.' {
                // the past location is available
                res += 1;
                last_cat = (i - 1) as i32;
                continue;
            }
            return -1;
        }
        res
    }
}
