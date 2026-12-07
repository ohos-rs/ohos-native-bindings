#[cfg(feature = "api-26")]
use std::thread::{self, ThreadId};
#[cfg(feature = "api-20")]
use std::{
    collections::VecDeque,
    panic::{catch_unwind, AssertUnwindSafe},
    sync::Mutex,
};
use std::{
    ffi::{c_char, CStr, CString},
    ptr::NonNull,
    sync::LazyLock,
};

use ohos_web_sys::{
    ArkWeb_CookieManagerAPI, ArkWeb_ErrorCode_ARKWEB_SUCCESS,
    ArkWeb_NativeAPIVariantKind_ARKWEB_NATIVE_COOKIE_MANAGER, OH_ArkWeb_GetNativeAPI,
    OH_ArkWeb_ReleaseString,
};

use crate::{ark_web_member_missing, ArkWebError};

struct OwnedArkWebString(*mut c_char);

impl Drop for OwnedArkWebString {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: string was allocated by ArkWeb and must be freed via `OH_ArkWeb_ReleaseString`.
            unsafe { OH_ArkWeb_ReleaseString(self.0) };
        }
    }
}

#[cfg(feature = "api-20")]
type SaveCookieCallback = Box<dyn FnOnce(Result<(), ArkWebError>) + Send + 'static>;

#[cfg(feature = "api-20")]
static SAVE_COOKIE_WAITERS: LazyLock<Mutex<VecDeque<SaveCookieCallback>>> =
    LazyLock::new(|| Mutex::new(VecDeque::new()));

#[cfg(feature = "api-20")]
unsafe extern "C" fn on_save_cookie_callback(code: ohos_web_sys::ArkWeb_ErrorCode) {
    let result = if code == ArkWeb_ErrorCode_ARKWEB_SUCCESS {
        Ok(())
    } else {
        Err(ArkWebError::NativeError {
            operation: "saveCookieAsync",
            code,
        })
    };
    let callback = SAVE_COOKIE_WAITERS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .pop_front();
    if let Some(callback) = callback {
        let _ = catch_unwind(AssertUnwindSafe(|| callback(result)));
    }
}

#[cfg(feature = "api-26")]
type FetchCookieCallback = Box<dyn FnOnce(Result<String, ArkWebError>) + Send + 'static>;

#[cfg(feature = "api-26")]
struct PendingCookieFetch {
    url: CString,
    incognito: bool,
    include_http_only: bool,
    include_partitioned_cookies: bool,
    callback: FetchCookieCallback,
}

#[cfg(feature = "api-26")]
struct FetchCookieState {
    active: Option<FetchCookieCallback>,
    pending: VecDeque<PendingCookieFetch>,
    pumping_threads: Vec<ThreadId>,
}

#[cfg(feature = "api-26")]
static FETCH_COOKIE_STATE: LazyLock<Mutex<FetchCookieState>> = LazyLock::new(|| {
    Mutex::new(FetchCookieState {
        active: None,
        pending: VecDeque::new(),
        pumping_threads: Vec::new(),
    })
});

#[cfg(feature = "api-26")]
struct FetchPumpGuard(ThreadId);

#[cfg(feature = "api-26")]
impl Drop for FetchPumpGuard {
    fn drop(&mut self) {
        let mut state = FETCH_COOKIE_STATE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(pos) = state.pumping_threads.iter().position(|&id| id == self.0) {
            state.pumping_threads.swap_remove(pos);
        }
    }
}

#[cfg(feature = "api-26")]
fn pump_fetch_cookie_queue() {
    let me = thread::current().id();
    {
        let mut state = FETCH_COOKIE_STATE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if state.pumping_threads.contains(&me) {
            return;
        }
        state.pumping_threads.push(me);
    }
    let _guard = FetchPumpGuard(me);

    loop {
        let next = {
            let mut state = FETCH_COOKIE_STATE
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if state.active.is_some() {
                return;
            }
            let Some(next) = state.pending.pop_front() else {
                return;
            };
            state.active = Some(next.callback);
            (
                next.url,
                next.incognito,
                next.include_http_only,
                next.include_partitioned_cookies,
            )
        };
        // SAFETY: `next.0` is NUL-terminated for the duration of the FFI call and
        // `on_fetch_cookie_callback` handles completion and releases any allocated cookie string.
        unsafe {
            ohos_web_sys::OH_ArkWebCookieManager_FetchCookieAsync(
                next.0.as_ptr(),
                next.1,
                next.2,
                next.3,
                Some(on_fetch_cookie_callback),
            );
        }
    }
}

