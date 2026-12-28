use crate::{
    error::check, sys, LocationError, LocationInfo, PowerConsumptionScene, Result, UseScene,
};
use std::collections::HashMap;
use std::ffi::c_void;
use std::fmt;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr::NonNull;
use std::sync::{Arc, LazyLock, Mutex};

type Callback = Arc<dyn Fn(&LocationInfo) + Send + Sync>;

// A queued callback may outlive StopLocating. Pass a non-reusable ID as
// userData, never a pointer into Rust state. Clone under lock, invoke outside.
#[derive(Default)]
struct Registry {
    last_id: usize,
    callbacks: HashMap<usize, Callback>,
}

static REGISTRY: LazyLock<Mutex<Registry>> = LazyLock::new(Mutex::default);

fn remove(id: usize) -> Option<Callback> {
    REGISTRY.lock().unwrap().callbacks.remove(&id)
}

unsafe extern "C" fn on_location(location: *mut sys::Location_Info, user_data: *mut c_void) {
    if let Err(payload) = catch_unwind(AssertUnwindSafe(|| {
        let Some(raw) = NonNull::new(location) else {
            return;
        };
        let callback = REGISTRY
            .lock()
            .unwrap()
            .callbacks
            .get(&user_data.addr())
            .cloned();
        if let Some(callback) = callback {
            let info = LocationInfo::new(raw);
            callback(&info);
        }
    })) {
        // Even the destructor of a panic payload can panic across the ABI.
        std::mem::forget(payload);
    }
}

/// Owned configuration used to start a locating subscription.
pub struct LocationRequestConfig(NonNull<sys::Location_RequestConfig>);

// SAFETY: `Location_RequestConfig` is exclusively owned here; `&mut self` and
// `!Sync` serialize all native calls across threads.
unsafe impl Send for LocationRequestConfig {}

impl LocationRequestConfig {
    /// Allocate a new native locating request configuration.
    pub fn new() -> Result<Self> {
        NonNull::new(unsafe { sys::OH_Location_CreateRequestConfig() })
            .map(Self)
            .ok_or(LocationError::InvalidOutput("null request config"))
    }

    /// Set the use scenario. Takes precedence over [`Self::set_power_consumption_scene`].
    pub fn set_use_scene(&mut self, scene: UseScene) -> &mut Self {
        unsafe { sys::OH_LocationRequestConfig_SetUseScene(self.0.as_ptr(), scene.into()) };
        self
    }

    /// Set the power consumption scenario when no use scene is configured.
    pub fn set_power_consumption_scene(&mut self, scene: PowerConsumptionScene) -> &mut Self {
        unsafe {
            sys::OH_LocationRequestConfig_SetPowerConsumptionScene(self.0.as_ptr(), scene.into())
        };
        self
    }

    /// Set the locating reporting interval in seconds (must be at least `1`).
    pub fn set_interval(&mut self, seconds: i32) -> Result<&mut Self> {
        if seconds < 1 {
            return Err(LocationError::InvalidInterval(seconds));
        }
        unsafe { sys::OH_LocationRequestConfig_SetInterval(self.0.as_ptr(), seconds) };
        Ok(self)
    }

    /// Start locating and deliver location updates to `callback`.
    ///
    /// Requires `ohos.permission.APPROXIMATELY_LOCATION`. The callback may run
    /// on a native thread. On failure, the request configuration is destroyed
    /// and the callback is unregistered.
    pub fn start(
        self,
        callback: impl Fn(&LocationInfo) + Send + Sync + 'static,
    ) -> Result<LocationSubscription> {
        let id = {
            let mut registry = REGISTRY.lock().unwrap();
            let id = registry
                .last_id
                .checked_add(1)
                .ok_or(LocationError::ObserverIdExhausted)?;
            registry.last_id = id;
            registry.callbacks.insert(id, Arc::new(callback));
            id
        };

        unsafe {
            sys::OH_LocationRequestConfig_SetCallback(
                self.0.as_ptr(),
                Some(on_location),
                std::ptr::without_provenance_mut(id),
            );
        }

        if let Err(err) = check(unsafe { sys::OH_Location_StartLocating(self.0.as_ptr()) }) {
            let callback = remove(id);
            drop(self);
            drop(callback);
            return Err(err);
        }

        let config = std::mem::ManuallyDrop::new(self).0;
        Ok(LocationSubscription {
            config,
            id,
            stopped: false,
        })
    }
}

impl Drop for LocationRequestConfig {
    fn drop(&mut self) {
        unsafe { sys::OH_Location_DestroyRequestConfig(self.0.as_ptr()) };
    }
}

impl fmt::Debug for LocationRequestConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LocationRequestConfig")
            .finish_non_exhaustive()
    }
}

/// Active locating subscription.
///
/// Dropping this handle stops locating. Call [`Self::try_stop`] to retry on
/// failure without losing ownership, or [`Self::stop`] to consume the handle
/// and inspect the native status. An in-flight callback may finish after
/// stopping.
#[must_use = "dropping the subscription stops locating"]
pub struct LocationSubscription {
    config: NonNull<sys::Location_RequestConfig>,
    id: usize,
    stopped: bool,
}

// SAFETY: `LocationSubscription` exclusively owns its `Location_RequestConfig`
// handle and callback lookup is synchronized through `REGISTRY`; `&mut self`
// and `!Sync` serialize stop and drop across threads.
unsafe impl Send for LocationSubscription {}

impl LocationSubscription {
    /// Attempt to stop locating without consuming this handle.
    ///
    /// If `OH_Location_StopLocating` fails, the subscription remains intact so
    /// the caller can retry later without leaking the native configuration.
    /// Subsequent calls after a successful stop return `Ok(())`.
    pub fn try_stop(&mut self) -> Result<()> {
        if self.stopped {
            return Ok(());
        }
        check(unsafe { sys::OH_Location_StopLocating(self.config.as_ptr()) })?;
        self.stopped = true;
        let callback = remove(self.id);
        unsafe { sys::OH_Location_DestroyRequestConfig(self.config.as_ptr()) };
        drop(callback);
        Ok(())
    }

    /// Stop locating, consume this handle, and report the native status.
    ///
    /// If stopping fails, dropping the handle performs one best-effort stop
    /// attempt and retains the underlying `Location_RequestConfig` rather than
    /// destroying it if `OH_Location_StopLocating` still fails.
    pub fn stop(mut self) -> Result<()> {
        self.try_stop()
    }
}

impl Drop for LocationSubscription {
    fn drop(&mut self) {
        if self.stopped {
            return;
        }
        self.stopped = true;
        let callback = remove(self.id);
        if check(unsafe { sys::OH_Location_StopLocating(self.config.as_ptr()) }).is_ok() {
            unsafe { sys::OH_Location_DestroyRequestConfig(self.config.as_ptr()) };
        }
        drop(callback);
    }
}

impl fmt::Debug for LocationSubscription {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LocationSubscription")
            .field("id", &self.id)
            .field("stopped", &self.stopped)
            .finish_non_exhaustive()
    }
}
