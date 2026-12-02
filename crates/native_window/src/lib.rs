use libc::pollfd;
use ohos_native_window_sys::{
    NativeWindow as NativeWindowRaw, OHNativeWindowBuffer as OHNativeWindowBufferRaw,
    OH_NativeWindow_CreateNativeWindowFromSurfaceId, OH_NativeWindow_GetSurfaceId,
    OH_NativeWindow_NativeObjectReference, OH_NativeWindow_NativeObjectUnreference,
    OH_NativeWindow_NativeWindowAbortBuffer, OH_NativeWindow_NativeWindowFlushBuffer,
    OH_NativeWindow_NativeWindowHandleOpt, OH_NativeWindow_NativeWindowRequestBuffer, Region_Rect,
};
use std::{
    mem::MaybeUninit,
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        raw::c_void,
    },
    ptr::NonNull,
};

/// Flush damage rectangle passed to `OH_NativeWindow_NativeWindowFlushBuffer`.
///
/// OpenHarmony native window damage coordinates use a bottom-left origin (`y = 0` is the bottom
/// edge of the buffer). Use [`region_from_top_left`] to convert top-left pixel coordinates.
pub type Region = Region_Rect;

/// Converts a top-left pixel rectangle `(x, y, w, h)` within a surface of `surface_height` pixels
/// into an OpenHarmony flush [`Region`] (whose `y` origin is the bottom-left edge of the buffer).
///
/// Returns `None` if `x < 0`, `y < 0`, `w == 0`, `h == 0`, or the rectangle exceeds
/// `surface_height` or `i32::MAX`.
pub fn region_from_top_left(
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    surface_height: usize,
) -> Option<Region> {
    if x < 0 || y < 0 || w == 0 || h == 0 {
        return None;
    }
    let top = usize::try_from(y).ok()?;
    let height = usize::try_from(h).ok()?;
    let bottom_from_top = top.checked_add(height)?;
    let bottom_y = surface_height.checked_sub(bottom_from_top)?;
    let gl_y = i32::try_from(bottom_y).ok()?;
    Some(Region { x, y: gl_y, w, h })
}

mod error;
mod operation;

pub use error::*;
pub use ohos_native_buffer_binding::*;
pub use operation::*;

pub struct NativeWindow {
    window: NonNull<NativeWindowRaw>,
}

impl NativeWindow {
    /// Create a new `NativeWindow` from a raw pointer and add a reference to it.
    pub fn clone_from_ptr(window: *mut c_void) -> Self {
        #[cfg(debug_assertions)]
        assert!(!window.is_null(), "The window pointer must not be null.");

        let ret = unsafe { OH_NativeWindow_NativeObjectReference(window) };
        assert_eq!(ret, 0, "OH_NativeWindow_NativeObjectReference failed");

        unsafe {
            NativeWindow {
                window: NonNull::new_unchecked(window as *mut NativeWindowRaw),
            }
        }
    }

    /// Acquires an owned native reference from a borrowed producer window.
    ///
    /// # Safety
    /// The pointer must identify a live SDK native window for this call. Its
    /// producer surface has a separate lifetime: retain that producer owner
    /// until all users of the returned window have completed.
    pub unsafe fn retain_from_ptr(window: NonNull<c_void>) -> Result<Self, NativeWindowError> {
        // SAFETY: caller proves the borrowed pointer remains live while retained.
        let status = unsafe { OH_NativeWindow_NativeObjectReference(window.as_ptr()) };
        if status != 0 {
            return Err(NativeWindowError::InternalError(status));
        }
        Ok(Self {
            window: window.cast(),
        })
    }

