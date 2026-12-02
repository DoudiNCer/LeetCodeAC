use super::Solution;

/*
    给你一个字符串 s，以及该字符串中的一些「索引对」数组 pairs，其中 pairs[i] = [a, b] 表示字符串中的两个索引（编号从 0 开始）。

    你可以 任意多次交换 在 pairs 中任意一对索引处的字符。

    返回在经过若干次交换后，s 可以变成的按字典序最小的字符串。

    提示：

    1 <= s.length <= 10^5
    0 <= pairs.length <= 10^5
    0 <= pairs[i][0], pairs[i][1] < s.length
    s 中只含有小写英文字母
*/

use std::collections::{HashMap, HashSet};
struct UnionFindSet {
    root_arr: Vec<i32>,
}

impl UnionFindSet {
    fn new(n: i32) -> UnionFindSet {
        UnionFindSet {
            root_arr: (0..n).collect(),
        }
    }

    fn find(&mut self, num: i32) -> i32 {
        let p = self.root_arr[num as usize];
        if p == num {
            return p;
        }
        let pp = self.find(p);
        if p != pp {
            self.root_arr[num as usize] = pp
        }
        pp
    }

    fn union(&mut self, a: i32, b: i32) {
        let (pa, pb) = (self.find(a), self.find(b));
        if pa != pb {
            self.root_arr[pa as usize] = pb
        }
    }
}

impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        let mut sbs = s.into_bytes();
        let n = sbs.len();
        let mut ufs = UnionFindSet::new(n as i32);
        let m = pairs.len();
        for i in 0..m {
            ufs.union(pairs[i][0], pairs[i][1]);
        }
        let mut root_map: HashMap<i32, HashSet<i32>> = HashMap::new();
        for i in 0..m {
            let root = ufs.find(pairs[i][0]);
            root_map
                .entry(root)
                .and_modify(|s| {
                    s.insert(pairs[i][0]);
                    s.insert(pairs[i][1]);
                })
                .or_insert(|| -> HashSet<i32> {
                    let mut hs = HashSet::with_capacity(2);
                    hs.insert(pairs[i][0]);
                    hs.insert(pairs[i][1]);
                    hs
                }());
        }
        for hs in root_map.values() {
            let sn = hs.len();
            let mut keys: Vec<usize> = hs.iter().map(|x| *x as usize).collect();
            keys.sort();
            let mut values: Vec<u8> = Vec::with_capacity(sn);
            for i in 0..sn {
                values.push(sbs[keys[i]]);
            }
            values.sort();
            for (i, k) in keys.iter().enumerate() {
                sbs[*k] = values[i];
            }
        }

        String::from_utf8(sbs).unwrap()
    }
}
