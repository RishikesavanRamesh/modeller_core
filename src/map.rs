// modeller_core/src/lib.rs
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Pose {
    pub x: f32, pub y: f32, pub z: f32,
    pub roll: f32, pub pitch: f32, pub yaw: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MapProperties {
    pub resolution: f32, // meters/pixel
    pub width: u32,
    pub height: u32,
    pub origin: Pose,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UnifiedSpatialHeader {
    pub count: u32,
    pub resolution: f32,
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
    // If true, Bevy renders this as a flat plane at Z = bounds_min.z
    pub is_slice: bool,
    pub slice_height: f32,
    pub origin: Pose,
}


#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UnifiedMap {
    pub header: UnifiedSpatialHeader,
    /// Packed as [x, y, z, intensity]
    /// For 2D slices, z will be constant for all points.
    pub points: Vec<(f32, f32, f32, f32)>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GraphData {
    pub nodes: Vec<[f32; 3]>, // [x, y, z]
    pub edges: Vec<(usize, usize)>, // indices of nodes
}