    /// Create a `NativeWindow` from the `surfaceId` of a surface that was
    /// created in this process, e.g. the one reported by
    /// `XComponentController::onSurfaceCreated`.
    ///
    /// The creation hands out one owned reference, released on drop.
    pub fn from_surface_id(surface_id: u64) -> Result<Self, NativeWindowError> {
        let mut window: *mut NativeWindowRaw = std::ptr::null_mut();
        let ret =
            unsafe { OH_NativeWindow_CreateNativeWindowFromSurfaceId(surface_id, &mut window) };
        if ret != 0 {
            return Err(NativeWindowError::InternalError(ret));
        }

        let Some(window) = NonNull::new(window) else {
            return Err(NativeWindowError::InternalError(-1));
        };
        Ok(Self { window })
    }

    /// The raw window pointer. It stays valid as long as this object has not
    /// been dropped and the underlying surface has not been destroyed.
    pub fn raw(&self) -> *mut NativeWindowRaw {
        self.window.as_ptr()
    }

    /// Returns the surface ID associated with this native window.
    ///
    /// The returned ID can be passed to APIs that associate work with this
    /// window, such as `OH_NativeVSync_Create_ForAssociatedWindow`.
    pub fn surface_id(&self) -> Result<u64, NativeWindowError> {
        let mut surface_id = 0_u64;
        let ret = unsafe { OH_NativeWindow_GetSurfaceId(self.window.as_ptr(), &mut surface_id) };
        if ret != 0 {
            return Err(NativeWindowError::InternalError(ret));
        }
        if surface_id == 0 {
            return Err(NativeWindowError::InternalError(-1));
        }
        Ok(surface_id)
    }

    pub fn set_buffer_geometry(&self, width: i32, height: i32) -> Result<(), NativeWindowError> {
        let ret = unsafe {
            OH_NativeWindow_NativeWindowHandleOpt(
                self.window.as_ptr(),
                Operation::SetBufferGeometry.into_i32(),
                width,
                height,
            )
        };
        if ret != 0 {
            return Err(NativeWindowError::InternalError(ret));
        }
        Ok(())
    }

    /// Queries the pixel format currently configured on this native window (`GET_FORMAT`).
    pub fn format(&self) -> Result<NativeBufferFormat, NativeWindowError> {
        let mut raw_format: i32 = 0;
        // SAFETY: `GET_FORMAT` expects a single `[out] int32_t *format` argument.
        let ret = unsafe {
            OH_NativeWindow_NativeWindowHandleOpt(
                self.window.as_ptr(),
                Operation::GetFormat.into_i32(),
                &mut raw_format as *mut i32,
            )
        };
        if ret != 0 {
            return Err(NativeWindowError::InternalError(ret));
        }
        Ok(NativeBufferFormat::from(raw_format))
    }

    /// Configures the requested pixel format for subsequent buffers allocated by this native
    /// window (`SET_FORMAT`).
    pub fn set_format(&self, format: NativeBufferFormat) -> Result<(), NativeWindowError> {
        // SAFETY: `SET_FORMAT` expects a single `[in] int32_t format` argument.
        let ret = unsafe {
            OH_NativeWindow_NativeWindowHandleOpt(
                self.window.as_ptr(),
                Operation::SetFormat.into_i32(),
                format.as_raw(),
            )
        };
        if ret != 0 {
            return Err(NativeWindowError::InternalError(ret));
        }
        Ok(())
    }

    /// Queries the buffer usage bitmask currently configured on this native window (`GET_USAGE`).
    pub fn usage(&self) -> Result<u64, NativeWindowError> {
        let mut usage: u64 = 0;
        // SAFETY: `GET_USAGE` expects a single `[out] uint64_t *usage` argument.
        let ret = unsafe {
            OH_NativeWindow_NativeWindowHandleOpt(
                self.window.as_ptr(),
                Operation::GetUsage.into_i32(),
                &mut usage as *mut u64,
            )
        };
        if ret != 0 {
            return Err(NativeWindowError::InternalError(ret));
        }
        Ok(usage)
    }

