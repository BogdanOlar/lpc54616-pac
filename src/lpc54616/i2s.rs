#[doc = "I2S function of a Flexcomm Interface (FC6 and FC7)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct I2s {
    ptr: *mut u8,
}
unsafe impl Send for I2s {}
unsafe impl Sync for I2s {}
impl I2s {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Secondary channel pair n + 1."]
    #[inline(always)]
    pub const fn secchannel(self, n: usize) -> Secchannel {
        assert!(n < 3usize);
        unsafe { Secchannel::from_ptr(self.ptr.wrapping_add(0x0usize + n * 32usize) as _) }
    }
    #[doc = "Configuration register 1 for the primary channel pair."]
    #[inline(always)]
    pub const fn cfg1(self) -> crate::common::Reg<regs::Cfg1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c00usize) as _) }
    }
    #[doc = "Configuration register 2 for the primary channel pair."]
    #[inline(always)]
    pub const fn cfg2(self) -> crate::common::Reg<regs::Cfg2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c04usize) as _) }
    }
    #[doc = "Status of the primary channel pair.<br><br>**WARNING:** slvfrmerr is write-1-to-clear, the rest read-only: clear with `write()`."]
    #[inline(always)]
    pub const fn stat(self) -> crate::common::Reg<regs::Stat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c08usize) as _) }
    }
    #[doc = "Clock divider, used by all channel pairs."]
    #[inline(always)]
    pub const fn div(self) -> crate::common::Reg<regs::Div, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c1cusize) as _) }
    }
    #[doc = "FIFO configuration and enable."]
    #[inline(always)]
    pub const fn fifocfg(self) -> crate::common::Reg<regs::Fifocfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e00usize) as _) }
    }
    #[doc = "FIFO status.<br><br>**WARNING:** txerr and rxerr are write-1-to-clear, the rest read-only: clear with `write()`."]
    #[inline(always)]
    pub const fn fifostat(self) -> crate::common::Reg<regs::Fifostat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e04usize) as _) }
    }
    #[doc = "FIFO level triggers for interrupts and DMA."]
    #[inline(always)]
    pub const fn fifotrig(self) -> crate::common::Reg<regs::Fifotrig, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e08usize) as _) }
    }
    #[doc = "FIFO interrupt enables. Read: the enables. Write: 1 sets an enable, 0 does nothing (use `write()`)."]
    #[inline(always)]
    pub const fn fifointenset(self) -> crate::common::Reg<regs::Fifointenset, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e10usize) as _) }
    }
    #[doc = "FIFO interrupt enable clear: 1 clears the enable, 0 does nothing. Reads return the enables."]
    #[inline(always)]
    pub const fn fifointenclr(self) -> crate::common::Reg<regs::Fifointenset, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e14usize) as _) }
    }
    #[doc = "Pending FIFO interrupts that are also enabled."]
    #[inline(always)]
    pub const fn fifointstat(self) -> crate::common::Reg<regs::Fifointstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e18usize) as _) }
    }
    #[doc = "Push data into the TX FIFO."]
    #[inline(always)]
    pub const fn fifowr(self) -> crate::common::Reg<u32, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e20usize) as _) }
    }
    #[doc = "Upper data bits for 2x 24-bit data without DMA."]
    #[inline(always)]
    pub const fn fifowr48h(self) -> crate::common::Reg<regs::Fifowr48h, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e24usize) as _) }
    }
    #[doc = "Pop data from the RX FIFO.<br><br>**WARNING:** Every CPU read pops the FIFO. fifordnopop reads without popping."]
    #[inline(always)]
    pub const fn fiford(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e30usize) as _) }
    }
    #[doc = "Upper data bits for 2x 24-bit data without DMA."]
    #[inline(always)]
    pub const fn fiford48h(self) -> crate::common::Reg<regs::Fiford48h, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e34usize) as _) }
    }
    #[doc = "The next RX entry without popping it."]
    #[inline(always)]
    pub const fn fifordnopop(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e40usize) as _) }
    }
    #[doc = "Upper data bits of the next RX entry without popping it."]
    #[inline(always)]
    pub const fn fiford48hnopop(self) -> crate::common::Reg<regs::Fiford48h, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e44usize) as _) }
    }
    #[doc = "Module identification (0xE090)."]
    #[inline(always)]
    pub const fn id(self) -> crate::common::Reg<regs::Id, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ffcusize) as _) }
    }
}
#[doc = "Secondary channel pair."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Secchannel {
    ptr: *mut u8,
}
unsafe impl Send for Secchannel {}
unsafe impl Sync for Secchannel {}
impl Secchannel {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Configuration register 1 for the channel pair."]
    #[inline(always)]
    pub const fn pcfg1(self) -> crate::common::Reg<regs::Pcfg1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c20usize) as _) }
    }
    #[doc = "Configuration register 2 for the channel pair."]
    #[inline(always)]
    pub const fn pcfg2(self) -> crate::common::Reg<regs::Pcfg2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c24usize) as _) }
    }
    #[doc = "Status of the channel pair.<br><br>**WARNING:** slvfrmerr is write-1-to-clear, the rest read-only: clear with `write()`."]
    #[inline(always)]
    pub const fn pstat(self) -> crate::common::Reg<regs::Stat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c28usize) as _) }
    }
}
pub mod regs;
pub mod vals;
