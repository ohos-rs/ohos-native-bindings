#![allow(non_upper_case_globals)]

#[cfg(feature = "api-22")]
use std::fmt;

use bitflags::bitflags;
use ohos_enum_derive::EnumFrom;
use ohos_hitrace_sys::{
    HiTrace_Communication_Mode, HiTrace_Communication_Mode_HITRACE_CM_DEFAULT,
    HiTrace_Communication_Mode_HITRACE_CM_DEVICE, HiTrace_Communication_Mode_HITRACE_CM_PROCESS,
    HiTrace_Communication_Mode_HITRACE_CM_THREAD, HiTrace_Flag,
    HiTrace_Flag_HITRACE_FLAG_D2D_TP_INFO, HiTrace_Flag_HITRACE_FLAG_DEFAULT,
    HiTrace_Flag_HITRACE_FLAG_DONOT_CREATE_SPAN, HiTrace_Flag_HITRACE_FLAG_DONOT_ENABLE_LOG,
    HiTrace_Flag_HITRACE_FLAG_FAULT_TRIGGER, HiTrace_Flag_HITRACE_FLAG_INCLUDE_ASYNC,
    HiTrace_Flag_HITRACE_FLAG_NO_BE_INFO, HiTrace_Flag_HITRACE_FLAG_TP_INFO,
    HiTrace_Tracepoint_Type, HiTrace_Tracepoint_Type_HITRACE_TP_CR,
    HiTrace_Tracepoint_Type_HITRACE_TP_CS, HiTrace_Tracepoint_Type_HITRACE_TP_GENERAL,
    HiTrace_Tracepoint_Type_HITRACE_TP_SR, HiTrace_Tracepoint_Type_HITRACE_TP_SS,
};
#[cfg(feature = "api-19")]
use ohos_hitrace_sys::{
    HiTrace_Output_Level, HiTrace_Output_Level_HITRACE_LEVEL_COMMERCIAL,
    HiTrace_Output_Level_HITRACE_LEVEL_CRITICAL, HiTrace_Output_Level_HITRACE_LEVEL_DEBUG,
    HiTrace_Output_Level_HITRACE_LEVEL_INFO,
};

/// Trace output level for HiTraceMeter `Ex` APIs (`HiTrace_Output_Level`, API 19).
#[cfg(feature = "api-19")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, EnumFrom)]
#[config(HiTrace_Output_Level, "HiTrace_Output_Level_HITRACE_LEVEL_")]
#[repr(u32)]
pub enum OutputLevel {
    /// Debugging level (lowest priority).
    Debug = HiTrace_Output_Level_HITRACE_LEVEL_DEBUG,
    /// Log-version info level.
    Info = HiTrace_Output_Level_HITRACE_LEVEL_INFO,
    /// Log-version critical level.
    Critical = HiTrace_Output_Level_HITRACE_LEVEL_CRITICAL,
    /// Commercial/nolog-version level (highest priority).
    Commercial = HiTrace_Output_Level_HITRACE_LEVEL_COMMERCIAL,
}

/// Single distributed trace flag (`HiTrace_Flag`, API 12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, EnumFrom)]
#[config(HiTrace_Flag, "HiTrace_Flag_HITRACE_FLAG_")]
#[repr(u32)]
pub enum TraceFlag {
    /// Default flag (`0`).
    Default = HiTrace_Flag_HITRACE_FLAG_DEFAULT,
    /// Trace both synchronous and asynchronous calls.
    IncludeAsync = HiTrace_Flag_HITRACE_FLAG_INCLUDE_ASYNC,
    /// Do not create span information.
    #[suffix("DONOT_CREATE_SPAN")]
    DoNotCreateSpan = HiTrace_Flag_HITRACE_FLAG_DONOT_CREATE_SPAN,
    /// Print HiLog tracepoint logs in debugging scenarios.
    TpInfo = HiTrace_Flag_HITRACE_FLAG_TP_INFO,
    /// Print HiLog begin/end logs in debugging scenarios.
    NoBeInfo = HiTrace_Flag_HITRACE_FLAG_NO_BE_INFO,
    /// Do not attach `HiTraceId` to HiLog logs.
    #[suffix("DONOT_ENABLE_LOG")]
    DoNotEnableLog = HiTrace_Flag_HITRACE_FLAG_DONOT_ENABLE_LOG,
    /// Reserved failure-trigger flag.
    FaultTrigger = HiTrace_Flag_HITRACE_FLAG_FAULT_TRIGGER,
    /// Print tracepoint logs only for device-to-device communication.
    #[suffix("D2D_TP_INFO")]
    D2dTpInfo = HiTrace_Flag_HITRACE_FLAG_D2D_TP_INFO,
}

