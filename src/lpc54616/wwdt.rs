#[doc = "Windowed Watchdog Timer. The counter is clocked by WDCLK / 4 (fixed prescaler)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Wwdt {
    ptr: *mut u8,
}
unsafe impl Send for Wwdt {}
unsafe impl Sync for Wwdt {}
impl Wwdt {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Mode. Changes take effect only after a feed.<br><br>**WARNING:** wden, wdreset, wdprotect and lock can't be cleared by software (only by a reset). wdtof is cleared by writing **0**, wdint by writing **1**: `modify()` keeps wdtof but clears a pending wdint, and `write()` clears wdtof."]
    #[inline(always)]
    pub const fn mod_(self) -> crate::common::Reg<regs::Mod, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Time-out value, loaded into the counter by each feed. Values below 0xFF load 0xFF.<br><br>**WARNING:** With mod.wdprotect set, writing TC while the counter is above warnint and window causes a watchdog event (reset if mod.wdreset)."]
    #[inline(always)]
    pub const fn tc(self) -> crate::common::Reg<regs::Tc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Feed: write 0xAA then 0x55 to reload the counter from TC (and start it, the first time after mod.wden is set).<br><br>**WARNING:** Any other WWDT register access between the two writes causes an immediate watchdog event (reset if enabled), so feed with interrupts disabled. Feeding while TV > window is also a watchdog event."]
    #[inline(always)]
    pub const fn feed(self) -> crate::common::Reg<regs::Feed, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Current counter value. Lags the counter by up to 6 WDCLK + 6 APB clocks (synchronisation)."]
    #[inline(always)]
    pub const fn tv(self) -> crate::common::Reg<regs::Tv, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Warning interrupt compare value."]
    #[inline(always)]
    pub const fn warnint(self) -> crate::common::Reg<regs::Warnint, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Highest counter value at which a feed is allowed. Reset value 0xFF_FFFF: no window."]
    #[inline(always)]
    pub const fn window(self) -> crate::common::Reg<regs::Window, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
}
pub mod regs;
