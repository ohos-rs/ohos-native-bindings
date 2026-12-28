#![allow(clippy::declare_interior_mutable_const, clippy::module_inception)]

pub(crate) struct SysConfig {
    /// crate name
    pub name: &'static str,
    /// Minimum runtime API, available without a Cargo feature.
    pub baseline: &'static str,
    /// include headers
    pub headers: Vec<&'static str>,
    pub white_list: Vec<&'static str>,
    pub block_list: Vec<&'static str>,

    // dynamic library name
    pub dynamic_library: Vec<&'static str>,

    pub extra: &'static str,
}

mod ability;
mod ability_runtime;
mod ark_data;
mod ark_web;
mod arkui;
mod asset;
mod avplayer;
mod basic;
mod bundle;
mod camera;
mod device;
mod file;
mod hicollie;
mod hidebug;
mod hilog;
mod hitrace;
mod hms;
mod huks;
mod image;
mod init;
mod input;
mod input_method;
mod jsvm;
mod location;
mod mindspore_lite;
mod native_buffer;
mod native_child_process;
mod native_display_soloist;
mod native_image;
mod native_window;
mod net;
mod ohaudio;
mod ohaudio_base;
mod ohaudio_suite;
mod qos;
mod raw;
mod sensors;
mod usb;
mod vsync;

pub use ability::*;
pub use ability_runtime::*;
pub use ark_data::*;
pub use ark_web::*;
pub use arkui::*;
pub use asset::*;
pub use avplayer::AVPLAYER;
pub use basic::*;
pub use bundle::*;
pub use camera::*;
pub use device::*;
pub use file::*;
pub use hicollie::*;
pub use hidebug::*;
pub use hilog::*;
pub use hitrace::*;
pub use hms::*;
pub use huks::*;
pub use image::*;
pub use init::*;
pub use input::*;
pub use input_method::*;
pub use jsvm::*;
pub use location::LOCATION;
pub use mindspore_lite::*;
pub use native_buffer::*;
pub use native_child_process::NATIVE_CHILD_PROCESS;
pub use native_display_soloist::*;
pub use native_image::NATIVE_IMAGE;
pub use native_window::*;
pub use net::*;
pub use ohaudio::*;
pub use ohaudio_base::*;
pub use ohaudio_suite::*;
pub use qos::*;
pub use raw::*;
pub use sensors::*;
pub use usb::{SCSI_PERIPHERAL, USB_DDK, USB_MANAGER};
pub use vsync::*;
