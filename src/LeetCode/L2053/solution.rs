use super::Solution;

/*
    独一无二的字符串 指的是在一个数组中只出现过 一次 的字符串。

    给你一个字符串数组 arr 和一个整数 k ，请你返回 arr 中第 k 个 独一无二的字符串 。如果 少于 k 个独一无二的字符串，那么返回 空字符串 "" 。

    注意，按照字符串在原数组中的 顺序 找到第 k 个独一无二字符串。

    提示：

    1 <= k <= arr.length <= 1000
    1 <= arr[i].length <= 5
    arr[i] 只包含小写英文字母。
*/

use std::collections::HashMap;

impl Solution {
    pub fn kth_distinct(arr: Vec<String>, k: i32) -> String {
        let mut cnts: HashMap<String, i32> = HashMap::new();
        let n = arr.len();
        for i in 0..n {
            cnts.entry(arr[i].clone())
                .and_modify(|mut e| *e += 1)
                .or_insert(1);
        }
        let mut k = k;
        for s in arr {
            if let Some(cnt) = cnts.get(&s) {
                if *cnt == 1 {
                    k -= 1;
                    if k == 0 {
                        return s
                    }
                }
            }
        }
        String::new()
    }
}
