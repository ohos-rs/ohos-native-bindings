use std::ptr::NonNull;

use ohos_web_sys::{
    ArkWeb_ResourceHandler, OH_ArkWebResourceHandler_Destroy,
    OH_ArkWebResourceHandler_DidFailWithError, OH_ArkWebResourceHandler_DidFinish,
    OH_ArkWebResourceHandler_DidReceiveData, OH_ArkWebResourceHandler_DidReceiveResponse,
};

use crate::{ArkWebError, ArkWebResponse, NetError};

pub struct ResourceHandle {
    raw: NonNull<ArkWeb_ResourceHandler>,
}

impl ResourceHandle {
    pub fn new(raw: *mut ArkWeb_ResourceHandler) -> Self {
        unsafe {
            Self {
                raw: NonNull::new_unchecked(raw),
            }
        }
    }

    pub fn raw(&self) -> *mut ArkWeb_ResourceHandler {
        self.raw.as_ptr()
    }

    pub fn receive_data<D: Into<Vec<u8>>>(&self, data: D) {
        let buf: Vec<u8> = data.into();
        unsafe {
            OH_ArkWebResourceHandler_DidReceiveData(
                self.raw.as_ptr(),
                buf.as_ptr().cast(),
                buf.len() as _,
            );
        }
    }

    pub fn receive_response(&self, response: ArkWebResponse) {
        unsafe {
            OH_ArkWebResourceHandler_DidReceiveResponse(self.raw.as_ptr(), response.raw());
        }
    }

    pub fn finish(&self) {
        unsafe {
            OH_ArkWebResourceHandler_DidFinish(self.raw.as_ptr());
        }
    }

    /// Notifies ArkWeb that the intercepted request failed with `error` (API 12+).
    pub fn fail_with_error(&self, error: NetError) -> Result<(), ArkWebError> {
        let code =
            unsafe { OH_ArkWebResourceHandler_DidFailWithError(self.raw.as_ptr(), error.into()) };
        if code == 0 {
            Ok(())
        } else {
            Err(ArkWebError::NativeError {
                operation: "OH_ArkWebResourceHandler_DidFailWithError",
                code: code as u32,
            })
        }
    }

    /// Notifies ArkWeb that the intercepted request failed with `error`.
    ///
    /// When `complete_if_no_response` is `true` and [`Self::receive_response`] has not yet been
    /// called, ArkWeb synthesizes a response and completes the request immediately.
    ///
    /// Requires the `api-20` feature and API 20+ at runtime.
    #[cfg(feature = "api-20")]
    pub fn fail_with_error_v2(
        &self,
        error: NetError,
        complete_if_no_response: bool,
    ) -> Result<(), ArkWebError> {
        let code = unsafe {
            ohos_web_sys::OH_ArkWebResourceHandler_DidFailWithErrorV2(
                self.raw.as_ptr(),
                error.into(),
                complete_if_no_response,
            )
        };
        if code == 0 {
            Ok(())
        } else {
            Err(ArkWebError::NativeError {
                operation: "OH_ArkWebResourceHandler_DidFailWithErrorV2",
                code: code as u32,
            })
        }
    }

    /// Explicitly destroys the underlying `ArkWeb_ResourceHandler` (API 12+).
    pub fn destroy(self) -> Result<(), ArkWebError> {
        let code = unsafe { OH_ArkWebResourceHandler_Destroy(self.raw.as_ptr()) };
        if code == 0 {
            Ok(())
        } else {
            Err(ArkWebError::NativeError {
                operation: "OH_ArkWebResourceHandler_Destroy",
                code: code as u32,
            })
        }
    }
}
