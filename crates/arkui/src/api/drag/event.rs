//! Module api::drag::event wrappers and related types.

use std::{ffi::CStr, marker::PhantomData, ptr::NonNull};

use ohos_arkui_input_binding::ArkUIErrorCode;
use ohos_arkui_sys::*;
#[cfg(feature = "udmf")]
use ohos_udmf_binding::UdmfData;

#[cfg(all(feature = "api-20", feature = "udmf"))]
use ohos_udmf_binding::UdmfDataLoadParams;
#[cfg(all(feature = "api-15", feature = "udmf"))]
use ohos_udmf_binding::UdmfGetDataParams;

use crate::{check_arkui_status, ArkUIError, ArkUIResult, DragResult, DropOperation};

/// Callback-scoped drag status. Only owned status values may escape its listener.
pub(crate) struct DragAndDropInfo {
    raw: NonNull<ArkUI_DragAndDropInfo>,
}

impl DragAndDropInfo {
    pub(crate) unsafe fn from_raw(raw: *mut ArkUI_DragAndDropInfo) -> Option<Self> {
        NonNull::new(raw).map(|raw| Self { raw })
    }

    pub(crate) fn raw(&self) -> *mut ArkUI_DragAndDropInfo {
        self.raw.as_ptr()
    }

    pub(crate) fn drag_status(&self) -> crate::DragStatus {
        unsafe { OH_ArkUI_DragAndDropInfo_GetDragStatus(self.raw()).into() }
    }

    pub(crate) fn drag_event(&self) -> Option<DragEvent<'_>> {
        let event = unsafe { OH_ArkUI_DragAndDropInfo_GetDragEvent(self.raw()) };
        unsafe { DragEvent::from_raw(event) }
    }
}

#[derive(Clone, Copy)]
pub struct DragEvent<'event> {
    raw: NonNull<ArkUI_DragEvent>,
    _event: PhantomData<&'event ()>,
}

