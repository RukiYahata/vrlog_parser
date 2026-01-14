use csv::Writer;

/// CSVのデータ構造
#[derive(Debug)]
pub struct CsvRow {
    pub frame: usize,
    pub time: String,

    pub p2hand_p3head_dist: f32,
    pub p3hand_p2head_dist: f32,
    pub user_head_dist: f32,
    pub user_hand_dist: f32,

    pub p2_head_vel: f32,
    pub p2_head_acc: f32,
    pub p2_head_jerk: f32,

    pub p3_head_vel: f32,
    pub p3_head_acc: f32,
    pub p3_head_jerk: f32,

    pub p2_hand_vel: f32,
    pub p2_hand_acc: f32,
    pub p2_hand_jerk: f32,

    pub p3_hand_vel: f32,
    pub p3_hand_acc: f32,
    pub p3_hand_jerk: f32,

    pub rel_p2hand_p2head_x: f32,
    pub rel_p2hand_p2head_y: f32,
    pub rel_p2hand_p2head_z: f32,

    pub rel_p3hand_p3head_x: f32,
    pub rel_p3hand_p3head_y: f32,
    pub rel_p3hand_p3head_z: f32,
}

pub fn write_header(writer: &mut Writer<std::fs::File>) {
    writer
        .write_record([
            "frame",
            "time",
            "p2hand_p3head_dist",
            "p3hand_p2head_dist",
            "user_head_dist",
            "user_hand_dist",
            "p2_head_vel",
            "p2_head_acc",
            "p2_head_jerk",
            "p3_head_vel",
            "p3_head_acc",
            "p3_head_jerk",
            "p2_hand_vel",
            "p2_hand_acc",
            "p2_hand_jerk",
            "p3_hand_vel",
            "p3_hand_acc",
            "p3_hand_jerk",
            "rel_p2hand_p2head_x",
            "rel_p2hand_p2head_y",
            "rel_p2hand_p2head_z",
            "rel_p3hand_p3head_x",
            "rel_p3hand_p3head_y",
            "rel_p3hand_p3head_z",
        ])
        .unwrap();
}

// CSV書き込み
pub fn write_row(writer: &mut Writer<std::fs::File>, row: CsvRow) {
    writer
        .write_record(&[
            row.frame.to_string(),
            row.time.to_string(),
            row.p2hand_p3head_dist.to_string(),
            row.p3hand_p2head_dist.to_string(),
            row.user_head_dist.to_string(),
            row.user_hand_dist.to_string(),
            row.p2_head_vel.to_string(),
            row.p2_head_acc.to_string(),
            row.p2_head_jerk.to_string(),
            row.p3_head_vel.to_string(),
            row.p3_head_acc.to_string(),
            row.p3_head_jerk.to_string(),
            row.p2_hand_vel.to_string(),
            row.p2_hand_acc.to_string(),
            row.p2_hand_jerk.to_string(),
            row.p3_hand_vel.to_string(),
            row.p3_hand_acc.to_string(),
            row.p3_hand_jerk.to_string(),
            row.rel_p2hand_p2head_x.to_string(),
            row.rel_p2hand_p2head_y.to_string(),
            row.rel_p2hand_p2head_z.to_string(),
            row.rel_p3hand_p3head_x.to_string(),
            row.rel_p3hand_p3head_y.to_string(),
            row.rel_p3hand_p3head_z.to_string(),
        ])
        .unwrap();
}
