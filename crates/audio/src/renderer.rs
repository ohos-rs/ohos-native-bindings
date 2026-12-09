use std::{
    cell::Cell,
    ffi::c_void,
    marker::PhantomData,
    panic::{catch_unwind, AssertUnwindSafe},
    ptr::{self, NonNull},
    sync::Mutex,
};

use ohos_audio_base_sys::OH_AudioChannelLayout;
use ohos_audio_sys as sys;

use crate::{
    error::{check_stream, AudioError, Result},
    types::{
        AudioDataCallbackResult, AudioEffectMode, DeviceChangeReason, EncodingType, InterruptMode,
        LatencyMode, PrivacyType, SampleFormat, StreamState, StreamUsage,
    },
};

#[cfg(feature = "api-23")]
use crate::types::LatencyType;
#[cfg(feature = "api-19")]
use crate::types::VolumeMode;
#[cfg(feature = "api-20")]
use crate::types::{InterruptForceType, InterruptHint};

type WriteDataFn = Box<dyn FnMut(&mut [u8]) -> AudioDataCallbackResult + Send>;
type DeviceChangeFn = Box<dyn FnMut(DeviceChangeReason) + Send>;
#[cfg(feature = "api-20")]
type InterruptFn = Box<dyn FnMut(InterruptForceType, InterruptHint) + Send>;
#[cfg(feature = "api-20")]
type ErrorFn = Box<dyn FnMut(AudioError) + Send>;

/// Unified callback table passed as a single `userData` pointer to all
/// `OH_AudioStreamBuilder_SetRenderer*Callback` functions.
///
/// OpenHarmony's `OHAudioStreamBuilder` stores a single shared `void *userData_`
/// slot for `SetRendererWriteDataCallback`, `SetRendererInterruptCallback`, and
/// `SetRendererErrorCallback` (each call overwrites the same field and
/// `Generate()` passes that single pointer to all three callbacks). Sharing one
/// heap-allocated `RendererCallbacks` across every setter prevents type-confusion
/// UB regardless of which callbacks are registered or in what order.
struct RendererCallbacks {
    write_data: Mutex<Option<WriteDataFn>>,
    device_change: Mutex<Option<DeviceChangeFn>>,
    #[cfg(feature = "api-20")]
    interrupt: Mutex<Option<InterruptFn>>,
    #[cfg(feature = "api-20")]
    error: Mutex<Option<ErrorFn>>,
}

impl RendererCallbacks {
    fn empty() -> Self {
        Self {
            write_data: Mutex::new(None),
            device_change: Mutex::new(None),
            #[cfg(feature = "api-20")]
            interrupt: Mutex::new(None),
            #[cfg(feature = "api-20")]
            error: Mutex::new(None),
        }
    }
}

fn set_slot<T>(slot: &Mutex<Option<T>>, value: T) {
    match slot.lock() {
        Ok(mut guard) => *guard = Some(value),
        Err(poisoned) => *poisoned.into_inner() = Some(value),
    }
}

unsafe extern "C" fn on_write_data_trampoline(
    _renderer: *mut sys::OH_AudioRenderer,
    user_data: *mut c_void,
    audio_data: *mut c_void,
    audio_data_size: i32,
) -> sys::OH_AudioData_Callback_Result {
    if user_data.is_null() || audio_data.is_null() || audio_data_size <= 0 {
        return AudioDataCallbackResult::Invalid.into();
    }
    let callbacks = unsafe { &*user_data.cast::<RendererCallbacks>() };
    let buffer = unsafe {
        std::slice::from_raw_parts_mut(audio_data.cast::<u8>(), audio_data_size as usize)
    };
    match catch_unwind(AssertUnwindSafe(|| {
        let Ok(mut slot) = callbacks.write_data.lock() else {
            return AudioDataCallbackResult::Invalid;
        };
        let Some(callback) = slot.as_mut() else {
            return AudioDataCallbackResult::Invalid;
        };
        match catch_unwind(AssertUnwindSafe(|| callback(buffer))) {
            Ok(res) => res,
            Err(_) => AudioDataCallbackResult::Invalid,
        }
    })) {
        Ok(res) => res.into(),
        Err(_) => AudioDataCallbackResult::Invalid.into(),
    }
}

unsafe extern "C" fn on_device_change_trampoline(
    _renderer: *mut sys::OH_AudioRenderer,
    user_data: *mut c_void,
    reason: sys::OH_AudioStream_DeviceChangeReason,
) {
    if user_data.is_null() {
        return;
    }
    let callbacks = unsafe { &*user_data.cast::<RendererCallbacks>() };
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Ok(mut slot) = callbacks.device_change.lock() else {
            return;
        };
        let Some(callback) = slot.as_mut() else {
            return;
        };
        let mapped =
            DeviceChangeReason::try_from_raw(reason).unwrap_or(DeviceChangeReason::Unknown);
        let _ = catch_unwind(AssertUnwindSafe(|| callback(mapped)));
    }));
}