    /// Configures the buffer usage bitmask for subsequent buffers allocated by this native window
    /// (`SET_USAGE`).
    pub fn set_usage(&self, usage: u64) -> Result<(), NativeWindowError> {
        // SAFETY: `SET_USAGE` expects a single `[in] uint64_t usage` argument.
        let ret = unsafe {
            OH_NativeWindow_NativeWindowHandleOpt(
                self.window.as_ptr(),
                Operation::SetUsage.into_i32(),
                usage,
            )
        };
        if ret != 0 {
            return Err(NativeWindowError::InternalError(ret));
        }
        Ok(())
    }

    /// Queries the native window's buffer queue capacity (`GET_BUFFERQUEUE_SIZE`).
    pub fn buffer_queue_size(&self) -> Result<i32, NativeWindowError> {
        let mut size: i32 = 0;
        // SAFETY: `GET_BUFFERQUEUE_SIZE` expects a single `[out] int32_t *size` argument.
        let ret = unsafe {
            OH_NativeWindow_NativeWindowHandleOpt(
                self.window.as_ptr(),
                Operation::GetBufferqueueSize.into_i32(),
                &mut size as *mut i32,
            )
        };
        if ret != 0 {
            return Err(NativeWindowError::InternalError(ret));
        }
        Ok(size)
    }

    /// Sets the desired presentation timestamp in nanoseconds (`CLOCK_MONOTONIC` /
    /// `std::chrono::steady_clock`) for the next flushed buffer (`SET_DESIRED_PRESENT_TIMESTAMP`).
    ///
    /// Pass `0` to clear a previously configured timestamp so the buffer presents as soon as
    /// possible. Effective when RenderService is the consumer (for example, when coordinating
    /// early frames driven by `OH_NativeVSync_DVSyncSwitch`).
    #[cfg(feature = "api-13")]
    pub fn set_desired_present_timestamp(
        &self,
        timestamp_ns: i64,
    ) -> Result<(), NativeWindowError> {
        // SAFETY: `SET_DESIRED_PRESENT_TIMESTAMP` expects a single `[in] int64_t` argument.
        let ret = unsafe {
            OH_NativeWindow_NativeWindowHandleOpt(
                self.window.as_ptr(),
                Operation::SetDesiredPresentTimestamp.into_i32(),
                timestamp_ns,
            )
        };
        if ret != 0 {
            return Err(NativeWindowError::InternalError(ret));
        }
        Ok(())
    }

