#[doc = "Flexcomm Interface (function select and ID). The function's registers are in the USART, SPI, I2C and I2S blocks at the same address."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Flexcomm {
    ptr: *mut u8,
}
unsafe impl Send for Flexcomm {}
unsafe impl Sync for Flexcomm {}
impl Flexcomm {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Function select and Flexcomm ID. Select the function before configuring it (FIFOCFG needs it).<br><br>**WARNING:** Once lock is set, persel can't be changed until this Flexcomm or the device is reset."]
    #[inline(always)]
    pub const fn pselid(self) -> crate::common::Reg<regs::Pselid, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ff8usize) as _) }
    }
    #[doc = "Identification of the selected function."]
    #[inline(always)]
    pub const fn pid(self) -> crate::common::Reg<regs::Pid, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ffcusize) as _) }
    }
}
pub mod regs;
pub mod vals;
