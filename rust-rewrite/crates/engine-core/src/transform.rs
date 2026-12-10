/// Three-dimensional position or scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }

impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0, z: 1.0 };
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

/// Quaternion rotation in x, y, z, w order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quaternion { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }

impl Quaternion {
    pub const IDENTITY: Self = Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } }
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite() && self.w.is_finite()
    }
}

/// Basic renderer-facing transform. Rotation is a quaternion, not Euler angles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform3 { pub position: Vec3, pub rotation: Quaternion, pub scale: Vec3 }

impl Default for Transform3 {
    fn default() -> Self {
        Self { position: Vec3::ZERO, rotation: Quaternion::IDENTITY, scale: Vec3::ONE }
    }
}

impl Transform3 {
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.position.is_finite() && self.rotation.is_finite() && self.scale.is_finite()
    }
}