#[cfg(feature = "api-26")]
unsafe extern "C" fn on_fetch_cookie_callback(
    code: ohos_web_sys::ArkWeb_ErrorCode,
    cookie_value: *mut c_char,
) {
    let guard = OwnedArkWebString(cookie_value);
    let result = if code != ArkWeb_ErrorCode_ARKWEB_SUCCESS {
        Err(ArkWebError::NativeError {
            operation: "fetchCookieAsync",
            code,
        })
    } else if guard.0.is_null() {
        Ok(String::new())
    } else {
        Ok(unsafe { CStr::from_ptr(guard.0) }
            .to_string_lossy()
            .into_owned())
    };
    drop(guard);

    let callback = FETCH_COOKIE_STATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .active
        .take();
    if let Some(callback) = callback {
        let _ = catch_unwind(AssertUnwindSafe(|| callback(result)));
    }
    pump_fetch_cookie_queue();
}

/// Safe wrapper around `ArkWeb_CookieManagerAPI` (API 12+).
pub struct CookieManager {
    raw: Option<NonNull<ArkWeb_CookieManagerAPI>>,
}

impl CookieManager {
    /// Retrieves the native ArkWeb CookieManager API table. Must be initialized on the UI thread.
    pub fn new() -> Self {
        let ret = unsafe {
            OH_ArkWeb_GetNativeAPI(ArkWeb_NativeAPIVariantKind_ARKWEB_NATIVE_COOKIE_MANAGER)
                as *mut ArkWeb_CookieManagerAPI
        };
        #[cfg(debug_assertions)]
        assert!(
            !ret.is_null(),
            "Failed to get CookieManager API by OH_ArkWeb_GetNativeAPI"
        );
        Self {
            raw: NonNull::new(ret),
        }
    }

    /// Retrieves the native ArkWeb CookieManager API table without asserting on null.
    /// Must be initialized on the UI thread.
    pub fn try_new() -> Option<Self> {
        let ret = unsafe {
            OH_ArkWeb_GetNativeAPI(ArkWeb_NativeAPIVariantKind_ARKWEB_NATIVE_COOKIE_MANAGER)
                as *mut ArkWeb_CookieManagerAPI
        };
        NonNull::new(ret).map(|raw| Self { raw: Some(raw) })
    }

    /// Returns whether the native `ArkWeb_CookieManagerAPI` vtable was successfully resolved.
    pub fn is_available(&self) -> bool {
        self.raw.is_some()
    }

    pub fn check_member_missing(&self, member: &str) -> Result<(), ArkWebError> {
        let Some(raw) = self.raw else {
            return Err(ArkWebError::ArkWebApiMemberMissing(member.to_string()));
        };
        let ptr = raw.as_ptr();
        let present = match member {
            "fetchCookieSync" => unsafe { !ark_web_member_missing!(ptr, fetchCookieSync) },
            "configCookieSync" => unsafe { !ark_web_member_missing!(ptr, configCookieSync) },
            "existCookies" => unsafe { !ark_web_member_missing!(ptr, existCookies) },
            "clearAllCookiesSync" => unsafe { !ark_web_member_missing!(ptr, clearAllCookiesSync) },
            "clearSessionCookiesSync" => unsafe {
                !ark_web_member_missing!(ptr, clearSessionCookiesSync)
            },
            _ => return Err(ArkWebError::ArkWebApiMemberMissing(member.to_string())),
        };
        if present {
            Ok(())
        } else {
            Err(ArkWebError::ArkWebApiMemberMissing(member.to_string()))
        }
    }

