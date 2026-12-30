//! Small math types shared by all layers. Distances are in centimetres.

/// A position, direction or velocity.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Vector {
    /// Position on the X axis.
    pub x: f64,
    /// Position on the Y axis.
    pub y: f64,
    /// Height.
    pub z: f64,
}

/// Rotation in degrees.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Rotator {
    /// Up and down.
    pub pitch: f32,
    /// Around the vertical axis.
    pub yaw: f32,
    /// Tilt to the side.
    pub roll: f32,
}

/// A rotation as a quaternion.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Quat {
    /// X component.
    pub x: f64,
    /// Y component.
    pub y: f64,
    /// Z component.
    pub z: f64,
    /// W component, the real part.
    pub w: f64,
}

/// Where an object is, how it is rotated and its size.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Transform {
    /// Rotation of the object.
    pub rotation: Quat,
    /// Position of the object.
    pub translation: Vector,
    /// Size of the object, as a factor per axis.
    pub scale: Vector,
}
