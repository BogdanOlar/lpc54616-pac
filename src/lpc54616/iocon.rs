#[doc = "LPC5411x I/O pin configuration (IOCON)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Iocon {
    ptr: *mut u8,
}
unsafe impl Send for Iocon {}
unsafe impl Sync for Iocon {}
impl Iocon {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Pin n = port*32 + pin (PIOp_q is pin(p*32 + q)). Pins that don't exist on the package (and PIO5_11..31 on every package) are reserved."]
    #[inline(always)]
    pub const fn pin(self, n: usize) -> crate::common::Reg<regs::Pio, crate::common::RW> {
        assert!(n < 192usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 4usize) as _) }
    }
}
pub mod regs;
pub mod vals;
