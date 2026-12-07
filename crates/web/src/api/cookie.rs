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

fn decode_cookie_result(
    operation: &'static str,
    code: u32,
    raw: *const c_char,
) -> Result<String, ArkWebError> {
    if code != ArkWeb_ErrorCode_ARKWEB_SUCCESS {
        return Err(ArkWebError::NativeError { operation, code });
    }
    if raw.is_null() {
        return Ok(String::new());
    }
    // SAFETY: `raw` is non-null and NUL-terminated for the duration of this call.
    Ok(unsafe { CStr::from_ptr(raw) }
        .to_string_lossy()
        .into_owned())
}

#[cfg(feature = "api-20")]
type SaveCookieCallback = Box<dyn FnOnce(Result<(), ArkWebError>) + Send + 'static>;

#[cfg(feature = "api-20")]
struct SaveCookieQueue {
    waiters: Mutex<VecDeque<SaveCookieCallback>>,
}

#[cfg(feature = "api-20")]
impl SaveCookieQueue {
    fn new() -> Self {
        Self {
            waiters: Mutex::new(VecDeque::new()),
        }
    }

    fn push(&self, callback: SaveCookieCallback) {
        let mut guard = self
            .waiters
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.push_back(callback);
    }

    fn complete(&self, code: u32) {
        let result = if code == ArkWeb_ErrorCode_ARKWEB_SUCCESS {
            Ok(())
        } else {
            Err(ArkWebError::NativeError {
                operation: "saveCookieAsync",
                code,
            })
        };
        let callback = {
            let mut guard = self
                .waiters
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            guard.pop_front()
        };
        if let Some(callback) = callback {
            let _ = catch_unwind(AssertUnwindSafe(|| callback(result)));
        }
    }
}

#[cfg(feature = "api-20")]
static SAVE_COOKIE_QUEUE: LazyLock<SaveCookieQueue> = LazyLock::new(SaveCookieQueue::new);

#[cfg(feature = "api-20")]
unsafe extern "C" fn on_save_cookie_callback(code: ohos_web_sys::ArkWeb_ErrorCode) {
    SAVE_COOKIE_QUEUE.complete(code);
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
struct FetchCookieQueueState {
    active: Option<FetchCookieCallback>,
    pending: VecDeque<PendingCookieFetch>,
    pumping_threads: Vec<ThreadId>,
}

/// Serializes `OH_ArkWebCookieManager_FetchCookieAsync` calls because its C callback has no
/// `userData` pointer. Keeping at most one native request in flight guarantees each callback
/// receives the cookie string for its own URL, even if another request fails synchronously.
#[cfg(feature = "api-26")]
struct FetchCookieQueue {
    state: Mutex<FetchCookieQueueState>,
}

#[cfg(feature = "api-26")]
struct FetchPumpGuard<'a> {
    queue: &'a FetchCookieQueue,
    thread: ThreadId,
}

#[cfg(feature = "api-26")]
impl Drop for FetchPumpGuard<'_> {
    fn drop(&mut self) {
        let mut state = self
            .queue
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(pos) = state
            .pumping_threads
            .iter()
            .position(|&id| id == self.thread)
        {
            state.pumping_threads.swap_remove(pos);
        }
    }
}

#[cfg(feature = "api-26")]
impl FetchCookieQueue {
    fn new() -> Self {
        Self {
            state: Mutex::new(FetchCookieQueueState {
                active: None,
                pending: VecDeque::new(),
                pumping_threads: Vec::new(),
            }),
        }
    }

    fn enqueue<D>(&self, request: PendingCookieFetch, dispatch: D)
    where
        D: Fn(&CString, bool, bool, bool),
    {
        {
            let mut state = self
                .state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            state.pending.push_back(request);
        }
        self.pump(dispatch);
    }

    fn complete<D>(&self, result: Result<String, ArkWebError>, dispatch: D)
    where
        D: Fn(&CString, bool, bool, bool),
    {
        let callback = {
            let mut state = self
                .state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            state.active.take()
        };
        if let Some(callback) = callback {
            let _ = catch_unwind(AssertUnwindSafe(|| callback(result)));
        }
        self.pump(dispatch);
    }

