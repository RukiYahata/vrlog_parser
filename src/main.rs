use plotters::prelude::full_palette::{BLUE, GREEN, PURPLE, RED};
use plotters::prelude::RGBColor;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

use csv::Writer;
// use serde::{Deserialize, Serialize};

mod csvutil;
mod features;
mod kinematics;
mod plot;
mod session;
mod struct_def;
mod summary;

use csvutil::*;
use features::*;
use kinematics::*;
use plot::*;
use session::*;
use struct_def::*;
use summary::*;

// p3 と p2 を avatars の list から探す
pub fn find_p(avatars: &Vec<AvatarFrame>, pid: &str) -> Option<AvatarFrame> {
    for a in avatars {
        if a.user_id == pid {
            return Some(a.clone());
        }
    }
    None
}

fn main() {
    // ファイルを開く
    let mut input_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    input_path.push("data");
    input_path.push("S01_20260106_180248.jsonl");
    // 時間刻み (Unity側で0.05frameで取得)
    let dt = 0.05;
    let file = File::open(&input_path).expect("jsonl open failed");
    let reader = BufReader::new(file);

    // 全てのフレームを読み込み
    let mut all_frames: Vec<Frame> = Vec::new();
    for (line_num, line) in reader.lines().enumerate() {
        if let Ok(json_line) = line {
            match serde_json::from_str::<Frame>(&json_line) {
                Ok(v) => all_frames.push(v),
                Err(e) => println!("JSONL パース失敗 line {}: {:?}", line_num, e),
            }
        }
    }
    // session.rsで「触れたタイミング」を検出
    let sessions = detect_sessions(&all_frames, dt);

    for s in sessions {
        println!("解析開始: {} (Frame {} to {})", s.label, s.start, s.end);
        // グラフ用TimeSeries
        let mut ts_p2_head_acc = TimeSeries::default();
        let mut ts_p3_head_acc = TimeSeries::default();

        let mut ts_p2_head_jerk = TimeSeries::default();
        let mut ts_p3_head_jerk = TimeSeries::default();

        let mut ts_p2_hand_acc = TimeSeries::default();
        let mut ts_p3_hand_acc = TimeSeries::default();

        let mut ts_p2_hand_jerk = TimeSeries::default();
        let mut ts_p3_hand_jerk = TimeSeries::default();

        // 距離（同一グラフ用）
        let mut ts_p2_hand_head_dist = TimeSeries::default();
        let mut ts_p3_hand_head_dist = TimeSeries::default();
        let mut ts_user_head_dist = TimeSeries::default();
        let mut ts_user_hand_dist = TimeSeries::default();

        // 相対ベクトル (P2 hand -> p3 head) =====
        let mut ts_p2_rel_x = TimeSeries::default();
        let mut ts_p2_rel_y = TimeSeries::default();
        let mut ts_p2_rel_z = TimeSeries::default();

        // 相対ベクトル (p3 hand -> P2 head) =====
        let mut ts_p3_rel_x = TimeSeries::default();
        let mut ts_p3_rel_y = TimeSeries::default();
        let mut ts_p3_rel_z = TimeSeries::default();

        // 要約初期化
        let mut summary = SessionSummary::new(dt);

        // csv初期化
        // let mut output_path: Option<String> = None;
        let mut writer: Option<Writer<File>> = None;

        //前状態保存変数
        let mut prev = PrevState::default();

        let mut avatar_pair = String::from("unknown");

        // セッションの開始フレームから終了フレームまでを処理
        for i in s.start..=s.end {
            let parsed = &all_frames[i];
            let line_num = i;

            let p3 = find_p(&parsed.avatars, "P3");
            let p2 = find_p(&parsed.avatars, "P2");

            if p3.is_none() || p2.is_none() {
                println!("P2 or P3 not found in line {}", line_num);
                continue;
            }
            let p2 = p2.unwrap();
            let p3 = p3.unwrap();

            // CSVと要約の初期化 (ファイル名にSessionラベルを付与)
            if writer.is_none() {
                avatar_pair = format!("{}_P2_{}_P3_{}", s.label, p2.avatar_type, p3.avatar_type);
                let path = format!("result_{}.csv", avatar_pair);
                let mut w = Writer::from_path(&path).unwrap();
                write_header(&mut w);
                writer = Some(w);
                // output_path = Some(path);

                summary.p3.role = p3.role.clone();
                summary.p3.avatar_type = p3.avatar_type.clone();
                summary.p3.view_mode = p3.view_mode.clone();
                summary.p2.role = p2.role.clone();
                summary.p2.avatar_type = p2.avatar_type.clone();
                summary.p2.view_mode = p2.view_mode.clone();
            }

            // グラフ描画用: セッション内での経過フレーム数
            let rel_frame = i - s.start;

            // 右手を代表として使用
            let p2_hand = &p2.right_hand;
            let p3_hand = &p3.right_hand;

            // 距離計算（頭）
            let d_p2hand_p3head = dist(p2_hand, &p3.head);
            let d_p3hand_p2head = dist(p3_hand, &p2.head);
            let d_user_head = dist(&p2.head, &p3.head);
            let d_user_hand = dist(p2_hand, p3_hand);

            // 相対ベクトル
            let rel_p2hand_p2head = relative_vec(p2_hand, &p2.head);
            let rel_p3hand_p3head = relative_vec(p3_hand, &p3.head);

            // 速度計算（頭）
            let p2_head_v = if let Some(prev) = &prev.p2_head {
                velocity(prev, &p2.head, dt)
            } else {
                0.0
            };

            let p3_head_v = if let Some(prev) = &prev.p3_head {
                velocity(prev, &p3.head, dt)
            } else {
                0.0
            };

            // 速度計算（手）
            let p2_hand_v = if let Some(prev) = &prev.p2_hand {
                velocity(prev, p2_hand, dt)
            } else {
                0.0
            };

            let p3_hand_v = if let Some(prev) = &prev.p3_hand {
                velocity(prev, p3_hand, dt)
            } else {
                0.0
            };

            // 加速度計算
            let p2_head_a = acceleration(prev.p2_head_v, p2_head_v, dt);
            let p3_head_a = acceleration(prev.p3_head_v, p3_head_v, dt);
            let p2_hand_a = acceleration(prev.p2_hand_v, p2_hand_v, dt);
            let p3_hand_a = acceleration(prev.p3_hand_v, p3_hand_v, dt);

            // jerk（加加速度）計算
            let p2_head_j = jerk(prev.p2_head_a, p2_head_a, dt);
            let p3_head_j = jerk(prev.p3_head_a, p3_head_a, dt);
            let p2_hand_j = jerk(prev.p2_hand_a, p2_hand_a, dt);
            let p3_hand_j = jerk(prev.p3_hand_a, p3_hand_a, dt);

            // 移動量の計算 (travel) ------要約-------
            let p2_travel = if let Some(prev_p) = &prev.p2_hand {
                dist(prev_p, p2_hand)
            } else {
                0.0
            };

            let p3_travel = if let Some(prev_p) = &prev.p3_hand {
                dist(prev_p, p3_hand)
            } else {
                0.0
            };

            // 要約の更新
            // セッション全体の総フレーム数を更新
            summary.total_frames += 1;

            // p3の要約更新：相手(P2)との距離、相手(P2)の頭と自身の手の距離、自身の速度、加速度、Jerk、移動量を渡す
            summary.p3.update(
                d_user_head,
                d_p3hand_p2head,
                p3_head_v,
                p3_head_a,
                p3_head_j,
                p3_hand_v,
                p3_hand_a,
                p3_hand_j,
                p3_travel,
            );

            // P2の要約更新：相手(p3)との距離、相手(p3)の頭と自身の手の距離、自身の速度、加速度、Jerk、移動量を渡す
            summary.p2.update(
                d_user_head,
                d_p2hand_p3head,
                p2_head_v,
                p2_head_a,
                p2_head_j,
                p2_hand_v,
                p2_hand_a,
                p2_hand_j,
                p2_travel,
            );

            // csv書き込み
            if let Some(w) = writer.as_mut() {
                write_row(
                    w,
                    CsvRow {
                        frame: line_num,
                        time: parsed.timestamp.clone(),
                        p2hand_p3head_dist: d_p2hand_p3head,
                        p3hand_p2head_dist: d_p3hand_p2head,
                        user_head_dist: d_user_head,
                        user_hand_dist: d_user_hand,
                        p2_head_vel: p2_head_v,
                        p2_head_acc: p2_head_a,
                        p2_head_jerk: p2_head_j,

                        p3_head_vel: p3_head_v,
                        p3_head_acc: p3_head_a,
                        p3_head_jerk: p3_head_j,

                        p2_hand_vel: p2_hand_v,
                        p2_hand_acc: p2_hand_a,
                        p2_hand_jerk: p2_hand_j,

                        p3_hand_vel: p3_hand_v,
                        p3_hand_acc: p3_hand_a,
                        p3_hand_jerk: p3_hand_j,
                        rel_p2hand_p2head_x: rel_p2hand_p2head.x,
                        rel_p2hand_p2head_y: rel_p2hand_p2head.y,
                        rel_p2hand_p2head_z: rel_p2hand_p2head.z,

                        rel_p3hand_p3head_x: rel_p3hand_p3head.x,
                        rel_p3hand_p3head_y: rel_p3hand_p3head.y,
                        rel_p3hand_p3head_z: rel_p3hand_p3head.z,
                    },
                )
            }

            // TimeSeriesへ保存
            ts_p2_head_acc.frames.push(rel_frame);
            ts_p2_head_acc.values.push(p2_head_a);

            ts_p3_head_acc.frames.push(rel_frame);
            ts_p3_head_acc.values.push(p3_head_a);

            ts_p2_head_jerk.frames.push(rel_frame);
            ts_p2_head_jerk.values.push(p2_head_j);

            ts_p3_head_jerk.frames.push(rel_frame);
            ts_p3_head_jerk.values.push(p3_head_j);

            ts_p2_hand_acc.frames.push(rel_frame);
            ts_p2_hand_acc.values.push(p2_hand_a);

            ts_p3_hand_acc.frames.push(rel_frame);
            ts_p3_hand_acc.values.push(p3_hand_a);

            ts_p2_hand_jerk.frames.push(rel_frame);
            ts_p2_hand_jerk.values.push(p2_hand_j);

            ts_p3_hand_jerk.frames.push(rel_frame);
            ts_p3_hand_jerk.values.push(p3_hand_j);

            // TimeSeriesへ保存(距離：同一グラフ）
            ts_p2_hand_head_dist.frames.push(rel_frame);
            ts_p2_hand_head_dist.values.push(d_p2hand_p3head);

            ts_p3_hand_head_dist.frames.push(rel_frame);
            ts_p3_hand_head_dist.values.push(d_p3hand_p2head);

            ts_user_head_dist.frames.push(rel_frame);
            ts_user_head_dist.values.push(d_user_head);

            ts_user_hand_dist.frames.push(rel_frame);
            ts_user_hand_dist.values.push(d_user_hand);

            // 相対ベクトル
            ts_p2_rel_x.frames.push(rel_frame);
            ts_p2_rel_x.values.push(rel_p2hand_p2head.x);
            ts_p2_rel_y.frames.push(rel_frame);
            ts_p2_rel_y.values.push(rel_p2hand_p2head.y);
            ts_p2_rel_z.frames.push(rel_frame);
            ts_p2_rel_z.values.push(rel_p2hand_p2head.z);

            ts_p3_rel_x.frames.push(rel_frame);
            ts_p3_rel_x.values.push(rel_p3hand_p3head.x);
            ts_p3_rel_y.frames.push(rel_frame);
            ts_p3_rel_y.values.push(rel_p3hand_p3head.y);
            ts_p3_rel_z.frames.push(rel_frame);
            ts_p3_rel_z.values.push(rel_p3hand_p3head.z);

            // 前フレーム情報を更新
            prev.p2_head = Some(p2.head.clone());
            prev.p3_head = Some(p3.head.clone());
            prev.p2_hand = Some(p2_hand.clone());
            prev.p3_hand = Some(p3_hand.clone());

            prev.p2_head_v = p2_head_v;
            prev.p3_head_v = p3_head_v;
            prev.p2_hand_v = p2_hand_v;
            prev.p3_hand_v = p3_hand_v;

            prev.p2_head_a = p2_head_a;
            prev.p3_head_a = p3_head_a;
            prev.p2_hand_a = p2_hand_a;
            prev.p3_hand_a = p3_hand_a;

            // 前フレーム情報を更新
            prev.p2_head = Some(p2.head.clone());
            prev.p3_head = Some(p3.head.clone());
            prev.p2_hand = Some(p2_hand.clone());
            prev.p3_hand = Some(p3_hand.clone());
            prev.p2_head_v = p2_head_v;
            prev.p3_head_v = p3_head_v;
            prev.p2_hand_v = p2_hand_v;
            prev.p3_hand_v = p3_hand_v;
            prev.p2_head_a = p2_head_a;
            prev.p3_head_a = p3_head_a;
            prev.p2_hand_a = p2_hand_a;
            prev.p3_hand_a = p3_hand_a;
        }
        // 要約出力
        let report = summary.generate_report();
        println!("{}", report);

        // 各セッション終了時の後処理
        if let Some(mut w) = writer {
            w.flush().unwrap();
        }
        println!("{} の解析完了", s.label);
        if let Some(path) = Some(s.label) {
            path.replace("result_", "").replace(".csv", "")
        } else {
            "unknown".to_string()
        };

        // セッションごとの要約保存

        summary
            .save(&format!("summary_{}.txt", avatar_pair))
            .expect("Save failed");

        // グラフ描画
        // 頭部：加速度
        if let Err(e) = draw_lines(
            &format!("head_acc_{}.png", avatar_pair),
            "Head Acceleration",
            "Frame",
            "Acceleration",
            vec![
                ("P2 Head", &ts_p2_head_acc, RED),
                ("p3 Head", &ts_p3_head_acc, BLUE),
            ],
        ) {
            eprintln!("plot error (distance): {:?}", e);
        }

        if let Err(e) = draw_lines(
            &format!("p2_head_acc_{}.png", avatar_pair),
            "P2 Head Acceleration",
            "Frame",
            "Acceleration",
            vec![("P2 Head", &ts_p2_head_acc, RED)],
        ) {
            eprintln!("plot error: {:?}", e);
        }

        if let Err(e) = draw_lines(
            &format!("p3_head_acc_{}.png", avatar_pair),
            "p3 Head Acceleration",
            "Frame",
            "Acceleration",
            vec![("p3 Head", &ts_p3_head_acc, BLUE)],
        ) {
            eprintln!("plot error: {:?}", e);
        }

        // 頭部：Jerk
        if let Err(e) = draw_lines(
            &format!("head_jerk_{}.png", avatar_pair),
            "Head Jerk",
            "Frame",
            "Jerk",
            vec![
                ("P2 Head", &ts_p2_head_jerk, RED),
                ("p3 Head", &ts_p3_head_jerk, BLUE),
            ],
        ) {
            eprintln!("plot error (distance): {:?}", e);
        }

        // 手：加速度
        if let Err(e) = draw_lines(
            &format!("hand_acc_{}.png", avatar_pair),
            "Hand Acceleration",
            "Frame",
            "Acceleration",
            vec![
                ("P2 Hand", &ts_p2_hand_acc, GREEN),
                ("p3 Hand", &ts_p3_hand_acc, PURPLE),
            ],
        ) {
            eprintln!("plot error (distance): {:?}", e);
        }

        // 手：Jerk
        if let Err(e) = draw_lines(
            &format!("hand_jerk_{}.png", avatar_pair),
            "Hand Jerk",
            "Frame",
            "Jerk",
            vec![
                ("P2 Hand", &ts_p2_hand_jerk, GREEN),
                ("p3 Hand", &ts_p3_hand_jerk, PURPLE),
            ],
        ) {
            eprintln!("plot error (distance): {:?}", e);
        }

        // 距離（同一グラフ）
        if let Err(e) = draw_lines(
            &format!("touch_distance_{}.png", avatar_pair),
            "Distances",
            "Frame",
            "Distance",
            vec![
                ("P2 hand - p3 head", &ts_p2_hand_head_dist, RED),
                ("p3 hand - P2 head", &ts_p3_hand_head_dist, BLUE),
                (
                    "P2 hand - p3 hand",
                    &ts_user_hand_dist,
                    RGBColor(128, 0, 128),
                ),
            ],
        ) {
            eprintln!("plot error (distance): {:?}", e);
        }

        // 相対ベクトル
        if let Err(e) = draw_lines(
            &format!("p2_relative_vec_{}.png", avatar_pair),
            "P2 Hand → Head Relative Vector",
            "Frame",
            "Relative Position",
            vec![
                ("X", &ts_p2_rel_x, RED),
                ("Y", &ts_p2_rel_y, GREEN),
                ("Z", &ts_p2_rel_z, BLUE),
            ],
        ) {
            eprintln!("plot error: {:?}", e);
        }

        if let Err(e) = draw_lines(
            &format!("p3_relative_vec_{}.png", avatar_pair),
            "p3 Hand → Head Relative Vector",
            "Frame",
            "Relative Position",
            vec![
                ("X", &ts_p3_rel_x, RED),
                ("Y", &ts_p3_rel_y, GREEN),
                ("Z", &ts_p3_rel_z, BLUE),
            ],
        ) {
            eprintln!("plot error: {:?}", e);
        }
    }
}
