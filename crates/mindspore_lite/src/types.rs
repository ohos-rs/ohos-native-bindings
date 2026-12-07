use ohos_enum_derive::EnumFrom;
use ohos_mindspore_lite_sys::*;

/// Tensor element data type (`OH_AI_DataType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumFrom)]
#[config(OH_AI_DataType, "OH_AI_DataType_OH_AI_DATATYPE_")]
pub enum DataType {
    Unknown,
    #[suffix("OBJECTTYPE_STRING")]
    String,
    #[suffix("OBJECTTYPE_LIST")]
    List,
    #[suffix("OBJECTTYPE_TUPLE")]
    Tuple,
    #[suffix("OBJECTTYPE_TENSOR")]
    Tensor,
    #[suffix("NUMBERTYPE_BEGIN")]
    NumberTypeBegin,
    #[suffix("NUMBERTYPE_BOOL")]
    Bool,
    #[suffix("NUMBERTYPE_INT8")]
    Int8,
    #[suffix("NUMBERTYPE_INT16")]
    Int16,
    #[suffix("NUMBERTYPE_INT32")]
    Int32,
    #[suffix("NUMBERTYPE_INT64")]
    Int64,
    #[suffix("NUMBERTYPE_UINT8")]
    Uint8,
    #[suffix("NUMBERTYPE_UINT16")]
    Uint16,
    #[suffix("NUMBERTYPE_UINT32")]
    Uint32,
    #[suffix("NUMBERTYPE_UINT64")]
    Uint64,
    #[suffix("NUMBERTYPE_FLOAT16")]
    Float16,
    #[suffix("NUMBERTYPE_FLOAT32")]
    Float32,
    #[suffix("NUMBERTYPE_FLOAT64")]
    Float64,
    #[suffix("NUMBERTYPE_END")]
    NumberTypeEnd,
    #[alias("OH_AI_DataType_OH_AI_DataTypeInvalid")]
    Invalid,
    #[fallback]
    Other(u32),
}

/// Tensor memory layout format (`OH_AI_Format`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumFrom)]
#[config(OH_AI_Format, "OH_AI_Format_OH_AI_FORMAT_")]
pub enum Format {
    Nchw,
    Nhwc,
    #[suffix("NHWC4")]
    Nhwc4,
    Hwkc,
    Hwck,
    Kchw,
    Ckhw,
    Khwc,
    Chwk,
    Hw,
    #[suffix("HW4")]
    Hw4,
    Nc,
    #[suffix("NC4")]
    Nc4,
    #[suffix("NC4HW4")]
    Nc4Hw4,
    Ncdhw,
    Nwc,
    Ncw,
    #[fallback]
    Other(u32),
}

/// Model file format (`OH_AI_ModelType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumFrom)]
#[config(OH_AI_ModelType, "OH_AI_ModelType_OH_AI_MODELTYPE_")]
pub enum ModelType {
    Mindir,
    Invalid,
    #[fallback]
    Other(u32),
}

/// Execution backend device type (`OH_AI_DeviceType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumFrom)]
#[config(OH_AI_DeviceType, "OH_AI_DeviceType_OH_AI_DEVICETYPE_")]
pub enum DeviceType {
    Cpu,
    Gpu,
    KirinNpu,
    Nnrt,
    Invalid,
    #[fallback]
    Other(u32),
}

/// Hardware device type managed by NNRT (`OH_AI_NNRTDeviceType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumFrom)]
#[config(OH_AI_NNRTDeviceType, "OH_AI_NNRTDeviceType_OH_AI_NNRTDEVICE_")]
pub enum NnrtDeviceType {
    Others,
    Cpu,
    Gpu,
    Accelerator,
    #[fallback]
    Other(u32),
}

/// NNRT performance mode preference (`OH_AI_PerformanceMode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumFrom)]
#[config(OH_AI_PerformanceMode, "OH_AI_PerformanceMode_OH_AI_PERFORMANCE_")]
pub enum PerformanceMode {
    None,
    Low,
    Medium,
    High,
    Extreme,
    #[fallback]
    Other(u32),
}

/// NNRT inference task priority (`OH_AI_Priority`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumFrom)]
#[config(OH_AI_Priority, "OH_AI_Priority_OH_AI_PRIORITY_")]
pub enum Priority {
    None,
    Low,
    Medium,
    High,
    #[fallback]
    Other(u32),
}

/// Optimization level for Lite Train models (`OH_AI_OptimizationLevel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumFrom)]
#[config(OH_AI_OptimizationLevel, "OH_AI_OptimizationLevel_OH_AI_")]
pub enum OptimizationLevel {
    #[suffix("KO0")]
    Ko0,
    #[suffix("KO2")]
    Ko2,
    #[suffix("KO3")]
    Ko3,
    #[suffix("KAUTO")]
    Auto,
    #[suffix("KOPTIMIZATIONTYPE")]
    Invalid,
    #[fallback]
    Other(u32),
}