impl DragEvent<'_> {
    pub(crate) unsafe fn from_raw(raw: *mut ArkUI_DragEvent) -> Option<Self> {
        NonNull::new(raw).map(|raw| Self {
            raw,
            _event: PhantomData,
        })
    }

    pub(crate) fn raw(&self) -> *mut ArkUI_DragEvent {
        self.raw.as_ptr()
    }

    pub(crate) fn disable_default_drop_animation(&self, disable: bool) -> ArkUIResult<()> {
        unsafe {
            check_arkui_status!(OH_ArkUI_DragEvent_DisableDefaultDropAnimation(
                self.raw(),
                disable
            ))
        }
    }

    pub fn set_suggested_drop_operation(&self, drop_operation: DropOperation) -> ArkUIResult<()> {
        unsafe {
            check_arkui_status!(OH_ArkUI_DragEvent_SetSuggestedDropOperation(
                self.raw(),
                drop_operation.into()
            ))
        }
    }

    pub fn set_drag_result(&self, result: DragResult) -> ArkUIResult<()> {
        unsafe { check_arkui_status!(OH_ArkUI_DragEvent_SetDragResult(self.raw(), result.into())) }
    }

    #[cfg(feature = "udmf")]
    pub(crate) fn set_data(&self, data: &UdmfData) -> ArkUIResult<()> {
        unsafe { check_arkui_status!(OH_ArkUI_DragEvent_SetData(self.raw(), data.raw().as_ptr())) }
    }

    #[cfg(all(feature = "api-20", feature = "udmf"))]
    pub(crate) fn set_data_load_params(
        &self,
        data_load_params: &UdmfDataLoadParams,
    ) -> ArkUIResult<()> {
        unsafe {
            check_arkui_status!(OH_ArkUI_DragEvent_SetDataLoadParams(
                self.raw(),
                data_load_params.as_raw()
            ))
        }
    }

    /// Reads the payload during drop. Use [`Self::data_types`] to inspect an offer on enter.
    #[cfg(feature = "udmf")]
    pub fn get_udmf_data(&self, data: &mut UdmfData) -> ArkUIResult<()> {
        unsafe {
            check_arkui_status!(OH_ArkUI_DragEvent_GetUdmfData(
                self.raw(),
                data.raw().as_ptr()
            ))
        }
    }

    /// Copies the advertised type identifiers without fetching the payload (API 12).
    ///
    /// The result can outlive the callback. The SDK may group custom formats
    /// under a single identifier until drop. At most 1024 types and 1024 bytes
    /// per identifier (including its terminator) are accepted.
    pub fn data_types(&self) -> ArkUIResult<Vec<String>> {
        // Limit temporary string storage to 1 MiB per offer.
        const MAX_TYPES: i32 = 1024;
        const TYPE_BYTES: usize = 1024;

        let mut count = 0;
        // SAFETY: the callback keeps the event live and count is writable.
        unsafe {
            check_arkui_status!(OH_ArkUI_DragEvent_GetDataTypeCount(self.raw(), &mut count))
        }?;
        if count == 0 {
            return Ok(Vec::new());
        }
        if !(1..=MAX_TYPES).contains(&count) {
            return Err(ArkUIError::new(
                ArkUIErrorCode::BufferSizeError,
                "invalid drag data type count",
            ));
        }

        let mut slots = vec![[0u8; TYPE_BYTES]; count as usize];
        let mut pointers: Vec<_> = slots
            .iter_mut()
            .map(|slot| slot.as_mut_ptr().cast())
            .collect();
        // SAFETY: each pointer addresses a distinct writable slot for this call.
        unsafe {
            check_arkui_status!(OH_ArkUI_DragEvent_GetDataTypes(
                self.raw(),
                pointers.as_mut_ptr(),
                count,
                TYPE_BYTES as i32
            ))
        }?;

        slots
            .iter()
            .map(|slot| {
                let name = CStr::from_bytes_until_nul(slot).map_err(|_| {
                    ArkUIError::new(
                        ArkUIErrorCode::BufferSizeError,
                        "unterminated drag data type",
                    )
                })?;
                name.to_str().map(str::to_owned).map_err(|_| {
                    ArkUIError::new(
                        ArkUIErrorCode::ParamInvalid,
                        "invalid UTF-8 in drag data type",
                    )
                })
            })
            .collect()
    }

    pub(crate) fn drag_result(&self) -> ArkUIResult<DragResult> {
        let mut result = ArkUI_DragResult_ARKUI_DRAG_RESULT_CANCELED;
        unsafe { check_arkui_status!(OH_ArkUI_DragEvent_GetDragResult(self.raw(), &mut result)) }?;
        Ok(result.into())
    }

    /// Reads the current Copy or Move operation from the drag event (API 12).
    pub fn drop_operation(&self) -> ArkUIResult<DropOperation> {
        let mut operation = ArkUI_DropOperation_ARKUI_DROP_OPERATION_COPY;
        unsafe {
            check_arkui_status!(OH_ArkUI_DragEvent_GetDropOperation(
                self.raw(),
                &mut operation
            ))
        }?;
        Ok(operation.into())
    }

    pub(crate) fn preview_touch_point_x(&self) -> f32 {
        unsafe { OH_ArkUI_DragEvent_GetPreviewTouchPointX(self.raw()) }
    }

    pub(crate) fn preview_touch_point_y(&self) -> f32 {
        unsafe { OH_ArkUI_DragEvent_GetPreviewTouchPointY(self.raw()) }
    }

    pub(crate) fn preview_rect_width(&self) -> f32 {
        unsafe { OH_ArkUI_DragEvent_GetPreviewRectWidth(self.raw()) }
    }

    pub(crate) fn preview_rect_height(&self) -> f32 {
        unsafe { OH_ArkUI_DragEvent_GetPreviewRectHeight(self.raw()) }
    }

    pub fn touch_point_x_to_window(&self) -> f32 {
        unsafe { OH_ArkUI_DragEvent_GetTouchPointXToWindow(self.raw()) }
    }

    pub fn touch_point_y_to_window(&self) -> f32 {
        unsafe { OH_ArkUI_DragEvent_GetTouchPointYToWindow(self.raw()) }
    }

    pub(crate) fn touch_point_x_to_display(&self) -> f32 {
        unsafe { OH_ArkUI_DragEvent_GetTouchPointXToDisplay(self.raw()) }
    }

    pub(crate) fn touch_point_y_to_display(&self) -> f32 {
        unsafe { OH_ArkUI_DragEvent_GetTouchPointYToDisplay(self.raw()) }
    }

    #[cfg(feature = "api-20")]
    pub(crate) fn touch_point_x_to_global_display(&self) -> f32 {
        unsafe { OH_ArkUI_DragEvent_GetTouchPointXToGlobalDisplay(self.raw()) }
    }

    #[cfg(feature = "api-20")]
    pub(crate) fn touch_point_y_to_global_display(&self) -> f32 {
        unsafe { OH_ArkUI_DragEvent_GetTouchPointYToGlobalDisplay(self.raw()) }
    }

    pub(crate) fn velocity_x(&self) -> f32 {
        unsafe { OH_ArkUI_DragEvent_GetVelocityX(self.raw()) }
    }

    pub(crate) fn velocity_y(&self) -> f32 {
        unsafe { OH_ArkUI_DragEvent_GetVelocityY(self.raw()) }
    }

    pub(crate) fn velocity(&self) -> f32 {
        unsafe { OH_ArkUI_DragEvent_GetVelocity(self.raw()) }
    }

    pub(crate) fn modifier_key_states(&self) -> ArkUIResult<u64> {
        let mut keys = 0u64;
        unsafe {
            check_arkui_status!(OH_ArkUI_DragEvent_GetModifierKeyStates(
                self.raw(),
                &mut keys
            ))
        }?;
        Ok(keys)
    }

    #[cfg(feature = "api-20")]
    pub(crate) fn display_id(&self) -> ArkUIResult<i32> {
        let mut display_id = 0;
        unsafe {
            check_arkui_status!(OH_ArkUI_DragEvent_GetDisplayId(self.raw(), &mut display_id))
        }?;
        Ok(display_id)
    }

    #[cfg(all(feature = "api-15", feature = "udmf"))]
    pub(crate) fn start_data_loading(
        &self,
        options: &UdmfGetDataParams,
        key_len: u32,
    ) -> ArkUIResult<String> {
        if key_len == 0 {
            return Err(ArkUIError::new(
                ArkUIErrorCode::ParamInvalid,
                "key_len must be greater than 0",
            ));
        }
        let mut key = vec![0u8; key_len as usize];
        unsafe {
            check_arkui_status!(OH_ArkUI_DragEvent_StartDataLoading(
                self.raw(),
                options.as_raw(),
                key.as_mut_ptr().cast(),
                key_len
            ))
        }?;
        let len = key.iter().position(|v| *v == 0).unwrap_or(key.len());
        Ok(String::from_utf8_lossy(&key[..len]).into_owned())
    }

    #[cfg(feature = "api-19")]
    pub(crate) fn request_drag_end_pending(&self) -> ArkUIResult<i32> {
        let mut request_identify = 0;
        unsafe {
            check_arkui_status!(OH_ArkUI_DragEvent_RequestDragEndPending(
                self.raw(),
                &mut request_identify
            ))
        }?;
        Ok(request_identify)
    }

    #[cfg(feature = "api-20")]
    pub(crate) fn drag_source(&self, length: i32) -> ArkUIResult<String> {
        if length <= 0 {
            return Err(ArkUIError::new(
                ArkUIErrorCode::ParamInvalid,
                "length must be greater than 0",
            ));
        }
        let mut buffer = vec![0u8; length as usize];
        unsafe {
            check_arkui_status!(OH_ArkUI_DragEvent_GetDragSource(
                self.raw(),
                buffer.as_mut_ptr().cast(),
                length
            ))
        }?;
        let len = buffer.iter().position(|v| *v == 0).unwrap_or(buffer.len());
        Ok(String::from_utf8_lossy(&buffer[..len]).into_owned())
    }

    #[cfg(feature = "api-20")]
    pub(crate) fn is_remote(&self) -> ArkUIResult<bool> {
        let mut is_remote = false;
        unsafe { check_arkui_status!(OH_ArkUI_DragEvent_IsRemote(self.raw(), &mut is_remote)) }?;
        Ok(is_remote)
    }
}