    /// Requests and maps a buffer for CPU rendering.
    ///
    /// Dropping the returned [`NativeWindowBuffer`] without calling [`NativeWindowBuffer::flush`],
    /// [`NativeWindowBuffer::flush_with_damage`], or [`NativeWindowBuffer::abort`] automatically
    /// unmaps and flushes the buffer with `region`.
    pub fn request_buffer(
        &self,
        region: Option<Region>,
    ) -> Result<NativeWindowBuffer<'_>, NativeWindowError> {
        self.dequeue_buffer(region, true, true)
    }

    /// Requests a buffer without mapping it into CPU address space yet.
    ///
    /// Callers can inspect [`NativeWindowBuffer::width`], [`NativeWindowBuffer::height`],
    /// [`NativeWindowBuffer::stride_bytes`], [`NativeWindowBuffer::format`], and
    /// [`NativeWindowBuffer::seq_num`] before mapping on demand via
    /// [`NativeWindowBuffer::try_bytes`].
    ///
    /// Unlike [`Self::request_buffer`], dropping the returned [`NativeWindowBuffer`] without
    /// explicitly calling [`NativeWindowBuffer::flush`] or
    /// [`NativeWindowBuffer::flush_with_damage`] **aborts** the buffer instead of flushing
    /// uninitialized contents to the compositor.
    pub fn request_buffer_unmapped(&self) -> Result<NativeWindowBuffer<'_>, NativeWindowError> {
        self.dequeue_buffer(None, false, false)
    }

    fn dequeue_buffer(
        &self,
        region: Option<Region>,
        map_eagerly: bool,
        flush_on_drop: bool,
    ) -> Result<NativeWindowBuffer<'_>, NativeWindowError> {
        let mut window_buf = std::ptr::null_mut();
        let mut release_fd = -1;
        let ret = unsafe {
            OH_NativeWindow_NativeWindowRequestBuffer(
                self.window.as_ptr(),
                &mut window_buf,
                &mut release_fd,
            )
        };
        if ret != 0 {
            close_fd_if_valid(release_fd);
            return Err(NativeWindowError::InternalError(ret));
        }
        let Some(raw_buf) = NonNull::new(window_buf) else {
            close_fd_if_valid(release_fd);
            return Err(NativeWindowError::InternalError(-1));
        };
        if let Err(error) = wait_for_release_fence(release_fd) {
            self.abort_buffer(raw_buf);
            return Err(error);
        }
        let native_buffer = match NativeBuffer::try_from_window_buffer_ptr(raw_buf.as_ptr()) {
            Ok(buffer) => buffer,
            Err(error) => {
                self.abort_buffer(raw_buf);
                return Err(NativeWindowError::InternalError(error.code()));
            }
        };
        let config = native_buffer.config();
        let format = NativeBufferFormat::from(config.format);
        let bytes_per_pixel = format.bytes_per_pixel();
        let (width, height, stride, stride_bytes) = match validate_geometry(config, bytes_per_pixel)
        {
            Ok(geometry) => geometry,
            Err(error) => {
                drop(native_buffer);
                self.abort_buffer(raw_buf);
                return Err(error);
            }
        };
        let seq_num = native_buffer.seq_num();
        let storage = if map_eagerly {
            match native_buffer.map_owned() {
                Ok(mapped) => BufferStorage::Mapped(mapped),
                Err(error) => {
                    self.abort_buffer(raw_buf);
                    return Err(NativeWindowError::InternalError(error.code()));
                }
            }
        } else {
            BufferStorage::Unmapped(native_buffer)
        };
        Ok(NativeWindowBuffer {
            window: self,
            raw_buf,
            storage: Some(storage),
            region,
            width,
            height,
            stride,
            stride_bytes,
            format,
            seq_num,
            flush_on_drop,
            finished: false,
        })
    }

    fn abort_buffer(&self, buffer: NonNull<OHNativeWindowBufferRaw>) -> i32 {
        unsafe { OH_NativeWindow_NativeWindowAbortBuffer(self.window.as_ptr(), buffer.as_ptr()) }
    }
}

unsafe impl Send for NativeWindow {}

enum BufferStorage {
    Unmapped(NativeBuffer),
    Mapped(MappedNativeBuffer),
}

pub struct NativeWindowBuffer<'a> {
    window: &'a NativeWindow,
    raw_buf: NonNull<OHNativeWindowBufferRaw>,
    storage: Option<BufferStorage>,
    region: Option<Region>,
    width: usize,
    height: usize,
    stride: usize,
    stride_bytes: usize,
    format: NativeBufferFormat,
    seq_num: u32,
    flush_on_drop: bool,
    finished: bool,
}

