#[doc = "CRC engine: CRC-CCITT, CRC-16 and CRC-32 with optional bit reversal and complement of the data and the sum. Settings for the standard CRCs in UM10912 48.7 (CRC-32: mode 0x36, seed 0xFFFF_FFFF)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CrcEngine {
    ptr: *mut u8,
}
unsafe impl Send for CrcEngine {}
unsafe impl Sync for CrcEngine {}
impl CrcEngine {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Polynomial and pre/post-processing."]
    #[inline(always)]
    pub const fn mode(self) -> crate::common::Reg<regs::Mode, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Seed: a write loads it (pre-processed) into the sum and aborts a computation in progress (reset 0xFFFF)."]
    #[inline(always)]
    pub const fn seed(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Checksum (post-processed). Reads wait until the computation is done."]
    #[inline(always)]
    pub const fn sum(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Data input. 8-, 16- and 32-bit writes are accepted back to back; each size feeds that many bits.<br><br>**WARNING:** The PAC always writes 32 bits. Feed single bytes or halfwords with a pointer write of that size (`ptr.cast::<u8>()`), otherwise every byte goes in as a 32-bit word with three extra zero bytes."]
    #[inline(always)]
    pub const fn wr_data(self) -> crate::common::Reg<u32, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
}
pub mod regs;
pub mod vals;
