use super::Solution;

/*
    给你一个字符串 s 和一个字符串数组 words ，请你判断 s 是否为 words 的 前缀字符串 。
    
    字符串 s 要成为 words 的 前缀字符串 ，需要满足：s 可以由 words 中的前 k（k 为 正数 ）个字符串按顺序相连得到，且 k 不超过 words.length 。
    
    如果 s 是 words 的 前缀字符串 ，返回 true ；否则，返回 false 。
    
    提示：
    
    1 <= words.length <= 100
    1 <= words[i].length <= 20
    1 <= s.length <= 1000
    words[i] 和 s 仅由小写英文字母组成
*/

impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let m = s.len().min(words.len());
        let mut target = String::new();
        for i in 0..m {
            target += &*words[i];
            if target == s {
                return true;
            }
        }
        false
    }
}