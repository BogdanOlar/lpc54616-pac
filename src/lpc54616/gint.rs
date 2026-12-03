#[doc = "Group GPIO input interrupt."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gint {
    ptr: *mut u8,
}
unsafe impl Send for Gint {}
unsafe impl Sync for Gint {}
impl Gint {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Group interrupt control.<br><br>**WARNING:** int is write-1-to-clear in a configuration register: a `modify()` that changes comb or trig also clears a pending interrupt, and a `write()` that clears int must set comb and trig again."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Polarity of port n pins (n = 0, 1): bit k = PIOn_k, 1 = active HIGH (reset), 0 = active LOW."]
    #[inline(always)]
    pub const fn port_pol(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize + n * 4usize) as _) }
    }
    #[doc = "Port n pins (n = 0, 1) contributing to the group interrupt: bit k = PIOn_k. The pins must not be in analog mode (iocon digimode)."]
    #[inline(always)]
    pub const fn port_ena(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize + n * 4usize) as _) }
    }
}
pub mod regs;
pub mod vals;
