#[doc = "SPI function of a Flexcomm Interface."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Spi {
    ptr: *mut u8,
}
unsafe impl Send for Spi {}
unsafe impl Sync for Spi {}
impl Spi {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Configuration. Change it only while the SPI is disabled and idle (stat.mstidle). Setup order (UM10912 26.6.1): disable the FIFOs (fifocfg), write CFG with enable = 0, enable the FIFOs, then set enable."]
    #[inline(always)]
    pub const fn cfg(self) -> crate::common::Reg<regs::Cfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0400usize) as _) }
    }
    #[doc = "Master-mode delays, in SPI clocks."]
    #[inline(always)]
    pub const fn dly(self) -> crate::common::Reg<regs::Dly, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0404usize) as _) }
    }
    #[doc = "Status.<br><br>**WARNING:** ssa and ssd are write-1-to-clear and writing 1 to endtransfer ends the current transfer: write only the bits to act on with `write()`, never `modify()`, which would clear both flags and could end a transfer."]
    #[inline(always)]
    pub const fn stat(self) -> crate::common::Reg<regs::Stat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0408usize) as _) }
    }
    #[doc = "Interrupt enables. Read: the enables. Write: 1 sets an enable, 0 does nothing (use `write()`)."]
    #[inline(always)]
    pub const fn intenset(self) -> crate::common::Reg<regs::Intenset, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x040cusize) as _) }
    }
    #[doc = "Interrupt enable clear: 1 clears the enable in intenset, 0 does nothing."]
    #[inline(always)]
    pub const fn intenclr(self) -> crate::common::Reg<regs::Intenset, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0410usize) as _) }
    }
    #[doc = "Master clock divider: SCK = FCLK / (divval + 1)."]
    #[inline(always)]
    pub const fn div(self) -> crate::common::Reg<regs::Div, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0424usize) as _) }
    }
    #[doc = "Pending interrupts that are also enabled."]
    #[inline(always)]
    pub const fn intstat(self) -> crate::common::Reg<regs::Intstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0428usize) as _) }
    }
    #[doc = "FIFO configuration. Select the function in PSELID first."]
    #[inline(always)]
    pub const fn fifocfg(self) -> crate::common::Reg<regs::Fifocfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e00usize) as _) }
    }
    #[doc = "FIFO status.<br><br>**WARNING:** txerr and rxerr are write-1-to-clear, the rest is read-only: clear with `write()`."]
    #[inline(always)]
    pub const fn fifostat(self) -> crate::common::Reg<regs::Fifostat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e04usize) as _) }
    }
    #[doc = "FIFO level triggers for interrupts."]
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
    #[doc = "Pending FIFO and peripheral interrupts that are also enabled."]
    #[inline(always)]
    pub const fn fifointstat(self) -> crate::common::Reg<regs::Fifointstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e18usize) as _) }
    }
    #[doc = "Push data and its control bits into the TX FIFO. Every word, halfword or byte write pushes; a word write with a non-zero upper halfword also replaces the control bits (all of them), otherwise the current ones are reused. A receive-only slave still needs one write to make the control bits active."]
    #[inline(always)]
    pub const fn fifowr(self) -> crate::common::Reg<regs::Fifowr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e20usize) as _) }
    }
    #[doc = "Pop received data from the RX FIFO, with the SSEL states.<br><br>**WARNING:** Every CPU read pops the FIFO, so read it once per entry. Debugger reads pop only if fifocfg.popdbg is set; fifordnopop reads without popping."]
    #[inline(always)]
    pub const fn fiford(self) -> crate::common::Reg<regs::Fiford, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e30usize) as _) }
    }
    #[doc = "The next RX entry without popping it."]
    #[inline(always)]
    pub const fn fifordnopop(self) -> crate::common::Reg<regs::Fiford, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e40usize) as _) }
    }
    #[doc = "Module identification (0xE020)."]
    #[inline(always)]
    pub const fn id(self) -> crate::common::Reg<regs::Id, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ffcusize) as _) }
    }
}
pub mod regs;
pub mod vals;
