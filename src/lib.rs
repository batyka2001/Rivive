#![forbid(unsafe_code)]
mod binding;
pub use binding::UdpBinding;
mod client;
mod codec;
mod contacts;
pub use contacts::Contacts;
pub mod demo;
mod download;
pub use download::{MapDownloadSettings, store as store_cache_file};
pub mod ghost;
mod huffman;
pub mod map;
mod physics;
pub mod server_info;
mod seven;
pub use seven::ServerSettings7;
pub use seven::skins::Skin7;
pub mod snapshot;
#[cfg(all(test, target_os = "linux"))]
#[path = "../tests/support/mod.rs"]
mod test_server;
mod transport;
pub use client::{
    Chat, ChatLine, Client, Config, Effect, ImportantAlert, Input, JoinSettings, Notice,
    PlaybackInfo, PlayerStats, PlayerVote, Race, Rcon, RenderPose, ReplayJob, Resume, RetryReason,
    ServerText, ServerTransition, SoundEvent, Split, State, TeamSave, TeeColors, ViewInfo, Vote,
};
pub use physics::{BeamFrame, HookPath, Pose, PredictionOptions, Projectile};
pub use transport::{ConnectionSettings, NetworkLog, NetworkStats};

pub mod map_art {
    use crate::map::PhysicsLayer;
    use std::collections::BTreeMap;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub enum LayerPlacement {
        #[default]
        Background,
        Foreground,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct TileLayer {
        pub name: String,
        pub width: usize,
        pub height: usize,
        pub tiles: Vec<[u8; 2]>,
        pub color: [u8; 4],
        pub color_env: i32,
        pub color_env_offset: i32,
        pub image: i32,
        pub detail: bool,
        pub placement: LayerPlacement,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Quad {
        pub points: [[i32; 2]; 4],
        pub pivot: [i32; 2],
        pub colors: [[u8; 4]; 4],
        pub uv: [[i32; 2]; 4],
        pub pos_env: i32,
        pub pos_env_offset: i32,
        pub color_env: i32,
        pub color_env_offset: i32,
    }

    impl Quad {
        /// Create a white untinted axis-aligned rectangle in world pixels.
        pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Self {
            let fx = |v: f32| (v * 1024.).round() as i32;
            let (x0, y0) = (fx(x), fx(y));
            let (x1, y1) = (fx(x + w), fx(y + h));
            Self {
                points: [[x0, y0], [x1, y0], [x0, y1], [x1, y1]],
                pivot: [fx(x + w * 0.5), fx(y + h * 0.5)],
                colors: [[255; 4]; 4],
                uv: [[0, 0], [1024, 0], [0, 1024], [1024, 1024]],
                pos_env: -1,
                pos_env_offset: 0,
                color_env: -1,
                color_env_offset: 0,
            }
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct QuadLayer {
        pub name: String,
        pub quads: Vec<Quad>,
        pub image: i32,
        pub detail: bool,
        pub placement: LayerPlacement,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum ImageData {
        External,
        Embedded(Vec<u8>),
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct MapImage {
        pub name: String,
        pub width: u32,
        pub height: u32,
        pub data: ImageData,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum SoundData {
        External,
        Embedded(Vec<u8>),
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct MapSound {
        pub name: String,
        pub data: SoundData,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct EnvTangents {
        pub in_x: [i32; 4],
        pub in_y: [i32; 4],
        pub out_x: [i32; 4],
        pub out_y: [i32; 4],
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct EnvPoint {
        pub time: i32,
        pub curve: i32,
        pub values: [i32; 4],
        pub tangents: Option<EnvTangents>,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Envelope {
        pub name: String,
        pub channels: i32,
        pub synced: bool,
        pub points: Vec<EnvPoint>,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum SoundShape {
        Circle { radius: i32 },
        Rectangle { width: i32, height: i32 },
    }

    impl SoundShape {
        /// Create a rectangular sound shape from world pixel dimensions.
        pub fn rect_px(width: f32, height: f32) -> Self {
            Self::Rectangle {
                width: (width * 1024.).round() as i32,
                height: (height * 1024.).round() as i32,
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct SoundSource {
        pub x: i32,
        pub y: i32,
        pub repeat: bool,
        pub pan: bool,
        pub delay: i32,
        pub falloff: u8,
        pub pos_env: i32,
        pub pos_env_offset: i32,
        pub vol_env: i32,
        pub vol_env_offset: i32,
        pub shape: SoundShape,
    }

    impl SoundSource {
        /// Create a looping panned circular sound source at world pixel coordinates.
        pub fn circle_px(x: f32, y: f32, radius: i32) -> Self {
            Self {
                x: (x * 1024.).round() as i32,
                y: (y * 1024.).round() as i32,
                repeat: true,
                pan: true,
                delay: 0,
                falloff: 0,
                pos_env: -1,
                pos_env_offset: 0,
                vol_env: -1,
                vol_env_offset: 0,
                shape: SoundShape::Circle { radius },
            }
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SoundLayer {
        pub name: String,
        pub sound_track: i32,
        pub detail: bool,
        pub sources: Vec<SoundSource>,
        pub placement: LayerPlacement,
    }

    #[derive(Clone)]
    pub(crate) enum LayerRef {
        Physics(PhysicsLayer),
        Tile(u64),
        Quad(u64),
        Sound(u64),
        Raw(Vec<i32>),
    }

    #[derive(Clone)]
    pub(crate) struct GroupSlot {
        pub(crate) meta: [i32; 15],
        pub(crate) is_game: bool,
        pub(crate) layers: Vec<LayerRef>,
    }

    #[derive(Clone, Default)]
    pub(crate) struct ArtState {
        pub(crate) tile_layers: Vec<TileLayer>,
        pub(crate) tile_ids: Vec<u64>,
        pub(crate) quad_layers: Vec<QuadLayer>,
        pub(crate) quad_ids: Vec<u64>,
        pub(crate) images: Vec<MapImage>,
        pub(crate) envelopes: Vec<Envelope>,
        pub(crate) sound_tracks: Vec<MapSound>,
        pub(crate) sound_layers: Vec<SoundLayer>,
        pub(crate) sound_ids: Vec<u64>,
        pub(crate) zone_tunings: BTreeMap<u8, BTreeMap<String, f32>>,
        pub(crate) other_settings: Vec<String>,
        pub(crate) groups: Vec<GroupSlot>,
        pub(crate) next_id: u64,
    }

    /// Opaque snapshot of art, resource, envelope, sound, and zone state for editor undo/redo.
    #[derive(Clone)]
    pub struct MapArtSnapshot {
        pub(crate) state: ArtState,
        pub(crate) dirty: bool,
    }
}

pub use map_art::{
    EnvPoint, EnvTangents, Envelope, ImageData, LayerPlacement, MapArtSnapshot, MapImage, MapSound,
    Quad, QuadLayer, SoundData, SoundLayer, SoundShape, SoundSource, TileLayer,
};
