#[doc = "OTP controller: read-only view of the OTP fuses (bank 3; programmed through the ROM OTP API). Clock: SYSCON AHBCLKCTRL2.OTP."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Otpc {
    ptr: *mut u8,
}
unsafe impl Send for Otpc {}
unsafe impl Sync for Otpc {}
impl Otpc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "AES key word n. Not documented in UM10912 (SVD and SDK only)."]
    #[inline(always)]
    pub const fn aeskey(self, n: usize) -> crate::common::Reg<u32, crate::common::R> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize + n * 4usize) as _) }
    }
    #[doc = "Bank 3 word 0: customer ECRP settings (combined by the ROM with the ECRP word in flash). Undocumented bits 0 and 31 read 1 on the test board (factory-set; SWD works)."]
    #[inline(always)]
    pub const fn ecrp(self) -> crate::common::Reg<regs::Ecrp, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Bank 3 word 2: general purpose OTP data."]
    #[inline(always)]
    pub const fn user0(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Bank 3 word 3: general purpose OTP data."]
    #[inline(always)]
    pub const fn user1(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
}
pub mod regs;
