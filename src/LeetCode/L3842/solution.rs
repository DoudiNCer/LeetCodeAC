use super::Solution;

/*
    给你一个整数数组 bulbs，其中每个元素的取值范围为 1 到 100。

    有 100 个电灯泡，按从 1 到 100 编号，初始时所有灯泡均为关闭状态。

    对于数组 bulbs 中的每一个元素 bulbs[i]，执行以下操作：

    如果第 bulbs[i] 个灯泡当前是关闭状态，将其打开。
    如果第 bulbs[i] 个灯泡当前是打开状态，将其关闭。
    返回一个整数列表，表示最终处于打开状态的灯泡编号，按升序排列。如果没有灯泡是打开的，返回一个空列表。

    提示：

    1 <= bulbs.length <= 100
    1 <= bulbs[i] <= 100
*/

impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut open: Vec<bool> = vec![false; 1000];
        let mut res = Vec::new();
        for b in bulbs {
            open[(b - 1) as usize] = !open[(b - 1) as usize];
        }
        for (i, o) in open.iter().enumerate() {
            if *o {
                res.push((i + 1) as i32)
            }
        }
        res
    }
}
