#[doc = "Micro-tick timer: a 31-bit down-counter on the watchdog oscillator (fro_1m), usable for wake-up from deep-sleep, with 4 capture inputs. Accesses are synchronized to its slow clock."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Utick {
    ptr: *mut u8,
}
unsafe impl Send for Utick {}
unsafe impl Sync for Utick {}
impl Utick {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Delay and mode.<br><br>**WARNING:** Any write restarts the timer (a new interval starts); delayval = 0 stops it."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Status.<br><br>**WARNING:** A write of any value clears intr; a `modify()` does too."]
    #[inline(always)]
    pub const fn stat(self) -> crate::common::Reg<regs::Stat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Capture configuration."]
    #[inline(always)]
    pub const fn cfg(self) -> crate::common::Reg<regs::Cfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Capture clear: 1 clears cap(n) and its valid flag so it can capture again."]
    #[inline(always)]
    pub const fn capclr(self) -> crate::common::Reg<regs::Capclr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Capture n."]
    #[inline(always)]
    pub const fn cap(self, n: usize) -> crate::common::Reg<regs::Cap, crate::common::R> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize + n * 4usize) as _) }
    }
}
pub mod regs;
pub mod vals;
