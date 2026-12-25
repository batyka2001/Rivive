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