#[cfg(feature = "api-20")]
unsafe extern "C" fn on_interrupt_trampoline(
    _renderer: *mut sys::OH_AudioRenderer,
    user_data: *mut c_void,
    force_type: sys::OH_AudioInterrupt_ForceType,
    hint: sys::OH_AudioInterrupt_Hint,
) {
    if user_data.is_null() {
        return;
    }
    let callbacks = unsafe { &*user_data.cast::<RendererCallbacks>() };
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Some(force) = InterruptForceType::try_from_raw(force_type) else {
            return;
        };
        let Ok(mut slot) = callbacks.interrupt.lock() else {
            return;
        };
        let Some(callback) = slot.as_mut() else {
            return;
        };
        let mapped_hint = InterruptHint::try_from_raw(hint).unwrap_or(InterruptHint::None);
        let _ = catch_unwind(AssertUnwindSafe(|| callback(force, mapped_hint)));
    }));
}

#[cfg(feature = "api-20")]
unsafe extern "C" fn on_error_trampoline(
    _renderer: *mut sys::OH_AudioRenderer,
    user_data: *mut c_void,
    error: sys::OH_AudioStream_Result,
) {
    if user_data.is_null() {
        return;
    }
    let callbacks = unsafe { &*user_data.cast::<RendererCallbacks>() };
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Ok(mut slot) = callbacks.error.lock() else {
            return;
        };
        let Some(callback) = slot.as_mut() else {
            return;
        };
        let _ = catch_unwind(AssertUnwindSafe(|| {
            callback(AudioError::InternalError(error))
        }));
    }));
}

/// Builder for configuring and generating an [`AudioRenderer`] (`@since 10/12`).
pub struct AudioStreamBuilder {
    raw: NonNull<sys::OH_AudioStreamBuilder>,
    callbacks: Option<NonNull<RendererCallbacks>>,
    _not_sync: PhantomData<Cell<()>>,
}

// SAFETY: `OH_AudioStreamBuilder` supports serialized calls across threads, and
// `RendererCallbacks` is exclusively owned here and `Send + Sync`.
unsafe impl Send for AudioStreamBuilder {}

