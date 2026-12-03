#[doc = "Asynchronous system configuration: resets, clocks and clock source of the peripherals on the async APB bridge (CTIMER3, CTIMER4). Enable the bridge first (SYSCON ASYNCAPBCTRL)."]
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
    #[doc = "Async peripheral resets.<br><br>**WARNING:** Prefer asyncpresetctrlset/clr: a `modify()` races with other contexts."]
    #[inline(always)]
    pub const fn asyncpresetctrl(
        self,
    ) -> crate::common::Reg<regs::Asyncpresetctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Write 1 to assert the reset."]
    #[inline(always)]
    pub const fn asyncpresetctrlset(
        self,
    ) -> crate::common::Reg<regs::Asyncpresetctrl, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Write 1 to release the reset."]
    #[inline(always)]
    pub const fn asyncpresetctrlclr(
        self,
    ) -> crate::common::Reg<regs::Asyncpresetctrl, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Async peripheral clocks.<br><br>**WARNING:** Prefer asyncapbclkctrlset/clr: a `modify()` races with other contexts."]
    #[inline(always)]
    pub const fn asyncapbclkctrl(
        self,
    ) -> crate::common::Reg<regs::Asyncapbclkctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Write 1 to enable the clock."]
    #[inline(always)]
    pub const fn asyncapbclkctrlset(
        self,
    ) -> crate::common::Reg<regs::Asyncapbclkctrl, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Write 1 to disable the clock."]
    #[inline(always)]
    pub const fn asyncapbclkctrlclr(
        self,
    ) -> crate::common::Reg<regs::Asyncapbclkctrl, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Clock source of the async APB peripherals. Both the old and the new clock must be running for the switch to happen."]
    #[inline(always)]
    pub const fn asyncapbclksela(
        self,
    ) -> crate::common::Reg<regs::Asyncapbclksela, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
}
pub mod regs;
pub mod vals;
