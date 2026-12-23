use crate::{error::check, sys, value::copy_pairs, Preferences, PreferencesError, Result, Value};
use std::collections::HashMap;
use std::ffi::{c_void, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, LazyLock, Mutex};

type Callback = Arc<dyn Fn(Result<Vec<(String, Value)>>) + Send + Sync>;

// A queued callback may outlive unregistration. Pass a non-reusable ID as
// context, never a pointer into Rust state. Clone under lock, invoke outside.
#[derive(Default)]
struct Registry {
    last_id: usize,
    callbacks: HashMap<usize, Callback>,
}

static REGISTRY: LazyLock<Mutex<Registry>> = LazyLock::new(Mutex::default);

fn remove(id: usize) {
    let callback = REGISTRY.lock().unwrap().callbacks.remove(&id);
    drop(callback);
}

unsafe extern "C" fn on_change(
    context: *mut c_void,
    pairs: *const sys::OH_PreferencesPair,
    count: u32,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let callback = REGISTRY
            .lock()
            .unwrap()
            .callbacks
            .get(&context.addr())
            .cloned();
        if let Some(callback) = callback {
            callback(unsafe { copy_pairs(pairs, count) });
        }
    }));
}

#[derive(Clone, Copy)]
enum Kind {
    Local,
    #[cfg(feature = "api-23")]
    MultiProcess,
}

/// Keeps a change observer registered. An in-flight callback may finish after removal.
#[must_use = "dropping the subscription unregisters the observer"]
pub struct Subscription<'a> {
    store: &'a Preferences,
    id: usize,
    kind: Kind,
}

impl Preferences {
    /// Observe changes to the specified keys. The callback can run on a native thread.
    pub fn observe(
        &self,
        keys: &[&str],
        callback: impl Fn(Result<Vec<(String, Value)>>) + Send + Sync + 'static,
    ) -> Result<Subscription<'_>> {
        let count = u32::try_from(keys.len()).map_err(|_| PreferencesError::TooManyElements)?;
        let keys = keys
            .iter()
            .map(|&k| CString::new(k))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let mut pointers: Vec<_> = keys.iter().map(|key| key.as_ptr()).collect();
        self.subscribe(Kind::Local, Arc::new(callback), |context| unsafe {
            sys::OH_Preferences_RegisterDataObserver(
                self.0.as_ptr(),
                context,
                Some(on_change),
                pointers.as_mut_ptr(),
                count,
            )
        })
    }

    /// Register the API 23 multi-process change observer.
    #[cfg(feature = "api-23")]
    pub fn observe_multi_process(
        &self,
        callback: impl Fn(Result<Vec<(String, Value)>>) + Send + Sync + 'static,
    ) -> Result<Subscription<'_>> {
        self.subscribe(Kind::MultiProcess, Arc::new(callback), |context| unsafe {
            sys::OH_Preferences_RegisterMultiProcessDataObserver(
                self.0.as_ptr(),
                context,
                Some(on_change),
            )
        })
    }

    fn subscribe(
        &self,
        kind: Kind,
        callback: Callback,
        register: impl FnOnce(*mut c_void) -> i32,
    ) -> Result<Subscription<'_>> {
        let id = {
            let mut registry = REGISTRY.lock().unwrap();
            let id = registry
                .last_id
                .checked_add(1)
                .ok_or(PreferencesError::ObserverIdExhausted)?;
            registry.last_id = id;
            registry.callbacks.insert(id, callback);
            id
        };
        if let Err(err) = check(register(std::ptr::without_provenance_mut(id))) {
            remove(id);
            return Err(err);
        }
        Ok(Subscription {
            store: self,
            id,
            kind,
        })
    }
}

impl Subscription<'_> {
    /// Stop delivery and report the native unregistration status.
    pub fn unsubscribe(self) -> Result<()> {
        std::mem::ManuallyDrop::new(self).unregister()
    }

    fn unregister(&self) -> Result<()> {
        remove(self.id);
        let raw = self.store.0.as_ptr();
        let context = std::ptr::without_provenance_mut(self.id);
        check(unsafe {
            match self.kind {
                // Zero keys removes all registrations for this context. Some
                // releases require a non-null keys pointer even with count 0.
                Kind::Local => sys::OH_Preferences_UnregisterDataObserver(
                    raw,
                    context,
                    Some(on_change),
                    &mut std::ptr::null(),
                    0,
                ),
                #[cfg(feature = "api-23")]
                Kind::MultiProcess => sys::OH_Preferences_UnregisterMultiProcessDataObserver(
                    raw,
                    context,
                    Some(on_change),
                ),
            }
        })
    }
}

impl Drop for Subscription<'_> {
    fn drop(&mut self) {
        let _ = self.unregister();
    }
}