impl AudioStreamBuilder {
    /// Creates a new renderer stream builder (`@since 10`).
    pub fn new_renderer() -> Result<Self> {
        let mut raw: *mut sys::OH_AudioStreamBuilder = ptr::null_mut();
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_Create(
                &mut raw,
                sys::OH_AudioStream_Type_AUDIOSTREAM_TYPE_RENDERER,
            )
        })?;
        let raw = NonNull::new(raw).ok_or_else(|| {
            AudioError::CommonError("OH_AudioStreamBuilder_Create returned null".into())
        })?;
        let callbacks = NonNull::from(Box::leak(Box::new(RendererCallbacks::empty())));
        Ok(Self {
            raw,
            callbacks: Some(callbacks),
            _not_sync: PhantomData,
        })
    }

    fn callbacks_ptr(&self) -> Result<NonNull<RendererCallbacks>> {
        self.callbacks
            .ok_or_else(|| AudioError::CommonError("audio stream builder is consumed".into()))
    }

    /// Sets sampling rate in Hz (for example `48000`) (`@since 10`).
    pub fn sampling_rate(&mut self, rate: i32) -> Result<&mut Self> {
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_SetSamplingRate(self.raw.as_ptr(), rate)
        })?;
        Ok(self)
    }

    /// Sets channel count (for example `1` for mono or `2` for stereo) (`@since 10`).
    pub fn channel_count(&mut self, count: i32) -> Result<&mut Self> {
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_SetChannelCount(self.raw.as_ptr(), count)
        })?;
        Ok(self)
    }

    /// Sets PCM sample format (`@since 10`).
    pub fn sample_format(&mut self, format: SampleFormat) -> Result<&mut Self> {
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_SetSampleFormat(self.raw.as_ptr(), format.into())
        })?;
        Ok(self)
    }

    /// Sets stream encoding type (`@since 10`).
    pub fn encoding_type(&mut self, encoding: EncodingType) -> Result<&mut Self> {
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_SetEncodingType(self.raw.as_ptr(), encoding.into())
        })?;
        Ok(self)
    }

    /// Sets stream latency mode (`@since 10`).
    pub fn latency_mode(&mut self, mode: LatencyMode) -> Result<&mut Self> {
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_SetLatencyMode(self.raw.as_ptr(), mode.into())
        })?;
        Ok(self)
    }

    /// Sets explicit channel layout (`@since 12`).
    pub fn channel_layout(&mut self, layout: OH_AudioChannelLayout) -> Result<&mut Self> {
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_SetChannelLayout(self.raw.as_ptr(), layout)
        })?;
        Ok(self)
    }

    /// Sets renderer usage scenario (`@since 10`).
    pub fn usage(&mut self, usage: StreamUsage) -> Result<&mut Self> {
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_SetRendererInfo(self.raw.as_ptr(), usage.into())
        })?;
        Ok(self)
    }

    /// Sets audio focus interruption mode (`@since 12`).
    pub fn interrupt_mode(&mut self, mode: InterruptMode) -> Result<&mut Self> {
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_SetRendererInterruptMode(self.raw.as_ptr(), mode.into())
        })?;
        Ok(self)
    }

    /// Sets playback capture privacy policy (`@since 12`).
    pub fn privacy(&mut self, privacy: PrivacyType) -> Result<&mut Self> {
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_SetRendererPrivacy(self.raw.as_ptr(), privacy.into())
        })?;
        Ok(self)
    }

    /// Sets preferred frame count per write callback (`@since 11`).
    pub fn frame_size_in_callback(&mut self, frames: i32) -> Result<&mut Self> {
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_SetFrameSizeInCallback(self.raw.as_ptr(), frames)
        })?;
        Ok(self)
    }

    /// Sets renderer volume mode (`@since 19`).
    #[cfg(feature = "api-19")]
    pub fn volume_mode(&mut self, mode: VolumeMode) -> Result<&mut Self> {
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_SetVolumeMode(self.raw.as_ptr(), mode.into())
        })?;
        Ok(self)
    }

    /// Registers the PCM write-data callback (`@since 12`).
    ///
    /// Ownership of `callback` transfers into the built [`AudioRenderer`] and
    /// stays alive until native renderer release completes.
    pub fn write_data_callback<F>(&mut self, callback: F) -> Result<&mut Self>
    where
        F: FnMut(&mut [u8]) -> AudioDataCallbackResult + Send + 'static,
    {
        let callbacks = self.callbacks_ptr()?;
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_SetRendererWriteDataCallback(
                self.raw.as_ptr(),
                Some(on_write_data_trampoline),
                callbacks.as_ptr().cast::<c_void>(),
            )
        })?;
        // SAFETY: `callbacks` is owned by `self` and remains alive until `build` or `Drop`.
        set_slot(
            &unsafe { callbacks.as_ref() }.write_data,
            Box::new(callback),
        );
        Ok(self)
    }

    /// Registers the output device change callback (`@since 11`).
    pub fn output_device_change_callback<F>(&mut self, callback: F) -> Result<&mut Self>
    where
        F: FnMut(DeviceChangeReason) + Send + 'static,
    {
        let callbacks = self.callbacks_ptr()?;
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_SetRendererOutputDeviceChangeCallback(
                self.raw.as_ptr(),
                Some(on_device_change_trampoline),
                callbacks.as_ptr().cast::<c_void>(),
            )
        })?;
        // SAFETY: `callbacks` is owned by `self` and remains alive until `build` or `Drop`.
        set_slot(
            &unsafe { callbacks.as_ref() }.device_change,
            Box::new(callback),
        );
        Ok(self)
    }

    /// Registers the audio interrupt callback (`@since 20`).
    #[cfg(feature = "api-20")]
    pub fn interrupt_callback<F>(&mut self, callback: F) -> Result<&mut Self>
    where
        F: FnMut(InterruptForceType, InterruptHint) + Send + 'static,
    {
        let callbacks = self.callbacks_ptr()?;
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_SetRendererInterruptCallback(
                self.raw.as_ptr(),
                Some(on_interrupt_trampoline),
                callbacks.as_ptr().cast::<c_void>(),
            )
        })?;
        // SAFETY: `callbacks` is owned by `self` and remains alive until `build` or `Drop`.
        set_slot(&unsafe { callbacks.as_ref() }.interrupt, Box::new(callback));
        Ok(self)
    }

    /// Registers the renderer error callback (`@since 20`).
    #[cfg(feature = "api-20")]
    pub fn error_callback<F>(&mut self, callback: F) -> Result<&mut Self>
    where
        F: FnMut(AudioError) + Send + 'static,
    {
        let callbacks = self.callbacks_ptr()?;
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_SetRendererErrorCallback(
                self.raw.as_ptr(),
                Some(on_error_trampoline),
                callbacks.as_ptr().cast::<c_void>(),
            )
        })?;
        // SAFETY: `callbacks` is owned by `self` and remains alive until `build` or `Drop`.
        set_slot(&unsafe { callbacks.as_ref() }.error, Box::new(callback));
        Ok(self)
    }

    /// Consumes the builder and generates an owned [`AudioRenderer`] (`@since 10`).
    pub fn build(mut self) -> Result<AudioRenderer> {
        let mut raw: *mut sys::OH_AudioRenderer = ptr::null_mut();
        check_stream(unsafe {
            sys::OH_AudioStreamBuilder_GenerateRenderer(self.raw.as_ptr(), &mut raw)
        })?;
        let raw = NonNull::new(raw).ok_or_else(|| {
            AudioError::CommonError("OH_AudioStreamBuilder_GenerateRenderer returned null".into())
        })?;
        let callbacks = self.callbacks.take();
        Ok(AudioRenderer {
            raw: Some(raw),
            callbacks,
            _not_sync: PhantomData,
        })
    }
}

impl Drop for AudioStreamBuilder {
    fn drop(&mut self) {
        let _ = unsafe { sys::OH_AudioStreamBuilder_Destroy(self.raw.as_ptr()) };
        if let Some(callbacks) = self.callbacks.take() {
            // SAFETY: `callbacks` was allocated with `Box::leak` in `new_renderer` and was not
            // transferred to an `AudioRenderer`; the native builder has already been destroyed.
            unsafe {
                drop(Box::from_raw(callbacks.as_ptr()));
            }
        }
    }
}

