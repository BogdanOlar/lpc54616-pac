#[doc = "Repetitive interrupt timer: a 48-bit counter (system clock) with a masked 48-bit compare. Clock: SYSCON AHBCLKCTRL1.RIT."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rit {
    ptr: *mut u8,
}
unsafe impl Send for Rit {}
unsafe impl Sync for Rit {}
impl Rit {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Compare value, bits 31:0 (reset 0xFFFF_FFFF)."]
    #[inline(always)]
    pub const fn compval(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Compare mask, bits 31:0: a 1 makes that bit always compare equal."]
    #[inline(always)]
    pub const fn mask(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Control.<br><br>**WARNING:** ritint is write-1-to-clear and shares the register with the configuration: a `modify()` clears a pending interrupt unless the closure sets it to false."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Counter, bits 31:0. Stop the counter (ctrl.riten = 0) before writing it.<br><br>**WARNING:** The two halves aren't latched together: read counter_h, counter, counter_h again and retry if counter_h changed."]
    #[inline(always)]
    pub const fn counter(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Compare value, bits 47:32 (reset 0xFFFF)."]
    #[inline(always)]
    pub const fn compval_h(self) -> crate::common::Reg<regs::CompvalH, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Compare mask, bits 47:32."]
    #[inline(always)]
    pub const fn mask_h(self) -> crate::common::Reg<regs::MaskH, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Counter, bits 47:32."]
    #[inline(always)]
    pub const fn counter_h(self) -> crate::common::Reg<regs::CounterH, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
}
pub mod regs;
