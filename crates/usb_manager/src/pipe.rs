use std::collections::BTreeSet;
use std::sync::Mutex;

use crate::{sys, Result, UsbDeviceInfo, UsbManagerError};

// Native pipes are identified solely by the two address bytes. A second
// connection must not create a second Rust owner for the same pipe.
static OPEN: Mutex<BTreeSet<(u8, u8)>> = Mutex::new(BTreeSet::new());

#[derive(Debug)]
struct Reservation(u8, u8);

impl Drop for Reservation {
    fn drop(&mut self) {
        OPEN.lock().unwrap().remove(&(self.0, self.1));
    }
}

/// One open pipe. Dropping the pipe closes it, including on early returns.
///
/// ```compile_fail,E0382
/// use ohos_usb_manager_binding::UsbPipe;
/// fn close_twice(pipe: UsbPipe) {
///     pipe.close().unwrap();
///     pipe.close().unwrap();
/// }
/// ```
#[derive(Debug)]
pub struct UsbPipe {
    raw: sys::OH_UsbManager_UsbPipe,
    _reservation: Reservation,
    closed: bool,
}

impl UsbDeviceInfo {
    /// Connect to this device. Close or drop its pipe before reconnecting.
    pub fn connect(&self) -> Result<UsbPipe> {
        let (bus, address) = (self.bus_num, self.dev_address);
        if !OPEN.lock().unwrap().insert((bus, address)) {
            return Err(UsbManagerError::AlreadyConnected);
        }
        let reservation = Reservation(bus, address);
        // SAFETY: all fields are integers or nullable pointers. The API ignores
        // every field except busNum and devAddress on input.
        let mut device: sys::OH_UsbManager_UsbDevice = unsafe { std::mem::zeroed() };
        device.busNum = bus;
        device.devAddress = address;
        let mut raw = sys::OH_UsbManager_UsbPipe {
            busNum: 0,
            devAddress: 0,
        };
        // SAFETY: both native structures live throughout the call.
        UsbManagerError::check(unsafe { sys::OH_UsbManager_ConnectDevice(&device, &mut raw) })?;
        let pipe = UsbPipe {
            raw,
            _reservation: reservation,
            closed: false,
        };
        if (pipe.bus_num(), pipe.dev_address()) != (bus, address) {
            return Err(UsbManagerError::InvalidOutput("unexpected pipe address"));
        }
        Ok(pipe)
    }
}

impl UsbPipe {
    pub const fn bus_num(&self) -> u8 {
        self.raw.busNum
    }
    pub const fn dev_address(&self) -> u8 {
        self.raw.devAddress
    }

    /// Raw descriptor for low-level I/O. Do not close it or use it after the pipe closes.
    pub fn file_descriptor(&self) -> Result<i32> {
        let mut fd = -1;
        // SAFETY: the pipe is live and the descriptor output is writable.
        UsbManagerError::check(unsafe {
            sys::OH_UsbManager_GetFileDescriptor(&self.raw, &mut fd)
        })?;
        if fd < 0 {
            return Err(UsbManagerError::InvalidOutput("negative descriptor"));
        }
        Ok(fd)
    }

    /// Attempts to close once, returning the native status.
    pub fn close(mut self) -> Result<()> {
        self.close_once()
    }

    fn close_once(&mut self) -> Result<()> {
        self.closed = true;
        // SAFETY: this is the only owner. Do not retry a possibly consumed pipe.
        UsbManagerError::check(unsafe { sys::OH_UsbManager_ClosePipe(&self.raw) })
    }
}

impl Drop for UsbPipe {
    fn drop(&mut self) {
        if !self.closed {
            let _ = self.close_once();
        }
    }
}