/// Owned native OHAudio PCM renderer stream (`@since 10/12`).
///
/// Control methods require `&mut self` to serialize native operations. Dropping
/// the renderer releases the native stream before reclaiming callback closures.
pub struct AudioRenderer {
    raw: Option<NonNull<sys::OH_AudioRenderer>>,
    callbacks: Option<NonNull<RendererCallbacks>>,
    _not_sync: PhantomData<Cell<()>>,
}

// SAFETY: `OH_AudioRenderer` supports serialized calls across threads; `&mut self`
// and `!Sync` prevent concurrent native operations, and `RendererCallbacks` is
// exclusively owned here and `Send + Sync`.
unsafe impl Send for AudioRenderer {}

impl AudioRenderer {
    fn raw(&self) -> Result<*mut sys::OH_AudioRenderer> {
        self.raw
            .map(NonNull::as_ptr)
            .ok_or_else(|| AudioError::CommonError("audio renderer is closed".into()))
    }

    /// Starts playback (`@since 10`).
    pub fn start(&mut self) -> Result<()> {
        check_stream(unsafe { sys::OH_AudioRenderer_Start(self.raw()?) })
    }

    /// Pauses playback (`@since 10`).
    pub fn pause(&mut self) -> Result<()> {
        check_stream(unsafe { sys::OH_AudioRenderer_Pause(self.raw()?) })
    }

    /// Stops playback (`@since 10`).
    pub fn stop(&mut self) -> Result<()> {
        check_stream(unsafe { sys::OH_AudioRenderer_Stop(self.raw()?) })
    }

    /// Flushes queued audio buffers (`@since 10`).
    pub fn flush(&mut self) -> Result<()> {
        check_stream(unsafe { sys::OH_AudioRenderer_Flush(self.raw()?) })
    }

    /// Returns the current lifecycle state (`@since 10`).
    pub fn state(&mut self) -> Result<StreamState> {
        let mut state = 0;
        check_stream(unsafe { sys::OH_AudioRenderer_GetCurrentState(self.raw()?, &mut state) })?;
        Ok(StreamState::try_from_raw(state).unwrap_or(StreamState::Invalid))
    }

    /// Returns the sampling rate in Hz (`@since 10`).
    pub fn sampling_rate(&mut self) -> Result<i32> {
        let mut rate = 0;
        check_stream(unsafe { sys::OH_AudioRenderer_GetSamplingRate(self.raw()?, &mut rate) })?;
        Ok(rate)
    }

    /// Returns the channel count (`@since 10`).
    pub fn channel_count(&mut self) -> Result<i32> {
        let mut count = 0;
        check_stream(unsafe { sys::OH_AudioRenderer_GetChannelCount(self.raw()?, &mut count) })?;
        Ok(count)
    }

    /// Returns the sample format (`@since 10`).
    pub fn sample_format(&mut self) -> Result<SampleFormat> {
        let mut format = 0;
        check_stream(unsafe { sys::OH_AudioRenderer_GetSampleFormat(self.raw()?, &mut format) })?;
        SampleFormat::try_from_raw(format)
            .ok_or_else(|| AudioError::CommonError(format!("unknown sample format {format}")))
    }

    /// Returns the latency mode (`@since 10`).
    pub fn latency_mode(&mut self) -> Result<LatencyMode> {
        let mut mode = 0;
        check_stream(unsafe { sys::OH_AudioRenderer_GetLatencyMode(self.raw()?, &mut mode) })?;
        LatencyMode::try_from_raw(mode)
            .ok_or_else(|| AudioError::CommonError(format!("unknown latency mode {mode}")))
    }

    /// Returns the system stream ID (`@since 10`).
    pub fn stream_id(&mut self) -> Result<u32> {
        let mut id = 0;
        check_stream(unsafe { sys::OH_AudioRenderer_GetStreamId(self.raw()?, &mut id) })?;
        Ok(id)
    }

    /// Returns the callback buffer size in frames (`@since 10`).
    pub fn frame_size_in_callback(&mut self) -> Result<i32> {
        let mut size = 0;
        check_stream(unsafe {
            sys::OH_AudioRenderer_GetFrameSizeInCallback(self.raw()?, &mut size)
        })?;
        Ok(size)
    }

    /// Returns the total frames written since stream creation (`@since 10`).
    pub fn frames_written(&mut self) -> Result<i64> {
        let mut frames = 0;
        check_stream(unsafe { sys::OH_AudioRenderer_GetFramesWritten(self.raw()?, &mut frames) })?;
        Ok(frames)
    }

    /// Sets playback volume in `0.0..=1.0` (`@since 12`).
    pub fn set_volume(&mut self, volume: f32) -> Result<()> {
        if !volume.is_finite() || !(0.0..=1.0).contains(&volume) {
            return Err(AudioError::CommonError(
                "volume must be finite and within 0.0..=1.0".into(),
            ));
        }
        check_stream(unsafe { sys::OH_AudioRenderer_SetVolume(self.raw()?, volume) })
    }

    /// Ramps playback volume to `volume` (`0.0..=1.0`) over `duration_ms` (`@since 12`).
    pub fn set_volume_with_ramp(&mut self, volume: f32, duration_ms: i32) -> Result<()> {
        if !volume.is_finite() || !(0.0..=1.0).contains(&volume) || duration_ms < 0 {
            return Err(AudioError::CommonError(
                "volume must be within 0.0..=1.0 and duration_ms >= 0".into(),
            ));
        }
        check_stream(unsafe {
            sys::OH_AudioRenderer_SetVolumeWithRamp(self.raw()?, volume, duration_ms)
        })
    }

