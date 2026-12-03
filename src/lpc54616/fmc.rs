#[doc = "Flash controller: signature generator. (Flash wait states for normal reads are in SYSCON FLASHCFG.)."]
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
    #[doc = "Control: read mode for signature generation (fs_rd0 = 0, fs_rd1 = 1).<br><br>**WARNING:** The other bits are reserved and must keep their value: use `modify()`, never `write()`."]
    #[inline(always)]
    pub const fn fctr(self) -> crate::common::Reg<regs::Fctr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Wait states for signature generation (normally the same as SYSCON FLASHCFG.FLASHTIM).<br><br>**WARNING:** Bits 31:8 are reserved and must keep their value (0xC0 at reset): use `modify()`, never `write()`."]
    #[inline(always)]
    pub const fn fbwst(self) -> crate::common::Reg<regs::Fbwst, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Signature start address (byte address / 16)."]
    #[inline(always)]
    pub const fn fmsstart(self) -> crate::common::Reg<regs::Fmsstart, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Signature stop address (byte address / 16, included) and start bit."]
    #[inline(always)]
    pub const fn fmsstop(self) -> crate::common::Reg<regs::Fmsstop, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Signature word n: bits 32n+31 to 32n of the 128-bit signature."]
    #[inline(always)]
    pub const fn fmsw(self, n: usize) -> crate::common::Reg<u32, crate::common::R> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize + n * 4usize) as _) }
    }
    #[doc = "Signature generation status. Clear sig_done (fmstatclr) before starting, or it may report the previous run."]
    #[inline(always)]
    pub const fn fmstat(self) -> crate::common::Reg<regs::Fmstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fe0usize) as _) }
    }
    #[doc = "Write 1 to clear the matching fmstat flag."]
    #[inline(always)]
    pub const fn fmstatclr(self) -> crate::common::Reg<regs::Fmstat, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fe8usize) as _) }
    }
}
pub mod regs;