    /// Synchronously fetches cookies for `url`.
    pub fn fetch_cookie_sync(
        &self,
        url: &str,
        incognito: bool,
        include_http_only: bool,
    ) -> Result<String, ArkWebError> {
        self.check_member_missing("fetchCookieSync")?;
        let raw = self
            .raw
            .ok_or_else(|| ArkWebError::ArkWebApiMemberMissing("fetchCookieSync".to_string()))?;
        let fetch = unsafe { (*raw.as_ptr()).fetchCookieSync }
            .ok_or_else(|| ArkWebError::ArkWebApiMemberMissing("fetchCookieSync".to_string()))?;
        let url = CString::new(url).map_err(|_| ArkWebError::NativeError {
            operation: "fetchCookieSync",
            code: ohos_web_sys::ArkWeb_ErrorCode_ARKWEB_INVALID_URL,
        })?;
        let mut out: *mut c_char = std::ptr::null_mut();
        // SAFETY: `url` is NUL-terminated and `out` is writable; any returned buffer
        // is freed by `OwnedArkWebString`.
        let code = unsafe { fetch(url.as_ptr(), incognito, include_http_only, &mut out) };
        let guard = OwnedArkWebString(out);
        if code != ArkWeb_ErrorCode_ARKWEB_SUCCESS {
            return Err(ArkWebError::NativeError {
                operation: "fetchCookieSync",
                code,
            });
        }
        if guard.0.is_null() {
            return Ok(String::new());
        }
        Ok(unsafe { CStr::from_ptr(guard.0) }
            .to_string_lossy()
            .into_owned())
    }

    /// Synchronously sets a cookie value for `url`.
    pub fn config_cookie_sync(
        &self,
        url: &str,
        cookie_value: &str,
        incognito: bool,
        include_http_only: bool,
    ) -> Result<(), ArkWebError> {
        self.check_member_missing("configCookieSync")?;
        let raw = self
            .raw
            .ok_or_else(|| ArkWebError::ArkWebApiMemberMissing("configCookieSync".to_string()))?;
        let config = unsafe { (*raw.as_ptr()).configCookieSync }
            .ok_or_else(|| ArkWebError::ArkWebApiMemberMissing("configCookieSync".to_string()))?;
        let url = CString::new(url).map_err(|_| ArkWebError::NativeError {
            operation: "configCookieSync",
            code: ohos_web_sys::ArkWeb_ErrorCode_ARKWEB_INVALID_URL,
        })?;
        let value = CString::new(cookie_value).map_err(|_| ArkWebError::NativeError {
            operation: "configCookieSync",
            code: ohos_web_sys::ArkWeb_ErrorCode_ARKWEB_INVALID_COOKIE_VALUE,
        })?;
        let code = unsafe { config(url.as_ptr(), value.as_ptr(), incognito, include_http_only) };
        if code == ArkWeb_ErrorCode_ARKWEB_SUCCESS {
            Ok(())
        } else {
            Err(ArkWebError::NativeError {
                operation: "configCookieSync",
                code,
            })
        }
    }

    /// Returns whether any cookies exist in the selected cookie jar.
    pub fn exist_cookies(&self, incognito: bool) -> Result<bool, ArkWebError> {
        self.check_member_missing("existCookies")?;
        let raw = self
            .raw
            .ok_or_else(|| ArkWebError::ArkWebApiMemberMissing("existCookies".to_string()))?;
        let exist = unsafe { (*raw.as_ptr()).existCookies }
            .ok_or_else(|| ArkWebError::ArkWebApiMemberMissing("existCookies".to_string()))?;
        Ok(unsafe { exist(incognito) })
    }

    /// Synchronously clears all cookies in the selected cookie jar.
    pub fn clear_all_cookies_sync(&self, incognito: bool) -> Result<(), ArkWebError> {
        self.check_member_missing("clearAllCookiesSync")?;
        let raw = self.raw.ok_or_else(|| {
            ArkWebError::ArkWebApiMemberMissing("clearAllCookiesSync".to_string())
        })?;
        let clear = unsafe { (*raw.as_ptr()).clearAllCookiesSync }.ok_or_else(|| {
            ArkWebError::ArkWebApiMemberMissing("clearAllCookiesSync".to_string())
        })?;
        unsafe { clear(incognito) };
        Ok(())
    }

    /// Synchronously clears all session cookies.
    pub fn clear_session_cookies_sync(&self) -> Result<(), ArkWebError> {
        self.check_member_missing("clearSessionCookiesSync")?;
        let raw = self.raw.ok_or_else(|| {
            ArkWebError::ArkWebApiMemberMissing("clearSessionCookiesSync".to_string())
        })?;
        let clear = unsafe { (*raw.as_ptr()).clearSessionCookiesSync }.ok_or_else(|| {
            ArkWebError::ArkWebApiMemberMissing("clearSessionCookiesSync".to_string())
        })?;
        unsafe { clear() };
        Ok(())
    }

    /// Persists all cookies to disk synchronously (API 20).
    #[cfg(feature = "api-20")]
    pub fn save_cookie_sync() -> Result<(), ArkWebError> {
        let code = unsafe { ohos_web_sys::OH_ArkWebCookieManager_SaveCookieSync() };
        if code == ArkWeb_ErrorCode_ARKWEB_SUCCESS {
            Ok(())
        } else {
            Err(ArkWebError::NativeError {
                operation: "saveCookieSync",
                code,
            })
        }
    }

