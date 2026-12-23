use super::Solution;
/*
    字符串的 引力 定义为：字符串中 不同 字符的数量。
    
    例如，"abbca" 的引力为 3 ，因为其中有 3 个不同字符 'a'、'b' 和 'c' 。
    给你一个字符串 s ，返回 其所有子字符串的总引力 。
    
    子字符串 定义为：字符串中的一个连续字符序列。
    
    提示：
    
    1 <= s.length <= 10^5
    s 由小写英文字母组成
*/

impl Solution {
    pub fn appeal_sum(s: String) -> i64 {
        let s = s.as_bytes();
        let n = s.len();
        let mut last_idx = vec![0;26];
        let mut res = 0i64;
        for i in 0..n {
            last_idx[(s[i] - b'a') as usize] = i + 1;
            for c in 0..26 {
                res += last_idx[c] as i64;
            }
        }
        res
    }
}