    /// Returns the current playback volume (`@since 12`).
    pub fn volume(&mut self) -> Result<f32> {
        let mut volume = 0.0;
        check_stream(unsafe { sys::OH_AudioRenderer_GetVolume(self.raw()?, &mut volume) })?;
        Ok(volume)
    }

    /// Sets playback speed in `0.25..=4.0` (`@since 11`).
    pub fn set_speed(&mut self, speed: f32) -> Result<()> {
        if !speed.is_finite() || !(0.25..=4.0).contains(&speed) {
            return Err(AudioError::CommonError(
                "speed must be finite and within 0.25..=4.0".into(),
            ));
        }
        check_stream(unsafe { sys::OH_AudioRenderer_SetSpeed(self.raw()?, speed) })
    }

    /// Returns the current playback speed (`@since 11`).
    pub fn speed(&mut self) -> Result<f32> {
        let mut speed = 0.0;
        check_stream(unsafe { sys::OH_AudioRenderer_GetSpeed(self.raw()?, &mut speed) })?;
        Ok(speed)
    }

    /// Enables or disables silent mixing with other streams (`@since 12`).
    pub fn set_silent_mode_and_mix_with_others(&mut self, enabled: bool) -> Result<()> {
        check_stream(unsafe {
            sys::OH_AudioRenderer_SetSilentModeAndMixWithOthers(self.raw()?, enabled)
        })
    }

    /// Returns whether silent-mix mode is active (`@since 12`).
    pub fn silent_mode_and_mix_with_others(&mut self) -> Result<bool> {
        let mut enabled = false;
        check_stream(unsafe {
            sys::OH_AudioRenderer_GetSilentModeAndMixWithOthers(self.raw()?, &mut enabled)
        })?;
        Ok(enabled)
    }

    /// Sets the audio effect mode (`@since 12`).
    pub fn set_effect_mode(&mut self, mode: AudioEffectMode) -> Result<()> {
        check_stream(unsafe { sys::OH_AudioRenderer_SetEffectMode(self.raw()?, mode.into()) })
    }

    /// Returns the stream underflow count (`@since 12`).
    pub fn underflow_count(&mut self) -> Result<u32> {
        let mut count = 0;
        check_stream(unsafe { sys::OH_AudioRenderer_GetUnderflowCount(self.raw()?, &mut count) })?;
        Ok(count)
    }

    /// Queries `(frame_position, timestamp_ns)` in monotonic clock timebase (`@since 15`).
    #[cfg(feature = "api-15")]
    pub fn audio_timestamp_info(&mut self) -> Result<(i64, i64)> {
        let mut pos = 0;
        let mut ts = 0;
        check_stream(unsafe {
            sys::OH_AudioRenderer_GetAudioTimestampInfo(self.raw()?, &mut pos, &mut ts)
        })?;
        Ok((pos, ts))
    }

    /// Sets loudness gain in dB (`-90.0..=24.0`) (`@since 20`).
    #[cfg(feature = "api-20")]
    pub fn set_loudness_gain(&mut self, gain_db: f32) -> Result<()> {
        if !gain_db.is_finite() || !(-90.0..=24.0).contains(&gain_db) {
            return Err(AudioError::CommonError(
                "gain_db must be finite and within -90.0..=24.0".into(),
            ));
        }
        check_stream(unsafe { sys::OH_AudioRenderer_SetLoudnessGain(self.raw()?, gain_db) })
    }

    /// Queries the estimated output latency in milliseconds (`@since 23`).
    #[cfg(feature = "api-23")]
    pub fn latency(&mut self, latency_type: LatencyType) -> Result<i32> {
        let mut latency_ms = 0;
        check_stream(unsafe {
            sys::OH_AudioRenderer_GetLatency(self.raw()?, latency_type.into(), &mut latency_ms)
        })?;
        Ok(latency_ms)
    }

    /// Releases the native renderer and reclaims its callbacks (`@since 10`).
    pub fn close(mut self) -> Result<()> {
        self.release_inner()
    }

    fn release_inner(&mut self) -> Result<()> {
        let Some(raw) = self.raw.take() else {
            return Ok(());
        };
        let result = check_stream(unsafe { sys::OH_AudioRenderer_Release(raw.as_ptr()) });
        if result.is_ok() {
            if let Some(callbacks) = self.callbacks.take() {
                // SAFETY: `callbacks` was allocated with `Box::leak` in `new_renderer`,
                // transferred exclusively to `self`, and native renderer release succeeded.
                unsafe {
                    drop(Box::from_raw(callbacks.as_ptr()));
                }
            }
        } else {
            // Native release failed; intentionally leak callback storage rather than risking UAF.
            let _ = self.callbacks.take();
        }
        result
    }
}

impl Drop for AudioRenderer {
    fn drop(&mut self) {
        let _ = self.release_inner();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };

    use super::*;

    fn assert_send<T: Send>() {}
    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn builder_renderer_and_callbacks_satisfy_thread_bounds() {
        assert_send::<AudioStreamBuilder>();
        assert_send::<AudioRenderer>();
        assert_send_sync::<RendererCallbacks>();
    }