bitflags! {
    /// Bitmask of [`TraceFlag`] values for distributed trace chains (`HiTrace_Flag`, API 12).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
    pub struct TraceFlags: u32 {
        /// Default flag (`0`).
        const DEFAULT = HiTrace_Flag_HITRACE_FLAG_DEFAULT;
        /// Trace both synchronous and asynchronous calls.
        const INCLUDE_ASYNC = HiTrace_Flag_HITRACE_FLAG_INCLUDE_ASYNC;
        /// Do not create span information.
        const DONOT_CREATE_SPAN = HiTrace_Flag_HITRACE_FLAG_DONOT_CREATE_SPAN;
        /// Print HiLog tracepoint logs in debugging scenarios.
        const TP_INFO = HiTrace_Flag_HITRACE_FLAG_TP_INFO;
        /// Print HiLog begin/end logs in debugging scenarios.
        const NO_BE_INFO = HiTrace_Flag_HITRACE_FLAG_NO_BE_INFO;
        /// Do not attach `HiTraceId` to HiLog logs.
        const DONOT_ENABLE_LOG = HiTrace_Flag_HITRACE_FLAG_DONOT_ENABLE_LOG;
        /// Reserved failure-trigger flag.
        const FAULT_TRIGGER = HiTrace_Flag_HITRACE_FLAG_FAULT_TRIGGER;
        /// Print tracepoint logs only for device-to-device communication.
        const D2D_TP_INFO = HiTrace_Flag_HITRACE_FLAG_D2D_TP_INFO;
    }
}

impl From<TraceFlag> for TraceFlags {
    fn from(flag: TraceFlag) -> Self {
        Self::from_bits_truncate(HiTrace_Flag::from(flag))
    }
}

impl From<TraceFlags> for i32 {
    fn from(flags: TraceFlags) -> Self {
        flags.bits() as i32
    }
}

impl From<i32> for TraceFlags {
    fn from(bits: i32) -> Self {
        Self::from_bits_truncate(bits as u32)
    }
}

/// Tracepoint event kind (`HiTrace_Tracepoint_Type`, API 12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, EnumFrom)]
#[config(HiTrace_Tracepoint_Type, "HiTrace_Tracepoint_Type_HITRACE_TP_")]
#[repr(u32)]
pub enum TracepointType {
    /// Client Send.
    Cs = HiTrace_Tracepoint_Type_HITRACE_TP_CS,
    /// Client Receive.
    Cr = HiTrace_Tracepoint_Type_HITRACE_TP_CR,
    /// Server Send.
    Ss = HiTrace_Tracepoint_Type_HITRACE_TP_SS,
    /// Server Receive.
    Sr = HiTrace_Tracepoint_Type_HITRACE_TP_SR,
    /// General tracepoint.
    General = HiTrace_Tracepoint_Type_HITRACE_TP_GENERAL,
}

/// Communication scope of a distributed tracepoint (`HiTrace_Communication_Mode`, API 12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, EnumFrom)]
#[config(HiTrace_Communication_Mode, "HiTrace_Communication_Mode_HITRACE_CM_")]
#[repr(u32)]
pub enum CommunicationMode {
    /// Default communication mode.
    Default = HiTrace_Communication_Mode_HITRACE_CM_DEFAULT,
    /// Inter-thread communication.
    Thread = HiTrace_Communication_Mode_HITRACE_CM_THREAD,
    /// Inter-process communication (IPC).
    Process = HiTrace_Communication_Mode_HITRACE_CM_PROCESS,
    /// Inter-device communication.
    Device = HiTrace_Communication_Mode_HITRACE_CM_DEVICE,
}

/// Error returned when registering or unregistering a HiTrace capture listener (API 22).
#[cfg(feature = "api-22")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TraceListenerError {
    /// Maximum number of trace listeners (`10`, indices `0..=9`) has been reached (`-1` on register).
    MaxCallbacksReached,
    /// Invalid listener callback parameter (`-2` on register).
    InvalidParameter,
    /// No trace listener is registered at the given index (`-1` on unregister).
    NotRegistered,
    /// Listener index is outside the valid range `0..=9` (`-2` on unregister).
    InvalidIndex,
    /// Unrecognized native status code returned by the HiTrace runtime.
    Unknown(i32),
}

#[cfg(feature = "api-22")]
impl fmt::Display for TraceListenerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MaxCallbacksReached => {
                f.write_str("maximum number of HiTrace listeners reached (-1)")
            }
            Self::InvalidParameter => f.write_str("invalid HiTrace listener callback (-2)"),
            Self::NotRegistered => f.write_str("HiTrace listener index is not registered (-1)"),
            Self::InvalidIndex => f.write_str("invalid HiTrace listener index (-2)"),
            Self::Unknown(code) => write!(f, "unexpected HiTrace listener status code ({code})"),
        }
    }
}