#[cfg(all(test, not(target_env = "ohos")))]
mod tests {
    use super::*;
    use ohos_arkui_input_binding::sys::ArkUI_ErrorCode_ARKUI_ERROR_CODE_PARAM_INVALID;
    use std::ffi::c_char;

    // The two host substitutes below read only this callback-local fixture.
    struct Offer {
        count: i32,
        names: &'static [&'static [u8]],
    }

    impl Offer {
        fn read(count: i32, names: &'static [&'static [u8]]) -> ArkUIResult<Vec<String>> {
            let mut offer = Self { count, names };
            // SAFETY: both host calls complete before this fixture is dropped.
            let event = unsafe { DragEvent::from_raw((&raw mut offer).cast()).unwrap() };
            event.data_types()
        }
    }

    #[no_mangle]
    unsafe extern "C" fn OH_ArkUI_DragEvent_GetDataTypeCount(
        raw: *mut ArkUI_DragEvent,
        count: *mut i32,
    ) -> i32 {
        // SAFETY: Offer::read keeps the mock alive and supplies a writable output.
        unsafe { *count = (*raw.cast::<Offer>()).count };
        0
    }

    #[no_mangle]
    unsafe extern "C" fn OH_ArkUI_DragEvent_GetDataTypes(
        raw: *mut ArkUI_DragEvent,
        slots: *mut *mut c_char,
        count: i32,
        capacity: i32,
    ) -> i32 {
        // SAFETY: the raw event points at the fixture in Offer::read.
        let names = unsafe { (*raw.cast::<Offer>()).names };
        if names.len() != count as usize || capacity <= 0 {
            return ArkUI_ErrorCode_ARKUI_ERROR_CODE_PARAM_INVALID as i32;
        }
        for (index, bytes) in names.iter().enumerate() {
            if bytes.len() > capacity as usize {
                return ArkUI_ErrorCode_ARKUI_ERROR_CODE_PARAM_INVALID as i32;
            }
            // SAFETY: the caller provides count distinct slots of capacity bytes.
            unsafe {
                (*slots.add(index))
                    .cast::<u8>()
                    .copy_from_nonoverlapping(bytes.as_ptr(), bytes.len())
            };
        }
        0
    }

    #[test]
    fn drag_types_bound_native_storage_before_filling() {
        assert!(Offer::read(0, &[]).unwrap().is_empty());
        for count in [-1, 1025, i32::MAX] {
            let err = Offer::read(count, &[]).unwrap_err();
            #[cfg(not(feature = "napi"))]
            assert_eq!(err.code, ArkUIErrorCode::BufferSizeError);
            #[cfg(feature = "napi")]
            assert_eq!(err.status, ArkUIErrorCode::BufferSizeError);
        }
    }

    #[test]
    fn drag_types_preserve_order_and_native_errors() {
        let names = Offer::read(2, &[b"general.html\0", b"general.plain-text\0"]).unwrap();
        assert_eq!(names, ["general.html", "general.plain-text"]);
        // A mismatched count makes the second SDK call fail.
        assert!(Offer::read(1, &[]).is_err());
    }

    #[test]
    fn drag_types_reject_invalid_utf8_and_unterminated_names() {
        assert!(Offer::read(1, &[b"\xff\0"]).is_err());
        assert!(Offer::read(1, &[&[b'a'; 1024]]).is_err());
    }
}
