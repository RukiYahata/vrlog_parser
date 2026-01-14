/*
    要約
    実行後にユーザーごとに以下を表示
    ・アバタの外見
    ・視点位置
    ・速度・加速度・加加速度（手）
    ・最小・平均接近距離（頭と頭の距離）
    ・最小・平均接触距離（手と頭の距離）
    ・接触時間
    ・手の移動量
    ・手の反射らしい閾値を超えた加加速度の回数
*/

use std::fs::File;
use std::io::Write;

/// ユーザごとの移動量要約
#[derive(Default)]
pub struct UserSummary {
    pub role: String,
    pub avatar_type: String,
    pub view_mode: String,
    pub max_head_vel: f32,
    pub max_head_acc: f32,
    pub max_head_jerk: f32,
    pub max_hand_vel: f32,
    pub max_hand_acc: f32,
    pub max_hand_jerk: f32,
    pub total_hand_travel: f32,
    pub min_dist_to_other_user: f32,
    pub sum_dist_to_other_user: f32,
    pub min_touch_dist_to_target_head: f32,
    pub sum_touch_dist_to_target_head: f32,
    pub near_interaction_frames: usize,
    pub reflex_count: usize, // 急な動きをカウント
}

impl UserSummary {
    pub fn new() -> Self {
        Self {
            role: "unknown".to_string(),
            avatar_type: "unknown".to_string(),
            view_mode: "unknown".to_string(),
            min_touch_dist_to_target_head: f32::INFINITY,
            ..Default::default()
        }
    }

    pub fn update(
        &mut self,
        user_dist: f32,
        touch_dist: f32,
        head_vel: f32,
        head_acc: f32,
        head_jerk: f32,
        hand_vel: f32,
        hand_acc: f32,
        hand_jerk: f32,
        travel: f32,
    ) {
        if head_vel > self.max_head_vel {
            self.max_head_vel = head_vel;
        }
        if head_acc > self.max_head_acc {
            self.max_head_acc = head_acc;
        }
        if head_jerk > self.max_head_jerk {
            self.max_head_jerk = head_jerk;
        }
        if hand_vel > self.max_hand_vel {
            self.max_hand_vel = hand_vel;
        }
        if hand_acc > self.max_hand_acc {
            self.max_hand_acc = hand_acc;
        }
        if hand_jerk > self.max_hand_jerk {
            self.max_hand_jerk = hand_jerk;
        }

        self.total_hand_travel += travel;

        self.sum_dist_to_other_user += user_dist;
        if user_dist < self.min_dist_to_other_user {
            self.min_dist_to_other_user = user_dist;
        }

        self.sum_touch_dist_to_target_head += touch_dist;
        if touch_dist < self.min_touch_dist_to_target_head {
            self.min_touch_dist_to_target_head = touch_dist;
        }

        if touch_dist < 0.3 {
            // 30cm以内
            self.near_interaction_frames += 1;
        }

        // 身体反射と思われる急な動きの検知 ((仮) 500 m/s^3以上)
        if head_jerk.abs() > 500.0 {
            self.reflex_count += 1;
        }
    }
}

pub struct SessionSummary {
    pub dt: f32,
    pub total_frames: usize,
    pub p3: UserSummary,
    pub p2: UserSummary,
}

impl SessionSummary {
    pub fn new(dt: f32) -> Self {
        Self {
            dt,
            total_frames: 0,
            p3: UserSummary::new(),
            p2: UserSummary::new(),
        }
    }

    pub fn generate_report(&self) -> String {
        let duration = self.total_frames as f32 * self.dt;
        let mut report = format!("=== Detailed Analysis Report ===\n");
        report.push_str(&format!(
            "Total Duration: {:.2} sec ({} frames)\n\n",
            duration, self.total_frames
        ));

        for (name, summary) in [("p3", &self.p3), ("P2", &self.p2)] {
            let avg_user_dist = if self.total_frames > 0 {
                summary.sum_dist_to_other_user / self.total_frames as f32
            } else {
                0.0
            };

            let avg_touch_dist = if self.total_frames > 0 {
                summary.sum_touch_dist_to_target_head / self.total_frames as f32
            } else {
                0.0
            };
            report.push_str(&format!("--- summary for {} ({})---\n", name, summary.role));
            report.push_str(&format!("  Avatar: {}\n", summary.avatar_type));
            report.push_str(&format!("  ViewMode: {}\n", summary.view_mode));

            // 速度・加速度・加加速度
            report.push_str(&format!(
                "  Head: Peak Vel/Acc/Jerk: {:.4} / {:.4} / {:.4}\n",
                summary.max_head_vel, summary.max_head_acc, summary.max_head_jerk
            ));
            report.push_str(&format!(
                "  Hand: Peak Vel/Acc/Jerk: {:.4} / {:.4} / {:.4}\n",
                summary.max_hand_vel, summary.max_hand_acc, summary.max_hand_jerk
            ));
            // 他ユーザとの距離（頭基準）
            report.push_str(&format!(
                "  Min/Avg Distance from the other users: {:.4} / {:.4} m\n",
                summary.min_dist_to_other_user, avg_user_dist
            ));
            // 他ユーザの頭と自身の手の距離（接触の確認用）
            report.push_str(&format!(
                "  Min/Avg Touch Distance between the others head - one's hand: {:.4} / {:.4} m\n",
                summary.min_touch_dist_to_target_head, avg_touch_dist
            ));
            // 頭と手の接触時間
            report.push_str(&format!(
                "  Near-Interaction Time (<30cm): {:.2} sec\n",
                summary.near_interaction_frames as f32 * self.dt
            ));
            // 手の総移動量：どれくらい反応していたか測るため
            report.push_str(&format!(
                "  Hand Travel Distance: {:.4} m\n",
                summary.total_hand_travel
            ));
            // 身体反射と思われる動きの総数 (仮)jerk.abs() > 500.0 (m/s^3)
            report.push_str(&format!(
                "  Reflex-like Movements Detected: {}\n\n",
                summary.reflex_count
            ));
        }
        report.push_str("====================================");
        report
    }

    pub fn save(&self, path: &str) -> std::io::Result<()> {
        let mut f = File::create(path)?;
        f.write_all(self.generate_report().as_bytes())?;
        Ok(())
    }
}
