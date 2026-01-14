use crate::Vec3;

/// 相対ベクトル b -> a
/// 「b から見た a の位置」
pub fn relative_vec(a: &Vec3, b: &Vec3) -> Vec3 {
    Vec3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}