    fn pump<D>(&self, dispatch: D)
    where
        D: Fn(&CString, bool, bool, bool),
    {
        let me = thread::current().id();
        {
            let mut state = self
                .state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if state.pumping_threads.contains(&me) {
                return;
            }
            state.pumping_threads.push(me);
        }
        let _guard = FetchPumpGuard {
            queue: self,
            thread: me,
        };

        loop {
            let next = {
                let mut state = self
                    .state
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
            dispatch(&next.0, next.1, next.2, next.3);
        }
    }
}

#[cfg(feature = "api-26")]
static FETCH_COOKIE_QUEUE: LazyLock<FetchCookieQueue> = LazyLock::new(FetchCookieQueue::new);

#[cfg(feature = "api-26")]
fn dispatch_native_fetch_cookie(
    url: &CString,
    incognito: bool,
    include_http_only: bool,
    include_partitioned_cookies: bool,
) {
    // SAFETY: `url` is NUL-terminated for the duration of the FFI call and
    // `on_fetch_cookie_callback` handles completion and releases any allocated cookie string.
    unsafe {
        ohos_web_sys::OH_ArkWebCookieManager_FetchCookieAsync(
            url.as_ptr(),
            incognito,
            include_http_only,
            include_partitioned_cookies,
            Some(on_fetch_cookie_callback),
        );
    }
}

#[cfg(feature = "api-26")]
unsafe extern "C" fn on_fetch_cookie_callback(
    code: ohos_web_sys::ArkWeb_ErrorCode,
    cookie_value: *mut c_char,
) {
    let guard = OwnedArkWebString(cookie_value);
    let result = decode_cookie_result("fetchCookieAsync", code, guard.0);
    drop(guard);
    FETCH_COOKIE_QUEUE.complete(result, dispatch_native_fetch_cookie);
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
        decode_cookie_result("fetchCookieSync", code, guard.0)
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
        SAVE_COOKIE_QUEUE.push(Box::new(callback));
        // SAFETY: `on_save_cookie_callback` pops the corresponding waiter from `SAVE_COOKIE_QUEUE`.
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
        decode_cookie_result("fetchCookieSync", code, guard.0)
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
        FETCH_COOKIE_QUEUE.enqueue(
            PendingCookieFetch {
                url,
                incognito,
                include_http_only,
                include_partitioned_cookies,
                callback: Box::new(callback),
            },
            dispatch_native_fetch_cookie,
        );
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_cookie_result_handles_ok_null_and_error() {
        let value = CString::new("a=1; b=2").unwrap();
        assert_eq!(
            decode_cookie_result(
                "fetchCookieSync",
                ArkWeb_ErrorCode_ARKWEB_SUCCESS,
                value.as_ptr()
            )
            .unwrap(),
            "a=1; b=2"
        );
        assert_eq!(
            decode_cookie_result(
                "fetchCookieSync",
                ArkWeb_ErrorCode_ARKWEB_SUCCESS,
                std::ptr::null()
            )
            .unwrap(),
            ""
        );
        let err = decode_cookie_result(
            "fetchCookieSync",
            ohos_web_sys::ArkWeb_ErrorCode_ARKWEB_INVALID_URL,
            std::ptr::null(),
        )
        .unwrap_err();
        assert!(matches!(
            err,
            ArkWebError::NativeError {
                operation: "fetchCookieSync",
                code
            } if code == ohos_web_sys::ArkWeb_ErrorCode_ARKWEB_INVALID_URL
        ));
    }

    #[cfg(feature = "api-20")]
    #[test]
    fn save_cookie_queue_delivers_fifo_and_isolates_panics() {
        use std::sync::Arc;

        let queue = SaveCookieQueue::new();
        let outcomes = Arc::new(Mutex::new(Vec::new()));

        queue.push(Box::new(|_| panic!("user callback panic")));
        let out1 = Arc::clone(&outcomes);
        queue.push(Box::new(move |res| {
            out1.lock().unwrap().push(res.is_ok());
        }));
        let out2 = Arc::clone(&outcomes);
        queue.push(Box::new(move |res| {
            out2.lock().unwrap().push(res.is_ok());
        }));

        queue.complete(ArkWeb_ErrorCode_ARKWEB_SUCCESS);
        queue.complete(ArkWeb_ErrorCode_ARKWEB_SUCCESS);
        queue.complete(ohos_web_sys::ArkWeb_ErrorCode_ARKWEB_COOKIE_SAVE_FAILED);

        assert_eq!(*outcomes.lock().unwrap(), vec![true, false]);
    }

    #[cfg(feature = "api-26")]
    #[test]
    fn fetch_cookie_queue_serializes_async_and_sync_and_reentrant_requests() {
        use std::sync::Arc;

        let queue = Arc::new(FetchCookieQueue::new());
        let dispatched = Arc::new(Mutex::new(Vec::<String>::new()));
        let received = Arc::new(Mutex::new(Vec::<(String, String)>::new()));

        let d1 = Arc::clone(&dispatched);
        let record_dispatch = move |url: &CString, _: bool, _: bool, _: bool| {
            d1.lock().unwrap().push(url.to_string_lossy().into_owned());
        };

        let r1 = Arc::clone(&received);
        queue.enqueue(
            PendingCookieFetch {
                url: CString::new("https://a.example").unwrap(),
                incognito: false,
                include_http_only: true,
                include_partitioned_cookies: false,
                callback: Box::new(move |res| {
                    r1.lock().unwrap().push(("a".into(), res.unwrap()));
                }),
            },
            &record_dispatch,
        );

        let r2 = Arc::clone(&received);
        queue.enqueue(
            PendingCookieFetch {
                url: CString::new("https://b.example").unwrap(),
                incognito: true,
                include_http_only: false,
                include_partitioned_cookies: true,
                callback: Box::new(move |res| {
                    r2.lock().unwrap().push(("b".into(), res.unwrap()));
                }),
            },
            &record_dispatch,
        );

        // Only the first request is dispatched while in flight.
        assert_eq!(*dispatched.lock().unwrap(), vec!["https://a.example"]);

        // Completing the first dispatches the second.
        queue.complete(Ok("cookie-a".into()), &record_dispatch);
        assert_eq!(
            *dispatched.lock().unwrap(),
            vec!["https://a.example", "https://b.example"]
        );

        // Completing the second with a panicking third queued still drains cleanly.
        let r3 = Arc::clone(&received);
        queue.enqueue(
            PendingCookieFetch {
                url: CString::new("https://c.example").unwrap(),
                incognito: false,
                include_http_only: false,
                include_partitioned_cookies: false,
                callback: Box::new(|_| panic!("boom")),
            },
            &record_dispatch,
        );
        queue.enqueue(
            PendingCookieFetch {
                url: CString::new("https://d.example").unwrap(),
                incognito: false,
                include_http_only: false,
                include_partitioned_cookies: false,
                callback: Box::new(move |res| {
                    r3.lock().unwrap().push(("d".into(), res.unwrap()));
                }),
            },
            &record_dispatch,
        );

        queue.complete(Ok("cookie-b".into()), &record_dispatch);
        queue.complete(Ok("cookie-c".into()), &record_dispatch);
        queue.complete(Ok("cookie-d".into()), &record_dispatch);

        assert_eq!(
            *received.lock().unwrap(),
            vec![
                ("a".into(), "cookie-a".into()),
                ("b".into(), "cookie-b".into()),
                ("d".into(), "cookie-d".into()),
            ]
        );

        // Synchronous completion + reentrant enqueue stays iterative with O(1) stack.
        let sync_queue = Arc::new(FetchCookieQueue::new());
        let sync_results = Arc::new(Mutex::new(Vec::<String>::new()));

        let sq_for_dispatch = Arc::clone(&sync_queue);
        let sync_dispatch = move |url: &CString, _: bool, _: bool, _: bool| {
            let text = url.to_string_lossy().into_owned();
            sq_for_dispatch.complete(Ok(format!("val:{text}")), |_, _, _, _| {
                unreachable!("outer pump should drain iteratively");
            });
        };

        let sq_reentrant = Arc::clone(&sync_queue);
        let sr1 = Arc::clone(&sync_results);
        let sr2 = Arc::clone(&sync_results);
        let dispatch_reentrant = sync_dispatch.clone();
        sync_queue.enqueue(
            PendingCookieFetch {
                url: CString::new("https://sync-1").unwrap(),
                incognito: false,
                include_http_only: false,
                include_partitioned_cookies: false,
                callback: Box::new(move |res| {
                    sr1.lock().unwrap().push(res.unwrap());
                    sq_reentrant.enqueue(
                        PendingCookieFetch {
                            url: CString::new("https://sync-2").unwrap(),
                            incognito: false,
                            include_http_only: false,
                            include_partitioned_cookies: false,
                            callback: Box::new(move |res| {
                                sr2.lock().unwrap().push(res.unwrap());
                            }),
                        },
                        &dispatch_reentrant,
                    );
                }),
            },
            &sync_dispatch,
        );

        assert_eq!(
            *sync_results.lock().unwrap(),
            vec!["val:https://sync-1", "val:https://sync-2"]
        );
    }
}
