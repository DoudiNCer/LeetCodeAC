use super::Solution;

/*
    给你一个整数 timer，表示交通信号灯上的剩余时间（以秒为单位）。
    
    信号灯遵循以下规则：
    
    如果 timer == 0，信号灯为 "Green"
    如果 timer == 30，信号灯为 "Orange"
    如果 30 < timer <= 90，信号灯为 "Red"
    返回信号灯的当前状态。如果均不满足上述条件，返回 "Invalid"。
    
    提示：
    
    0 <= timer <= 1000
*/

impl Solution {
    pub fn traffic_signal(timer: i32) -> String {
        if timer == 0 {
            "Green".to_string()
        } else if timer == 30 {
            "Orange".to_string()
        } else if (30 < timer) && (timer <= 90) {
            "Red".to_string()
        } else {
            "Invalid".to_string()
        }
    }
}
