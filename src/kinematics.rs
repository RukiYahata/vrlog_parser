use crate::Vec3;

// 距離計算
pub fn dist(a: &Vec3, b: &Vec3) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

// 速度計算
pub fn velocity(prev: &Vec3, cur: &Vec3, dt: f32) -> f32 {
    dist(prev, cur) / dt
}
// 加速度計算
pub fn acceleration(prev_v: f32, cur_v: f32, dt: f32) -> f32 {
    (cur_v - prev_v) / dt
}

// 加加速度計算
pub fn jerk(prev_a: f32, cur_a: f32, dt: f32) -> f32 {
    (cur_a - prev_a) / dt
}