    /// Persists all cookies to disk asynchronously and delivers the result to `callback`.
    ///
    /// Requires the `api-20` feature and API 20+ at runtime.
    #[cfg(feature = "api-20")]
    pub fn save_cookie_async<F>(callback: F)
    where
        F: FnOnce(Result<(), ArkWebError>) + Send + 'static,
    {
        SAVE_COOKIE_WAITERS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push_back(Box::new(callback));
        // SAFETY: `on_save_cookie_callback` pops the corresponding waiter from `SAVE_COOKIE_WAITERS`.
        unsafe {
            ohos_web_sys::OH_ArkWebCookieManager_SaveCookieAsync(Some(on_save_cookie_callback));
        }
    }

    /// Synchronously fetches cookies for `url`, optionally including first-party partitioned
    /// cookies.
    ///
    /// When called from a non-UI thread, `CookieManager` must already have been initialized on
    /// the UI thread (for example via [`ARK_WEB_COOKIE_MANAGER_API`] or [`CookieManager::try_new`]);
    /// otherwise ArkWeb returns `ARKWEB_COOKIE_MANAGER_NOT_INITIALIZED`.
    ///
    /// Requires the `api-26` feature and API 26+ at runtime.
    #[cfg(feature = "api-26")]
    pub fn fetch_cookie_sync_with_partitioned(
        url: &str,
        incognito: bool,
        include_http_only: bool,
        include_partitioned_cookies: bool,
    ) -> Result<String, ArkWebError> {
        let url = CString::new(url).map_err(|_| ArkWebError::NativeError {
            operation: "fetchCookieSync",
            code: ohos_web_sys::ArkWeb_ErrorCode_ARKWEB_INVALID_URL,
        })?;
        let mut out: *mut c_char = std::ptr::null_mut();
        // SAFETY: `url` is NUL-terminated and `out` is writable; any returned buffer
        // is freed by `OwnedArkWebString`.
        let code = unsafe {
            ohos_web_sys::OH_ArkWebCookieManager_FetchCookieSync(
                url.as_ptr(),
                incognito,
                include_http_only,
                include_partitioned_cookies,
                &mut out,
            )
        };
        let guard = OwnedArkWebString(out);
        if code != ArkWeb_ErrorCode_ARKWEB_SUCCESS {
            return Err(ArkWebError::NativeError {
                operation: "fetchCookieSync",
                code,
            });
        }
        if guard.0.is_null() {
            return Ok(String::new());
        }
        Ok(unsafe { CStr::from_ptr(guard.0) }
            .to_string_lossy()
            .into_owned())
    }

    /// Asynchronously fetches cookies for `url`, optionally including first-party partitioned
    /// cookies, and delivers the result to `callback`.
    ///
    /// Concurrent requests are serialized so each callback is guaranteed to receive the cookie
    /// string corresponding to its own URL.
    ///
    /// Requires the `api-26` feature and API 26+ at runtime.
    #[cfg(feature = "api-26")]
    pub fn fetch_cookie_async<F>(
        url: &str,
        incognito: bool,
        include_http_only: bool,
        include_partitioned_cookies: bool,
        callback: F,
    ) -> Result<(), ArkWebError>
    where
        F: FnOnce(Result<String, ArkWebError>) + Send + 'static,
    {
        let url = CString::new(url).map_err(|_| ArkWebError::NativeError {
            operation: "fetchCookieAsync",
            code: ohos_web_sys::ArkWeb_ErrorCode_ARKWEB_INVALID_URL,
        })?;
        FETCH_COOKIE_STATE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .pending
            .push_back(PendingCookieFetch {
                url,
                incognito,
                include_http_only,
                include_partitioned_cookies,
                callback: Box::new(callback),
            });
        pump_fetch_cookie_queue();
        Ok(())
    }
}

// SAFETY: `ArkWeb_CookieManagerAPI` is a static native vtable pointer.
unsafe impl Send for CookieManager {}
unsafe impl Sync for CookieManager {}

impl Default for CookieManager {
    fn default() -> Self {
        Self::new()
    }
}

pub static ARK_WEB_COOKIE_MANAGER_API: LazyLock<CookieManager> = LazyLock::new(CookieManager::new);
