use super::Solution;

/*
    给你一个字符串 s（由小写英文字母组成）和一个整数 k。

    你的任务是删除字符串中的一些字符（可以不删除任何字符），使得结果字符串中的 不同字符数量 最多为 k。

    返回为达到上述目标所需删除的 最小 字符数量。

    提示：

    1 <= s.length <= 16
    1 <= k <= 16
    s 仅由小写英文字母组成。
*/

impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let s = s.into_bytes();
        let n = s.len();
        let mut cnts = vec![0; 26];
        let mut cnt = 0;
        for i in 0..n {
            if cnts[(s[i] - b'a') as usize] == 0 {
                cnt += 1;
            }
            cnts[(s[i] - b'a') as usize] += 1;
        }
        cnt -= k;
        if cnt <= 0 {
            return 0;
        }
        cnts.sort();
        let mut res = 0;
        for c in cnts {
            if c == 0 {
                continue;
            }
            cnt -= 1;
            res += c;
            if cnt == 0 {
                break;
            }
        }
        res
    }
}