    #[test]
    fn shared_userdata_dispatches_all_callbacks_independently() {
        let callbacks = Box::into_raw(Box::new(RendererCallbacks::empty()));
        let user_data = callbacks.cast::<c_void>();

        let write_calls = Arc::new(AtomicUsize::new(0));
        let device_reasons = Arc::new(Mutex::new(Vec::new()));
        #[cfg(feature = "api-20")]
        let interrupts = Arc::new(Mutex::new(Vec::new()));
        #[cfg(feature = "api-20")]
        let errors = Arc::new(Mutex::new(Vec::new()));

        let write_calls_cb = Arc::clone(&write_calls);
        set_slot(
            &unsafe { &*callbacks }.write_data,
            Box::new(move |buf: &mut [u8]| {
                write_calls_cb.fetch_add(1, Ordering::SeqCst);
                buf.fill(0x5A);
                AudioDataCallbackResult::Valid
            }),
        );

        let device_reasons_cb = Arc::clone(&device_reasons);
        set_slot(
            &unsafe { &*callbacks }.device_change,
            Box::new(move |reason| {
                device_reasons_cb.lock().unwrap().push(reason);
            }),
        );

        #[cfg(feature = "api-20")]
        {
            let interrupts_cb = Arc::clone(&interrupts);
            set_slot(
                &unsafe { &*callbacks }.interrupt,
                Box::new(move |force, hint| {
                    interrupts_cb.lock().unwrap().push((force, hint));
                }),
            );

            let errors_cb = Arc::clone(&errors);
            set_slot(
                &unsafe { &*callbacks }.error,
                Box::new(move |err| {
                    errors_cb.lock().unwrap().push(err);
                }),
            );
        }

        // Simulate OpenHarmony delivering the exact same shared `userData_` pointer to every
        // trampoline regardless of registration order.
        let mut pcm = [0u8; 8];
        let res = unsafe {
            on_write_data_trampoline(
                ptr::null_mut(),
                user_data,
                pcm.as_mut_ptr().cast::<c_void>(),
                pcm.len() as i32,
            )
        };
        assert_eq!(res, AudioDataCallbackResult::Valid.into());
        assert_eq!(pcm, [0x5A; 8]);
        assert_eq!(write_calls.load(Ordering::SeqCst), 1);

        unsafe {
            on_device_change_trampoline(
                ptr::null_mut(),
                user_data,
                DeviceChangeReason::OldDeviceUnavailable.into(),
            );
        }
        assert_eq!(
            *device_reasons.lock().unwrap(),
            vec![DeviceChangeReason::OldDeviceUnavailable]
        );

        #[cfg(feature = "api-20")]
        {
            unsafe {
                on_interrupt_trampoline(
                    ptr::null_mut(),
                    user_data,
                    InterruptForceType::Force.into(),
                    InterruptHint::Pause.into(),
                );
                on_error_trampoline(
                    ptr::null_mut(),
                    user_data,
                    sys::OH_AudioStream_Result_AUDIOSTREAM_ERROR_SYSTEM,
                );
            }
            assert_eq!(
                *interrupts.lock().unwrap(),
                vec![(InterruptForceType::Force, InterruptHint::Pause)]
            );
            assert_eq!(
                *errors.lock().unwrap(),
                vec![AudioError::InternalError(
                    sys::OH_AudioStream_Result_AUDIOSTREAM_ERROR_SYSTEM
                )]
            );
        }

        unsafe {
            drop(Box::from_raw(callbacks));
        }
    }

    #[test]
    fn trampolines_guard_null_invalid_lengths_and_empty_slots() {
        let callbacks = Box::into_raw(Box::new(RendererCallbacks::empty()));
        let user_data = callbacks.cast::<c_void>();
        let mut pcm = [0u8; 4];

        // Null userData and invalid buffer lengths must return Invalid safely.
        assert_eq!(
            unsafe {
                on_write_data_trampoline(
                    ptr::null_mut(),
                    ptr::null_mut(),
                    pcm.as_mut_ptr().cast(),
                    4,
                )
            },
            AudioDataCallbackResult::Invalid.into()
        );
        assert_eq!(
            unsafe { on_write_data_trampoline(ptr::null_mut(), user_data, ptr::null_mut(), 4) },
            AudioDataCallbackResult::Invalid.into()
        );
        assert_eq!(
            unsafe {
                on_write_data_trampoline(ptr::null_mut(), user_data, pcm.as_mut_ptr().cast(), 0)
            },
            AudioDataCallbackResult::Invalid.into()
        );
        assert_eq!(
            unsafe {
                on_write_data_trampoline(ptr::null_mut(), user_data, pcm.as_mut_ptr().cast(), -4)
            },
            AudioDataCallbackResult::Invalid.into()
        );

        // Unset callback slots are safe no-ops / Invalid.
        assert_eq!(
            unsafe {
                on_write_data_trampoline(ptr::null_mut(), user_data, pcm.as_mut_ptr().cast(), 4)
            },
            AudioDataCallbackResult::Invalid.into()
        );
        unsafe {
            on_device_change_trampoline(ptr::null_mut(), ptr::null_mut(), 0);
            on_device_change_trampoline(ptr::null_mut(), user_data, 0);
            #[cfg(feature = "api-20")]
            {
                on_interrupt_trampoline(ptr::null_mut(), ptr::null_mut(), 0, 0);
                on_interrupt_trampoline(ptr::null_mut(), user_data, 0, 0);
                on_error_trampoline(ptr::null_mut(), ptr::null_mut(), 3);
                on_error_trampoline(ptr::null_mut(), user_data, 3);
            }
            drop(Box::from_raw(callbacks));
        }
    }

