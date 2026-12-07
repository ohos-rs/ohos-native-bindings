use std::ffi::{c_void, CString};

use ohos_web_sys::{
    ArkWeb_ErrorCode_ARKWEB_INVALID_PARAM, OH_ArkWeb_ClearSchemeHandlers,
    OH_ArkWeb_SetSchemeHandler,
};

use crate::{
    callback::{OnControllerAttachContext, OnDestroyContext, OnPageBeginContext, OnPageEndContext},
    error::ArkWebError,
    CustomProtocolHandler, ARK_WEB_COMPONENT_API, ARK_WEB_CONTROLLER_API,
};

#[derive(Debug, Clone)]
pub struct Web {
    web_tag: String,
}

impl Web {
    pub fn new(web_tag: String) -> Self {
        Self { web_tag }
    }

    pub fn on_controller_attach<F>(&self, mut callback: F) -> Result<(), ArkWebError>
    where
        F: FnMut(),
    {
        let cb = unsafe {
            std::mem::transmute::<Box<dyn FnMut()>, Box<dyn FnMut() + 'static>>(Box::new(
                move || {
                    callback();
                },
            ))
        };

        let ctx: Box<OnControllerAttachContext> =
            Box::new(OnControllerAttachContext { callback: cb });
        let user_data = Box::into_raw(ctx) as *mut c_void;

        ARK_WEB_COMPONENT_API.on_controller_attached(self.web_tag.clone(), user_data)?;
        Ok(())
    }

    pub fn on_page_begin<F>(&self, mut callback: F) -> Result<(), ArkWebError>
    where
        F: FnMut(),
    {
        let cb = unsafe {
            std::mem::transmute::<Box<dyn FnMut()>, Box<dyn FnMut() + 'static>>(Box::new(
                move || {
                    callback();
                },
            ))
        };

        let ctx: Box<OnPageBeginContext> = Box::new(OnPageBeginContext { callback: cb });
        let user_data = Box::into_raw(ctx) as *mut c_void;

        ARK_WEB_COMPONENT_API.on_page_begin(self.web_tag.clone(), user_data)?;
        Ok(())
    }

    pub fn on_page_end<F>(&self, mut callback: F) -> Result<(), ArkWebError>
    where
        F: FnMut(),
    {
        let cb = unsafe {
            std::mem::transmute::<Box<dyn FnMut()>, Box<dyn FnMut() + 'static>>(Box::new(
                move || {
                    callback();
                },
            ))
        };

        let ctx: Box<OnPageEndContext> = Box::new(OnPageEndContext { callback: cb });
        let user_data = Box::into_raw(ctx) as *mut c_void;

        ARK_WEB_COMPONENT_API.on_page_end(self.web_tag.clone(), user_data)?;
        Ok(())
    }

    pub fn on_destroy<F>(&self, mut callback: F) -> Result<(), ArkWebError>
    where
        F: FnMut(),
    {
        let cb = unsafe {
            std::mem::transmute::<Box<dyn FnMut()>, Box<dyn FnMut() + 'static>>(Box::new(
                move || {
                    callback();
                },
            ))
        };

        let ctx: Box<OnDestroyContext> = Box::new(OnDestroyContext { callback: cb });
        let user_data = Box::into_raw(ctx) as *mut c_void;

        ARK_WEB_COMPONENT_API.on_destroy(self.web_tag.clone(), user_data)?;
        Ok(())
    }

    /// Evaluates `js_code` in the page currently displayed by this `Web` component
    /// and invokes `callback` once with the result bytes (`None` if ArkWeb supplies
    /// no bridge payload). ArkWeb may invoke `callback` on an internal worker thread.
    pub fn run_javascript<F>(&self, js_code: &str, callback: F) -> Result<(), ArkWebError>
    where
        F: FnOnce(Option<&[u8]>) + Send + 'static,
    {
        ARK_WEB_CONTROLLER_API.run_javascript(&self.web_tag, js_code, callback)
    }

    /// Register a custom protocol handler for the web view.
    ///
    /// # Arguments
    ///
    /// * `protocol` - The protocol to register the handler for.
    /// * `handle` - The handler to register.
    ///
    /// ```ignore
    /// let web = Web::new("web_tag".to_string());
    ///
    /// let handler = CustomProtocolHandler::new();
    /// handler.on_request_start(|request, handle| {
    ///     handle.receive_data("Hello, world!");
    ///     true
    /// });
    /// handler.on_request_stop(|request| {
    ///     println!("Request stopped: {:?}", request);
    /// });
    ///
    /// web.custom_protocol("custom", handler).unwrap();
    /// ```
    pub fn custom_protocol<S>(
        &self,
        protocol: S,
        handle: CustomProtocolHandler,
    ) -> Result<bool, ArkWebError>
    where
        S: Into<String>,
    {
        let protocol: String = protocol.into();

        let tag = CString::new(self.web_tag.as_str()).map_err(|_| ArkWebError::NativeError {
            operation: "OH_ArkWeb_SetSchemeHandler",
            code: ArkWeb_ErrorCode_ARKWEB_INVALID_PARAM,
        })?;
        let protocol = CString::new(protocol).map_err(|_| ArkWebError::NativeError {
            operation: "OH_ArkWeb_SetSchemeHandler",
            code: ArkWeb_ErrorCode_ARKWEB_INVALID_PARAM,
        })?;

        let ret = unsafe {
            OH_ArkWeb_SetSchemeHandler(protocol.as_ptr().cast(), tag.as_ptr().cast(), handle.raw())
        };
        if ret {
            let _ = Box::leak(Box::new(handle));
        }
        Ok(ret)
    }

    /// Clears all custom protocol scheme handlers registered on this `Web` tag (API 12+).
    pub fn clear_scheme_handlers(&self) -> Result<(), ArkWebError> {
        let tag = CString::new(self.web_tag.as_str()).map_err(|_| ArkWebError::NativeError {
            operation: "OH_ArkWeb_ClearSchemeHandlers",
            code: ArkWeb_ErrorCode_ARKWEB_INVALID_PARAM,
        })?;
        let code = unsafe { OH_ArkWeb_ClearSchemeHandlers(tag.as_ptr().cast()) };
        if code == 0 {
            Ok(())
        } else {
            Err(ArkWebError::NativeError {
                operation: "OH_ArkWeb_ClearSchemeHandlers",
                code: code as u32,
            })
        }
    }

    /// Deletes a JavaScript proxy object previously registered under `obj_name` (API 12+).
    pub fn delete_javascript_register(&self, obj_name: &str) -> Result<(), ArkWebError> {
        ARK_WEB_CONTROLLER_API.delete_javascript_register(&self.web_tag, obj_name)
    }

    /// Loads `data` with the given `mime_type` and `encoding` on the UI thread.
    ///
    /// Requires the `api-15` feature and API 15+ at runtime.
    #[cfg(feature = "api-15")]
    pub fn load_data(
        &self,
        data: &str,
        mime_type: &str,
        encoding: &str,
        base_url: Option<&str>,
        history_url: Option<&str>,
    ) -> Result<(), ArkWebError> {
        let tag = CString::new(self.web_tag.as_str()).map_err(|_| ArkWebError::NativeError {
            operation: "OH_NativeArkWeb_LoadData",
            code: ArkWeb_ErrorCode_ARKWEB_INVALID_PARAM,
        })?;
        let data = CString::new(data).map_err(|_| ArkWebError::NativeError {
            operation: "OH_NativeArkWeb_LoadData",
            code: ArkWeb_ErrorCode_ARKWEB_INVALID_PARAM,
        })?;
        let mime_type = CString::new(mime_type).map_err(|_| ArkWebError::NativeError {
            operation: "OH_NativeArkWeb_LoadData",
            code: ArkWeb_ErrorCode_ARKWEB_INVALID_PARAM,
        })?;
        let encoding = CString::new(encoding).map_err(|_| ArkWebError::NativeError {
            operation: "OH_NativeArkWeb_LoadData",
            code: ArkWeb_ErrorCode_ARKWEB_INVALID_PARAM,
        })?;
        let base_url = match base_url {
            Some(url) => Some(CString::new(url).map_err(|_| ArkWebError::NativeError {
                operation: "OH_NativeArkWeb_LoadData",
                code: ArkWeb_ErrorCode_ARKWEB_INVALID_PARAM,
            })?),
            None => None,
        };
        let history_url = match history_url {
            Some(url) => Some(CString::new(url).map_err(|_| ArkWebError::NativeError {
                operation: "OH_NativeArkWeb_LoadData",
                code: ArkWeb_ErrorCode_ARKWEB_INVALID_PARAM,
            })?),
            None => None,
        };

        let code = unsafe {
            ohos_web_sys::OH_NativeArkWeb_LoadData(
                tag.as_ptr(),
                data.as_ptr(),
                mime_type.as_ptr(),
                encoding.as_ptr(),
                base_url.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
                history_url
                    .as_ref()
                    .map_or(std::ptr::null(), |s| s.as_ptr()),
            )
        };
        if code == ohos_web_sys::ArkWeb_ErrorCode_ARKWEB_SUCCESS {
            Ok(())
        } else {
            Err(ArkWebError::NativeError {
                operation: "OH_NativeArkWeb_LoadData",
                code,
            })
        }
    }
}
