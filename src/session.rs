use crate::kinematics::*;
use crate::struct_def::{AvatarFrame, Frame};

pub struct SessionRange {
    pub start: usize,
    pub end: usize,
    pub label: String,
}

// IDでアバタ探索
fn find_avatar(avatars: &Vec<AvatarFrame>, pid: &str) -> Option<AvatarFrame> {
    for a in avatars {
        if a.user_id == pid {
            return Some(a.clone());
        }
    }
    None
}

pub fn detect_sessions(frames: &Vec<Frame>, dt: f32) -> Vec<SessionRange> {
    let mut sessions = Vec::new();
    let mut current = 0;

    // 20秒に相当するフレーム数
    let frames_20s = (20.0 / dt) as usize;
    let total_len = frames.len();

    while current < frames.len() {
        // 1. 開始点の探索 (頭と手の最接近)
        // 頭と手の距離が0.3m以下（仮）になる場合を判定
        let mut start = None;

        for i in current..frames.len() {
            let p2 = find_avatar(&frames[i].avatars, "P2");
            let p3 = find_avatar(&frames[i].avatars, "P3");
            if let (Some(p2), Some(p3)) = (p2, p3) {
                let d_p2 = dist(&p2.right_hand, &p3.head); // P2がp3を撫でる
                let d_p3 = dist(&p3.right_hand, &p2.head); // p3がP2を撫でる

                if d_p2 < 0.3 || d_p3 < 0.3 {
                    // 0.3m以内を開始点として判定
                    start = Some(i);
                    break;
                }
            }
        }
        if let Some(s) = start {
            // 2. 終了点の探索
            // 手と手の最接近フレームを仮定 開始点以降で探索
            let mut touch_min = s;
            let mut min_hand_dist = f32::INFINITY;
            let search_limit = std::cmp::min(s + frames_20s, total_len);
            for i in s..search_limit {
                let p2 = find_avatar(&frames[i].avatars, "P2");
                let p3 = find_avatar(&frames[i].avatars, "P3");

                if let (Some(p2), Some(p3)) = (p2, p3) {
                    let hand_dist = dist(&p2.right_hand, &p3.right_hand);

                    if hand_dist < 0.3 {
                        min_hand_dist = hand_dist;
                        touch_min = i;
                    }
                }
            }

            // 「タッチ終了」か「開始から20秒」で終了
            let end_by_max = s + frames_20s;
            let mut end = std::cmp::min(touch_min, end_by_max);
            end = std::cmp::min(end, total_len - 1);

            // セッション保存
            sessions.push(SessionRange {
                start: s,
                end,
                label: format!("Session_{}", sessions.len() + 1),
            });

            // 次の探索位置を更新
            current = end + (0.1 / dt) as usize;
        } else {
            // 開始点が見つからなければ終了
            break;
        }
    }
    sessions
}
