#[doc = "LPC5460x USB1 High-speed Device Controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbhsd {
    ptr: *mut u8,
}
unsafe impl Send for Usbhsd {}
unsafe impl Sync for Usbhsd {}
impl Usbhsd {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Device command/status.<br><br>**WARNING:** setup, dcon_c, dsus_c and dres_c are write-1-to-clear: in `modify()`, set them to false unless they are to be cleared. Writing dsus = 0 while suspended signals remote wake-up, so a `write()` (which starts from 0) can wake the host, and so can a `modify()` if the device suspends between its read and its write."]
    #[inline(always)]
    pub const fn devcmdstat(self) -> crate::common::Reg<regs::Devcmdstat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Info: frame number, last error and revision."]
    #[inline(always)]
    pub const fn info(self) -> crate::common::Reg<regs::Info, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Endpoint command/status list start address."]
    #[inline(always)]
    pub const fn epliststart(self) -> crate::common::Reg<regs::Epliststart, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Data buffer start address."]
    #[inline(always)]
    pub const fn databufstart(self) -> crate::common::Reg<regs::Databufstart, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Link Power Management."]
    #[inline(always)]
    pub const fn lpm(self) -> crate::common::Reg<regs::Lpm, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Endpoint skip.<br><br>**WARNING:** Write 1 to request a skip; the hardware clears the bit when done. Use `write()` with only the endpoints to skip: a `modify()` that reads a pending skip writes it back and can skip the endpoint's next buffer too."]
    #[inline(always)]
    pub const fn epskip(self) -> crate::common::Reg<regs::Epskip, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Endpoint buffer in use. The hardware toggles the bits of double-buffered endpoints: change a bit only while the endpoint has no active buffer."]
    #[inline(always)]
    pub const fn epinuse(self) -> crate::common::Reg<regs::Epinuse, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Endpoint buffer configuration."]
    #[inline(always)]
    pub const fn epbufcfg(self) -> crate::common::Reg<regs::Epbufcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Interrupt status.<br><br>**WARNING:** Write 1 to clear, 0 has no effect: use `write()`, never `modify()`, which would also clear every other pending flag."]
    #[inline(always)]
    pub const fn intstat(self) -> crate::common::Reg<regs::Intstat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Interrupt enable."]
    #[inline(always)]
    pub const fn inten(self) -> crate::common::Reg<regs::Inten, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Set interrupt status.<br><br>**WARNING:** Write 1 to set, 0 has no effect, and reads return INTSTAT: use `write()`. A `modify()` sets again every flag that was pending at its read, including one cleared in between."]
    #[inline(always)]
    pub const fn intsetstat(self) -> crate::common::Reg<regs::Intsetstat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Endpoint data toggle."]
    #[inline(always)]
    pub const fn eptoggle(self) -> crate::common::Reg<regs::Eptoggle, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
}
pub mod regs;
pub mod vals;
