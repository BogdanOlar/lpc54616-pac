#[doc = "I2C function of a Flexcomm Interface (master, slave and monitor)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct I2c {
    ptr: *mut u8,
}
unsafe impl Send for I2c {}
unsafe impl Sync for I2c {}
impl I2c {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Configuration of the master, slave and monitor functions."]
    #[inline(always)]
    pub const fn cfg(self) -> crate::common::Reg<regs::Cfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0800usize) as _) }
    }
    #[doc = "Status of the master, slave and monitor functions.<br><br>**WARNING:** Mixes read-only state with write-1-to-clear flags (mstarbloss, mstststperr, slvdesel, monov, monidle, eventtimeout, scltimeout): clear with `write()`, never `modify()`, which would clear every pending flag."]
    #[inline(always)]
    pub const fn stat(self) -> crate::common::Reg<regs::Stat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0804usize) as _) }
    }
    #[doc = "Interrupt enables. Read: the enables. Write: 1 sets an enable, 0 does nothing (use `write()`)."]
    #[inline(always)]
    pub const fn intenset(self) -> crate::common::Reg<regs::Intenset, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0808usize) as _) }
    }
    #[doc = "Interrupt enable clear: 1 clears the enable in intenset, 0 does nothing."]
    #[inline(always)]
    pub const fn intenclr(self) -> crate::common::Reg<regs::Intenset, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x080cusize) as _) }
    }
    #[doc = "Time-out for stat.eventtimeout and stat.scltimeout. To change it while running: disable time-outs (cfg.timeouten), write, re-enable."]
    #[inline(always)]
    pub const fn timeout(self) -> crate::common::Reg<regs::Timeout, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0810usize) as _) }
    }
    #[doc = "I2C function clock = FCLK / (divval + 1): the time base of msttime, timeout and some slave timing."]
    #[inline(always)]
    pub const fn clkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0814usize) as _) }
    }
    #[doc = "Pending interrupts that are also enabled."]
    #[inline(always)]
    pub const fn intstat(self) -> crate::common::Reg<regs::Intstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0818usize) as _) }
    }
    #[doc = "Master control. Write it only while stat.mstpending is set (or to clear mstdma after a DMA transfer).<br><br>**WARNING:** Always `write()` the complete value, never `modify()`: mststart and mststop are not self-clearing, so OR-ing new bits in can repeat a Start or Stop. In the idle and NACK states, set mstdma together with or after mstcontinue."]
    #[inline(always)]
    pub const fn mstctl(self) -> crate::common::Reg<regs::Mstctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0820usize) as _) }
    }
    #[doc = "Master SCL low and high times, in I2C function clocks."]
    #[inline(always)]
    pub const fn msttime(self) -> crate::common::Reg<regs::Msttime, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0824usize) as _) }
    }
    #[doc = "Master data: read the last byte received, write the byte to send."]
    #[inline(always)]
    pub const fn mstdat(self) -> crate::common::Reg<regs::Mstdat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0828usize) as _) }
    }
    #[doc = "Slave control. Write it only while stat.slvpending is set. In the address state, set slvdma together with or after slvcontinue.<br><br>**WARNING:** Erratum I2C.1: autoack is unreliable when the CPU clock is 3x the Flexcomm clock (FCLK) or more (keep FCLK equal to or half the CPU clock)."]
    #[inline(always)]
    pub const fn slvctl(self) -> crate::common::Reg<regs::Slvctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0840usize) as _) }
    }
    #[doc = "Slave data: read the last byte received, write the byte to send."]
    #[inline(always)]
    pub const fn slvdat(self) -> crate::common::Reg<regs::Slvdat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0844usize) as _) }
    }
    #[doc = "Slave address n (0 to 3). Only slvadr(0) has autonack and the qualifier (slvqual0). Use address 0 for the general call."]
    #[inline(always)]
    pub const fn slvadr(self, n: usize) -> crate::common::Reg<regs::Slvadr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0848usize + n * 4usize) as _)
        }
    }
    #[doc = "Qualifier for slave address 0."]
    #[inline(always)]
    pub const fn slvqual0(self) -> crate::common::Reg<regs::Slvqual0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0858usize) as _) }
    }
    #[doc = "Monitor data: every byte on the bus, with Start, repeated Start and NACK.<br><br>**WARNING:** A read clears stat.monrdy (a debugger view of the register too)."]
    #[inline(always)]
    pub const fn monrxdat(self) -> crate::common::Reg<regs::Monrxdat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0880usize) as _) }
    }
    #[doc = "Module identification (0xE030)."]
    #[inline(always)]
    pub const fn id(self) -> crate::common::Reg<regs::Id, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ffcusize) as _) }
    }
}
pub mod regs;
pub mod vals;