/// create native window buffer allow you to flush
/// some codes are forked from [ndk](https://github.com/rust-mobile/ndk/blob/master/ndk/src/hardware_buffer.rs)
/// use MIT license
impl NativeWindowBuffer<'_> {
    /// The number of pixels that are shown horizontally.
    pub fn width(&self) -> usize {
        self.width
    }

    /// The number of pixels that are shown vertically.
    pub fn height(&self) -> usize {
        self.height
    }

    /// The number of _pixels_ that a line in the buffer takes in memory.
    ///
    /// This may be `>= width`.
    pub fn stride(&self) -> usize {
        self.stride
    }

    /// The number of _bytes_ between the start of consecutive scanlines.
    pub fn stride_bytes(&self) -> usize {
        self.stride_bytes
    }

    pub fn format(&self) -> NativeBufferFormat {
        self.format
    }

    /// The system-wide unique sequence number (`OH_NativeBuffer_GetSeqNum`) of this swapchain slot.
    pub fn seq_num(&self) -> u32 {
        self.seq_num
    }

    /// Returns whether the buffer is currently mapped into CPU address space.
    pub fn is_mapped(&self) -> bool {
        matches!(self.storage, Some(BufferStorage::Mapped(_)))
    }

    fn ensure_mapped(&mut self) -> Result<&mut MappedNativeBuffer, NativeWindowError> {
        if matches!(self.storage, Some(BufferStorage::Unmapped(_))) {
            if let Some(BufferStorage::Unmapped(buffer)) = self.storage.take() {
                let mapped = buffer
                    .map_owned()
                    .map_err(|error| NativeWindowError::InternalError(error.code()))?;
                self.storage = Some(BufferStorage::Mapped(mapped));
            }
        }
        match self.storage.as_mut() {
            Some(BufferStorage::Mapped(mapped)) => Ok(mapped),
            _ => Err(NativeWindowError::InternalError(-1)),
        }
    }

    /// Maps the buffer on demand (if not already mapped) and returns safe write access to its
    /// potentially uninitialized pixel bytes.
    pub fn try_bytes(&mut self) -> Result<&mut [MaybeUninit<u8>], NativeWindowError> {
        Ok(self.ensure_mapped()?.bytes_uninit_mut())
    }

    /// The actual bits.
    ///
    /// This points to a memory segment of [`stride()`][Self::stride()] *
    /// [`height()`][Self::height()] * [`NativeBufferFormat::bytes_per_pixel()`] bytes.
    ///
    /// Only [`width()`][Self::width()] pixels are visible for each [`stride()`][Self::stride()]
    /// line of pixels in the buffer.
    ///
    /// See [`bytes()`][Self::bytes()] and [`try_bytes()`][Self::try_bytes()] for safe access.
    pub fn bits(&mut self) -> *mut c_void {
        self.ensure_mapped()
            .expect("native window buffer is mapped")
            .as_mut_ptr()
            .cast()
    }

    /// Safe write access to likely uninitialized pixel buffer data.
    pub fn bytes(&mut self) -> Option<&mut [MaybeUninit<u8>]> {
        self.try_bytes().ok()
    }

    /// Returns a slice of bytes for each line of visible pixels in the buffer, ignoring any
    /// padding pixels incurred by the stride.
    ///
    /// See [`bits()`][Self::bits()] and [`bytes()`][Self::bytes()] for contiguous access to the
    /// underlying buffer.
    pub fn lines(&mut self) -> Option<impl Iterator<Item = &mut [MaybeUninit<u8>]>> {
        let bpp = self.format().bytes_per_pixel();
        let scanline_bytes = self.stride_bytes;
        let width_bytes = bpp * self.width();
        let bytes = self.bytes()?;

        Some(
            bytes
                .chunks_exact_mut(scanline_bytes)
                .map(move |scanline| &mut scanline[..width_bytes]),
        )
    }

    /// Unmaps (if mapped) and returns this buffer to the queue without presenting it.
    pub fn abort(mut self) -> Result<(), NativeWindowError> {
        self.finished = true;
        // Release any CPU mapping and `OH_NativeBuffer` reference before aborting.
        self.storage.take();
        let ret = self.window.abort_buffer(self.raw_buf);
        if ret != 0 {
            return Err(NativeWindowError::InternalError(ret));
        }
        Ok(())
    }

    /// Unmaps (if mapped) and flushes this buffer to the compositor with the default `region`
    /// supplied to [`NativeWindow::request_buffer`] (or full buffer if none was set).
    pub fn flush(mut self) -> Result<(), NativeWindowError> {
        let region = self.region;
        self.flush_slice(region.as_slice())
    }

    /// Unmaps (if mapped) and flushes this buffer to the compositor with the given dirty `rects`.
    ///
    /// Passing an empty slice marks the entire buffer dirty (`rectNumber = 0`).
    /// Each [`Region`] uses OpenHarmony's native bottom-left coordinate origin (see
    /// [`region_from_top_left`]).
    pub fn flush_with_damage(mut self, rects: &[Region]) -> Result<(), NativeWindowError> {
        self.flush_slice(rects)
    }

    fn flush_slice(&mut self, rects: &[Region]) -> Result<(), NativeWindowError> {
        let region = build_flush_region(rects)?;
        self.finished = true;
        // Drop `MappedNativeBuffer` / `NativeBuffer` first so `OH_NativeBuffer_Unmap` flushes
        // CPU caches and releases our extra reference before handing the buffer to the consumer.
        self.storage.take();
        let ret = unsafe {
            OH_NativeWindow_NativeWindowFlushBuffer(
                self.window.window.as_ptr(),
                self.raw_buf.as_ptr(),
                -1,
                region,
            )
        };
        if ret != 0 {
            return Err(NativeWindowError::InternalError(ret));
        }
        Ok(())
    }
}