#[cfg(feature = "api-22")]
impl std::error::Error for TraceListenerError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_hitrace_enums_and_flags() {
        for (raw, flag) in [
            (HiTrace_Flag_HITRACE_FLAG_DEFAULT, TraceFlag::Default),
            (
                HiTrace_Flag_HITRACE_FLAG_INCLUDE_ASYNC,
                TraceFlag::IncludeAsync,
            ),
            (
                HiTrace_Flag_HITRACE_FLAG_DONOT_CREATE_SPAN,
                TraceFlag::DoNotCreateSpan,
            ),
            (HiTrace_Flag_HITRACE_FLAG_TP_INFO, TraceFlag::TpInfo),
            (HiTrace_Flag_HITRACE_FLAG_NO_BE_INFO, TraceFlag::NoBeInfo),
            (
                HiTrace_Flag_HITRACE_FLAG_DONOT_ENABLE_LOG,
                TraceFlag::DoNotEnableLog,
            ),
            (
                HiTrace_Flag_HITRACE_FLAG_FAULT_TRIGGER,
                TraceFlag::FaultTrigger,
            ),
            (HiTrace_Flag_HITRACE_FLAG_D2D_TP_INFO, TraceFlag::D2dTpInfo),
        ] {
            assert_eq!(TraceFlag::try_from_raw(raw), Some(flag));
            assert_eq!(HiTrace_Flag::from(flag), raw);
        }
        assert_eq!(TraceFlag::try_from_raw(999), None);

        let combined = TraceFlags::INCLUDE_ASYNC | TraceFlags::TP_INFO | TraceFlags::D2D_TP_INFO;
        assert_eq!(TraceFlags::from(i32::from(combined)), combined);
        assert_eq!(
            TraceFlags::from(TraceFlag::NoBeInfo),
            TraceFlags::NO_BE_INFO
        );

        for (raw, tp) in [
            (HiTrace_Tracepoint_Type_HITRACE_TP_CS, TracepointType::Cs),
            (HiTrace_Tracepoint_Type_HITRACE_TP_CR, TracepointType::Cr),
            (HiTrace_Tracepoint_Type_HITRACE_TP_SS, TracepointType::Ss),
            (HiTrace_Tracepoint_Type_HITRACE_TP_SR, TracepointType::Sr),
            (
                HiTrace_Tracepoint_Type_HITRACE_TP_GENERAL,
                TracepointType::General,
            ),
        ] {
            assert_eq!(TracepointType::try_from_raw(raw), Some(tp));
            assert_eq!(HiTrace_Tracepoint_Type::from(tp), raw);
        }
        assert_eq!(TracepointType::try_from_raw(99), None);

        for (raw, mode) in [
            (
                HiTrace_Communication_Mode_HITRACE_CM_DEFAULT,
                CommunicationMode::Default,
            ),
            (
                HiTrace_Communication_Mode_HITRACE_CM_THREAD,
                CommunicationMode::Thread,
            ),
            (
                HiTrace_Communication_Mode_HITRACE_CM_PROCESS,
                CommunicationMode::Process,
            ),
            (
                HiTrace_Communication_Mode_HITRACE_CM_DEVICE,
                CommunicationMode::Device,
            ),
        ] {
            assert_eq!(CommunicationMode::try_from_raw(raw), Some(mode));
            assert_eq!(HiTrace_Communication_Mode::from(mode), raw);
        }
        assert_eq!(CommunicationMode::try_from_raw(99), None);

        #[cfg(feature = "api-19")]
        {
            for (raw, level) in [
                (HiTrace_Output_Level_HITRACE_LEVEL_DEBUG, OutputLevel::Debug),
                (HiTrace_Output_Level_HITRACE_LEVEL_INFO, OutputLevel::Info),
                (
                    HiTrace_Output_Level_HITRACE_LEVEL_CRITICAL,
                    OutputLevel::Critical,
                ),
                (
                    HiTrace_Output_Level_HITRACE_LEVEL_COMMERCIAL,
                    OutputLevel::Commercial,
                ),
            ] {
                assert_eq!(OutputLevel::try_from_raw(raw), Some(level));
                assert_eq!(HiTrace_Output_Level::from(level), raw);
            }
            assert_eq!(OutputLevel::try_from_raw(99), None);
        }
        #[cfg(feature = "api-22")]
        {
            assert!(TraceListenerError::MaxCallbacksReached
                .to_string()
                .contains("-1"));
            assert!(TraceListenerError::InvalidParameter
                .to_string()
                .contains("-2"));
            assert!(TraceListenerError::NotRegistered.to_string().contains("-1"));
            assert!(TraceListenerError::InvalidIndex.to_string().contains("-2"));
            assert!(TraceListenerError::Unknown(-99).to_string().contains("-99"));
        }
    }
}
