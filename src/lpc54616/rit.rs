#[doc = "LPC5460x Repetitive Interrupt Timer(RIT)."]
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
    #[doc = "Compare value LSB register."]
    #[inline(always)]
    pub const fn compval(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Mask LSB register."]
    #[inline(always)]
    pub const fn mask(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Control register."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Counter LSB register."]
    #[inline(always)]
    pub const fn counter(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Compare value MSB register."]
    #[inline(always)]
    pub const fn compval_h(self) -> crate::common::Reg<regs::CompvalH, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Mask MSB register."]
    #[inline(always)]
    pub const fn mask_h(self) -> crate::common::Reg<regs::MaskH, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Counter MSB register."]
    #[inline(always)]
    pub const fn counter_h(self) -> crate::common::Reg<regs::CounterH, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
}
pub mod regs;