impl Drop for NativeWindowBuffer<'_> {
    fn drop(&mut self) {
        if self.finished {
            return;
        }
        self.storage.take();
        if self.flush_on_drop {
            let region = build_flush_region(self.region.as_slice()).unwrap_or(
                ohos_native_window_sys::Region {
                    rectNumber: 0,
                    rects: std::ptr::null_mut(),
                },
            );
            let ret = unsafe {
                OH_NativeWindow_NativeWindowFlushBuffer(
                    self.window.window.as_ptr(),
                    self.raw_buf.as_ptr(),
                    -1,
                    region,
                )
            };
            #[cfg(debug_assertions)]
            assert!(ret == 0, "OH_NativeWindow_NativeWindowFlushBuffer failed");
            let _ = ret;
        } else {
            let _ = self.window.abort_buffer(self.raw_buf);
        }
    }
}

fn build_flush_region(
    rects: &[Region],
) -> Result<ohos_native_window_sys::Region, NativeWindowError> {
    if rects.is_empty() {
        return Ok(ohos_native_window_sys::Region {
            rectNumber: 0,
            rects: std::ptr::null_mut(),
        });
    }
    let rect_number =
        i32::try_from(rects.len()).map_err(|_| NativeWindowError::InternalError(-1))?;
    Ok(ohos_native_window_sys::Region {
        rectNumber: rect_number,
        rects: rects.as_ptr().cast_mut(),
    })
}

fn close_fd_if_valid(fd: i32) {
    if fd >= 0 {
        // SAFETY: `fd` is a valid non-negative descriptor owned by the caller.
        let _ = unsafe { OwnedFd::from_raw_fd(fd) };
    }
}