/// Quantization type for exported models (`OH_AI_QuantizationType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumFrom)]
#[config(OH_AI_QuantizationType, "OH_AI_QuantizationType_OH_AI_")]
pub enum QuantizationType {
    NoQuant,
    WeightQuant,
    FullQuant,
    UnknownQuantType,
    #[fallback]
    Other(u32),
}

/// CPU thread affinity mode for [`Context`](crate::Context).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ThreadAffinityMode {
    /// Do not bind threads to specific cores (`0`).
    #[default]
    NoAffinity,
    /// Prefer big cores (`1`).
    BigCoresFirst,
    /// Prefer little cores (`2`).
    LittleCoresFirst,
    /// Preserve any future or custom integer mode.
    Other(i32),
}

impl From<ThreadAffinityMode> for i32 {
    fn from(mode: ThreadAffinityMode) -> Self {
        match mode {
            ThreadAffinityMode::NoAffinity => 0,
            ThreadAffinityMode::BigCoresFirst => 1,
            ThreadAffinityMode::LittleCoresFirst => 2,
            ThreadAffinityMode::Other(raw) => raw,
        }
    }
}

impl From<i32> for ThreadAffinityMode {
    fn from(raw: i32) -> Self {
        match raw {
            0 => Self::NoAffinity,
            1 => Self::BigCoresFirst,
            2 => Self::LittleCoresFirst,
            other => Self::Other(other),
        }
    }
}

/// Kirin NPU frequency level for [`DeviceInfo::set_frequency`](crate::DeviceInfo::set_frequency).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NpuFrequency {
    /// Automatic frequency adjustment (`0`).
    Auto,
    /// Low power consumption (`1`).
    LowPower,
    /// Balanced (`2`).
    Balanced,
    /// High performance (`3`, SDK default).
    #[default]
    HighPerformance,
    /// Extreme performance (`4`).
    ExtremePerformance,
    /// Any other raw frequency value.
    Other(i32),
}

impl From<NpuFrequency> for i32 {
    fn from(freq: NpuFrequency) -> Self {
        match freq {
            NpuFrequency::Auto => 0,
            NpuFrequency::LowPower => 1,
            NpuFrequency::Balanced => 2,
            NpuFrequency::HighPerformance => 3,
            NpuFrequency::ExtremePerformance => 4,
            NpuFrequency::Other(raw) => raw,
        }
    }
}

impl From<i32> for NpuFrequency {
    fn from(raw: i32) -> Self {
        match raw {
            0 => Self::Auto,
            1 => Self::LowPower,
            2 => Self::Balanced,
            3 => Self::HighPerformance,
            4 => Self::ExtremePerformance,
            other => Self::Other(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_all_enums_roundtrip() {
        assert_eq!(
            DataType::from(OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_FLOAT32),
            DataType::Float32
        );
        assert_eq!(
            OH_AI_DataType::from(DataType::Float16),
            OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_FLOAT16
        );
        assert_eq!(
            DataType::from(OH_AI_DataType_OH_AI_DataTypeInvalid),
            DataType::Invalid
        );

        assert_eq!(
            Format::from(OH_AI_Format_OH_AI_FORMAT_NC4HW4),
            Format::Nc4Hw4
        );
        assert_eq!(
            OH_AI_Format::from(Format::Nhwc4),
            OH_AI_Format_OH_AI_FORMAT_NHWC4
        );

        assert_eq!(
            ModelType::from(OH_AI_ModelType_OH_AI_MODELTYPE_MINDIR),
            ModelType::Mindir
        );
        assert_eq!(
            DeviceType::from(OH_AI_DeviceType_OH_AI_DEVICETYPE_KIRIN_NPU),
            DeviceType::KirinNpu
        );
        assert_eq!(
            DeviceType::from(OH_AI_DeviceType_OH_AI_DEVICETYPE_NNRT),
            DeviceType::Nnrt
        );
        assert_eq!(
            NnrtDeviceType::from(OH_AI_NNRTDeviceType_OH_AI_NNRTDEVICE_ACCELERATOR),
            NnrtDeviceType::Accelerator
        );
        assert_eq!(
            PerformanceMode::from(OH_AI_PerformanceMode_OH_AI_PERFORMANCE_EXTREME),
            PerformanceMode::Extreme
        );
        assert_eq!(
            Priority::from(OH_AI_Priority_OH_AI_PRIORITY_HIGH),
            Priority::High
        );
        assert_eq!(
            ThreadAffinityMode::from(1),
            ThreadAffinityMode::BigCoresFirst
        );
        assert_eq!(i32::from(NpuFrequency::ExtremePerformance), 4);
    }
}