    #[test]
    fn trampolines_isolate_panics_without_poisoning_slots() {
        let callbacks = Box::into_raw(Box::new(RendererCallbacks::empty()));
        let user_data = callbacks.cast::<c_void>();

        let write_attempts = Arc::new(AtomicUsize::new(0));
        let write_attempts_cb = Arc::clone(&write_attempts);
        set_slot(
            &unsafe { &*callbacks }.write_data,
            Box::new(move |_buf: &mut [u8]| {
                if write_attempts_cb.fetch_add(1, Ordering::SeqCst) == 0 {
                    panic!("transient write panic");
                }
                AudioDataCallbackResult::Valid
            }),
        );

        let mut pcm = [0u8; 4];
        assert_eq!(
            unsafe {
                on_write_data_trampoline(ptr::null_mut(), user_data, pcm.as_mut_ptr().cast(), 4)
            },
            AudioDataCallbackResult::Invalid.into()
        );
        assert_eq!(
            unsafe {
                on_write_data_trampoline(ptr::null_mut(), user_data, pcm.as_mut_ptr().cast(), 4)
            },
            AudioDataCallbackResult::Valid.into()
        );

        let device_attempts = Arc::new(AtomicUsize::new(0));
        let device_attempts_cb = Arc::clone(&device_attempts);
        set_slot(
            &unsafe { &*callbacks }.device_change,
            Box::new(move |_| {
                if device_attempts_cb.fetch_add(1, Ordering::SeqCst) == 0 {
                    panic!("transient device panic");
                }
            }),
        );
        unsafe {
            on_device_change_trampoline(ptr::null_mut(), user_data, 0);
            on_device_change_trampoline(ptr::null_mut(), user_data, 0);
        }
        assert_eq!(device_attempts.load(Ordering::SeqCst), 2);

        #[cfg(feature = "api-20")]
        {
            let interrupt_attempts = Arc::new(AtomicUsize::new(0));
            let interrupt_attempts_cb = Arc::clone(&interrupt_attempts);
            set_slot(
                &unsafe { &*callbacks }.interrupt,
                Box::new(move |_, _| {
                    if interrupt_attempts_cb.fetch_add(1, Ordering::SeqCst) == 0 {
                        panic!("transient interrupt panic");
                    }
                }),
            );
            let error_attempts = Arc::new(AtomicUsize::new(0));
            let error_attempts_cb = Arc::clone(&error_attempts);
            set_slot(
                &unsafe { &*callbacks }.error,
                Box::new(move |_| {
                    if error_attempts_cb.fetch_add(1, Ordering::SeqCst) == 0 {
                        panic!("transient error panic");
                    }
                }),
            );
            unsafe {
                on_interrupt_trampoline(
                    ptr::null_mut(),
                    user_data,
                    InterruptForceType::Force.into(),
                    InterruptHint::Stop.into(),
                );
                on_interrupt_trampoline(
                    ptr::null_mut(),
                    user_data,
                    InterruptForceType::Force.into(),
                    InterruptHint::Stop.into(),
                );
                on_error_trampoline(ptr::null_mut(), user_data, 3);
                on_error_trampoline(ptr::null_mut(), user_data, 3);
            }
            assert_eq!(interrupt_attempts.load(Ordering::SeqCst), 2);
            assert_eq!(error_attempts.load(Ordering::SeqCst), 2);
        }

        unsafe {
            drop(Box::from_raw(callbacks));
        }
    }

