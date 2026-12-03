#[doc = "Real-time clock: a 1 Hz 32-bit counter with alarm, a 1 kHz 16-bit wake-up timer and 8 general purpose registers, all in the always-on domain (kept through deep power-down and, with VBAT, loss of main power). Not reset by a system reset."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rtc {
    ptr: *mut u8,
}
unsafe impl Send for Rtc {}
unsafe impl Sync for Rtc {}
impl Rtc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Control.<br><br>**WARNING:** Write-1-to-clear flags (alarm1hz, wake1khz) share the register with the configuration: a `modify()` clears a pending alarm or wake-up; set both to false in the closure. After power-up, first clear swreset alone (no other bit in the same write), then configure."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Alarm value for the 1 Hz counter (reset 0xFFFF_FFFF)."]
    #[inline(always)]
    pub const fn match_(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "1 Hz counter. Write it only while ctrl.rtc_en = 0; it first increments 1 s after rtc_en is set.<br><br>**WARNING:** Reads aren't synchronized with the count: read until two consecutive reads agree."]
    #[inline(always)]
    pub const fn count(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "1 kHz one-shot wake-up timer: writing a non-zero value starts a count down to 0 (then ctrl.wake1khz). Needs ctrl.rtc1khz_en. Don't write it while it is counting."]
    #[inline(always)]
    pub const fn wake(self) -> crate::common::Reg<regs::Wake, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "General purpose register n, kept while VBAT is supplied; cleared by ctrl.swreset."]
    #[inline(always)]
    pub const fn gpreg(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize + n * 4usize) as _) }
    }
}
pub mod regs;
