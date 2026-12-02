#[doc = "LPC5460x Flash signature generator."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fmc {
    ptr: *mut u8,
}
unsafe impl Send for Fmc {}
unsafe impl Sync for Fmc {}
impl Fmc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Control register."]
    #[inline(always)]
    pub const fn fctr(self) -> crate::common::Reg<regs::Fctr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Wait state register."]
    #[inline(always)]
    pub const fn fbwst(self) -> crate::common::Reg<regs::Fbwst, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Signature start address register."]
    #[inline(always)]
    pub const fn fmsstart(self) -> crate::common::Reg<regs::Fmsstart, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Signature stop-address register."]
    #[inline(always)]
    pub const fn fmsstop(self) -> crate::common::Reg<regs::Fmsstop, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Words of 128-bit signature word."]
    #[inline(always)]
    pub const fn fmsw(self, n: usize) -> crate::common::Reg<u32, crate::common::R> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize + n * 4usize) as _) }
    }
    #[doc = "Signature generation status register."]
    #[inline(always)]
    pub const fn fmstat(self) -> crate::common::Reg<regs::Fmstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fe0usize) as _) }
    }
    #[doc = "Signature generation status clear register."]
    #[inline(always)]
    pub const fn fmstatclr(self) -> crate::common::Reg<regs::Fmstatclr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fe8usize) as _) }
    }
}
pub mod regs;