    #[test]
    fn shared_userdata_supports_replacement_and_concurrent_dispatch() {
        let callbacks = Box::into_raw(Box::new(RendererCallbacks::empty()));
        let user_data_addr = callbacks as usize;

        let stale_hits = Arc::new(AtomicUsize::new(0));
        let stale_hits_cb = Arc::clone(&stale_hits);
        set_slot(
            &unsafe { &*callbacks }.write_data,
            Box::new(move |_| {
                stale_hits_cb.fetch_add(1, Ordering::SeqCst);
                AudioDataCallbackResult::Invalid
            }),
        );

        let write_hits = Arc::new(AtomicUsize::new(0));
        let write_hits_cb = Arc::clone(&write_hits);
        set_slot(
            &unsafe { &*callbacks }.write_data,
            Box::new(move |buf: &mut [u8]| {
                write_hits_cb.fetch_add(1, Ordering::SeqCst);
                buf[0] = 1;
                AudioDataCallbackResult::Valid
            }),
        );

        let device_hits = Arc::new(AtomicUsize::new(0));
        let device_hits_cb = Arc::clone(&device_hits);
        set_slot(
            &unsafe { &*callbacks }.device_change,
            Box::new(move |_| {
                device_hits_cb.fetch_add(1, Ordering::SeqCst);
            }),
        );

        #[cfg(feature = "api-20")]
        let interrupt_hits = Arc::new(AtomicUsize::new(0));
        #[cfg(feature = "api-20")]
        let error_hits = Arc::new(AtomicUsize::new(0));
        #[cfg(feature = "api-20")]
        {
            let interrupt_hits_cb = Arc::clone(&interrupt_hits);
            set_slot(
                &unsafe { &*callbacks }.interrupt,
                Box::new(move |_, _| {
                    interrupt_hits_cb.fetch_add(1, Ordering::SeqCst);
                }),
            );
            let error_hits_cb = Arc::clone(&error_hits);
            set_slot(
                &unsafe { &*callbacks }.error,
                Box::new(move |_| {
                    error_hits_cb.fetch_add(1, Ordering::SeqCst);
                }),
            );
        }

        const ITERATIONS: usize = 64;
        std::thread::scope(|s| {
            s.spawn(|| {
                let ptr = user_data_addr as *mut c_void;
                let mut pcm = [0u8; 4];
                for _ in 0..ITERATIONS {
                    let res = unsafe {
                        on_write_data_trampoline(ptr::null_mut(), ptr, pcm.as_mut_ptr().cast(), 4)
                    };
                    assert_eq!(res, AudioDataCallbackResult::Valid.into());
                }
            });
            s.spawn(|| {
                let ptr = user_data_addr as *mut c_void;
                for _ in 0..ITERATIONS {
                    unsafe {
                        on_device_change_trampoline(
                            ptr::null_mut(),
                            ptr,
                            DeviceChangeReason::NewDeviceAvailable.into(),
                        );
                    }
                }
            });
            #[cfg(feature = "api-20")]
            s.spawn(|| {
                let ptr = user_data_addr as *mut c_void;
                for _ in 0..ITERATIONS {
                    unsafe {
                        on_interrupt_trampoline(
                            ptr::null_mut(),
                            ptr,
                            InterruptForceType::Share.into(),
                            InterruptHint::Duck.into(),
                        );
                        on_error_trampoline(
                            ptr::null_mut(),
                            ptr,
                            sys::OH_AudioStream_Result_AUDIOSTREAM_ERROR_SYSTEM,
                        );
                    }
                }
            });
        });

        assert_eq!(stale_hits.load(Ordering::SeqCst), 0);
        assert_eq!(write_hits.load(Ordering::SeqCst), ITERATIONS);
        assert_eq!(device_hits.load(Ordering::SeqCst), ITERATIONS);
        #[cfg(feature = "api-20")]
        {
            assert_eq!(interrupt_hits.load(Ordering::SeqCst), ITERATIONS);
            assert_eq!(error_hits.load(Ordering::SeqCst), ITERATIONS);
        }

        unsafe {
            drop(Box::from_raw(callbacks));
        }
    }

    #[cfg(feature = "api-20")]
    #[test]
    #[ignore = "requires an OpenHarmony app process with OHAudio binder access"]
    fn live_renderer_with_all_callbacks_writes_pcm_without_spurious_errors() {
        use std::time::{Duration, Instant};

        let write_calls = Arc::new(AtomicUsize::new(0));
        let error_calls = Arc::new(AtomicUsize::new(0));

        let mut builder = AudioStreamBuilder::new_renderer().expect("new_renderer");
        builder
            .sampling_rate(48_000)
            .expect("sampling_rate")
            .channel_count(2)
            .expect("channel_count")
            .sample_format(SampleFormat::F32Le)
            .expect("sample_format")
            .encoding_type(EncodingType::Raw)
            .expect("encoding_type")
            .usage(StreamUsage::Music)
            .expect("usage")
            .latency_mode(LatencyMode::Normal)
            .expect("latency_mode");

        // Register write_data BEFORE interrupt and error callbacks so any
        // shared-userData overwrite in OHAudioStreamBuilder would immediately
        // misroute write callbacks into error_callback.
        let write_calls_cb = Arc::clone(&write_calls);
        builder
            .write_data_callback(move |bytes| {
                bytes.fill(0);
                write_calls_cb.fetch_add(1, Ordering::SeqCst);
                AudioDataCallbackResult::Valid
            })
            .expect("write_data_callback")
            .output_device_change_callback(|_| {})
            .expect("output_device_change_callback")
            .interrupt_callback(|_, _| {})
            .expect("interrupt_callback");

        let error_calls_cb = Arc::clone(&error_calls);
        builder
            .error_callback(move |_| {
                error_calls_cb.fetch_add(1, Ordering::SeqCst);
            })
            .expect("error_callback");

        let mut renderer = builder.build().expect("build");
        renderer.start().expect("start");

        let deadline = Instant::now() + Duration::from_secs(2);
        while write_calls.load(Ordering::SeqCst) < 3 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }

        renderer.stop().expect("stop");
        renderer.close().expect("close");

        assert!(
            write_calls.load(Ordering::SeqCst) >= 3,
            "expected >=3 write callbacks, got {}",
            write_calls.load(Ordering::SeqCst)
        );
        assert_eq!(
            error_calls.load(Ordering::SeqCst),
            0,
            "spurious error_callback invoked during live write"
        );
    }
}
