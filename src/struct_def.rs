use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvatarFrame {
    pub user_id: String,
    pub role: String,
    pub avatar_type: String,
    pub view_mode: String,
    pub head: Vec3,
    pub left_hand: Vec3,
    pub right_hand: Vec3,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Frame {
    pub timestamp: String,
    pub session: String,
    pub avatars: Vec<AvatarFrame>,
}

// 前状態保存
#[derive(Default)]
pub struct PrevState {
    pub p2_head: Option<Vec3>,
    pub p3_head: Option<Vec3>,
    pub p2_hand: Option<Vec3>,
    pub p3_hand: Option<Vec3>,

    pub p2_head_v: f32,
    pub p3_head_v: f32,
    pub p2_hand_v: f32,
    pub p3_hand_v: f32,

    pub p2_head_a: f32,
    pub p3_head_a: f32,
    pub p2_hand_a: f32,
    pub p3_hand_a: f32,
}

// グラフ描画用
#[derive(Default, Debug)]
pub struct TimeSeries {
    pub frames: Vec<usize>,
    pub values: Vec<f32>,
}