fn wait_for_release_fence(fd: i32) -> Result<(), NativeWindowError> {
    if fd < 0 {
        return Ok(());
    }
    let fence = unsafe { OwnedFd::from_raw_fd(fd) };
    let mut descriptor = pollfd {
        fd: fence.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    loop {
        let result = unsafe { libc::poll(&mut descriptor, 1, 3000) };
        if result > 0 {
            return Ok(());
        }
        if result == 0 {
            return Err(NativeWindowError::InternalError(libc::ETIMEDOUT));
        }
        let error = std::io::Error::last_os_error();
        if error.kind() != std::io::ErrorKind::Interrupted {
            return Err(NativeWindowError::InternalError(
                error.raw_os_error().unwrap_or(-1),
            ));
        }
    }
}

fn validate_geometry(
    config: NativeBufferConfig,
    bytes_per_pixel: usize,
) -> Result<(usize, usize, usize, usize), NativeWindowError> {
    let width = positive_usize(config.width)?;
    let height = positive_usize(config.height)?;
    let stride_bytes = positive_usize(config.stride)?;
    let width_bytes = width
        .checked_mul(bytes_per_pixel)
        .ok_or(NativeWindowError::InternalError(-1))?;
    stride_bytes
        .checked_mul(height)
        .ok_or(NativeWindowError::InternalError(-1))?;
    if bytes_per_pixel == 0 || stride_bytes % bytes_per_pixel != 0 || stride_bytes < width_bytes {
        return Err(NativeWindowError::InternalError(-1));
    }
    Ok((width, height, stride_bytes / bytes_per_pixel, stride_bytes))
}

fn positive_usize(value: i32) -> Result<usize, NativeWindowError> {
    usize::try_from(value)
        .ok()
        .filter(|value| *value > 0)
        .ok_or(NativeWindowError::InternalError(-1))
}

impl Drop for NativeWindow {
    fn drop(&mut self) {
        let _ = unsafe { OH_NativeWindow_NativeObjectUnreference(self.window.as_ptr().cast()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_from_top_left_converts_to_bottom_left_origin() {
        // Scroll viewport [0, 94) .. [1260, 2506) on a 2506-tall surface -> GL y = 0.
        let r = region_from_top_left(0, 94, 1260, 2412, 2506).unwrap();
        assert_eq!((r.x, r.y, r.w, r.h), (0, 0, 1260, 2412));

        // Scrollbar [1227, 169) .. [1260, 602) on a 2506-tall surface -> GL y = 2506 - 602 = 1904.
        let sb = region_from_top_left(1227, 169, 33, 433, 2506).unwrap();
        assert_eq!((sb.x, sb.y, sb.w, sb.h), (1227, 1904, 33, 433));

        // Full surface.
        let full = region_from_top_left(0, 0, 1260, 2506, 2506).unwrap();
        assert_eq!((full.x, full.y, full.w, full.h), (0, 0, 1260, 2506));

        // Reject empty / negative / out-of-bounds rects.
        assert!(region_from_top_left(0, 0, 0, 10, 100).is_none());
        assert!(region_from_top_left(0, 0, 10, 0, 100).is_none());
        assert!(region_from_top_left(-1, 0, 10, 10, 100).is_none());
        assert!(region_from_top_left(0, -1, 10, 10, 100).is_none());
        assert!(region_from_top_left(0, 95, 10, 10, 100).is_none());
    }

    #[test]
    fn build_flush_region_handles_empty_and_multiple_rects() {
        let empty = build_flush_region(&[]).unwrap();
        assert_eq!(empty.rectNumber, 0);
        assert!(empty.rects.is_null());

        let rects = [
            Region {
                x: 0,
                y: 0,
                w: 100,
                h: 50,
            },
            Region {
                x: 10,
                y: 200,
                w: 20,
                h: 30,
            },
        ];
        let region = build_flush_region(&rects).unwrap();
        assert_eq!(region.rectNumber, 2);
        assert_eq!(region.rects, rects.as_ptr().cast_mut());
    }

    #[test]
    fn validate_geometry_checks_stride_alignment_and_overflow() {
        let valid = NativeBufferConfig {
            width: 1260,
            height: 2506,
            format: NativeBufferFormat::BGRA_8888.as_raw(),
            usage: 0,
            stride: 1280 * 4,
        };
        assert_eq!(
            validate_geometry(valid, 4).unwrap(),
            (1260, 2506, 1280, 1280 * 4)
        );

        // Stride smaller than width * bpp.
        let narrow = NativeBufferConfig {
            stride: 1000 * 4,
            ..valid
        };
        assert!(validate_geometry(narrow, 4).is_err());

        // Stride not a multiple of bpp.
        let unaligned = NativeBufferConfig {
            stride: 1260 * 4 + 2,
            ..valid
        };
        assert!(validate_geometry(unaligned, 4).is_err());

        // Unsupported format (bpp == 0).
        assert!(validate_geometry(valid, 0).is_err());
    }
}
