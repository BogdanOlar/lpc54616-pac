#[doc = "LPC5411x Asynchronous system configuration (ASYNC_SYSCON)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct AsyncSyscon {
    ptr: *mut u8,
}
unsafe impl Send for AsyncSyscon {}
unsafe impl Sync for AsyncSyscon {}
impl AsyncSyscon {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Async peripheral reset control."]
    #[inline(always)]
    pub const fn asyncpresetctrl(
        self,
    ) -> crate::common::Reg<regs::Asyncpresetctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Set bits in ASYNCPRESETCTRL."]
    #[inline(always)]
    pub const fn asyncpresetctrlset(self) -> crate::common::Reg<u32, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Clear bits in ASYNCPRESETCTRL."]
    #[inline(always)]
    pub const fn asyncpresetctrlclr(self) -> crate::common::Reg<u32, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Async peripheral clock control."]
    #[inline(always)]
    pub const fn asyncapbclkctrl(
        self,
    ) -> crate::common::Reg<regs::Asyncapbclkctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Set bits in ASYNCAPBCLKCTRL."]
    #[inline(always)]
    pub const fn asyncapbclkctrlset(self) -> crate::common::Reg<u32, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Clear bits in ASYNCAPBCLKCTRL."]
    #[inline(always)]
    pub const fn asyncapbclkctrlclr(self) -> crate::common::Reg<u32, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Async APB clock source select A."]
    #[inline(always)]
    pub const fn asyncapbclksela(
        self,
    ) -> crate::common::Reg<regs::Asyncapbclksela, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
}
pub mod regs;
pub mod vals;
