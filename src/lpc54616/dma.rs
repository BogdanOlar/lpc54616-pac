#[doc = "DMA channel."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Channel {
    ptr: *mut u8,
}
unsafe impl Send for Channel {}
unsafe impl Sync for Channel {}
impl Channel {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Channel configuration."]
    #[inline(always)]
    pub const fn cfg(self) -> crate::common::Reg<regs::Cfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Channel control and status."]
    #[inline(always)]
    pub const fn ctlstat(self) -> crate::common::Reg<regs::Ctlstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Transfer configuration of the current descriptor. Writing it (with enableset) starts a transfer; the controller reloads it from the next descriptor when reload is set.<br><br>**WARNING:** xfercount counts down while the transfer runs and reads 0x3FF when done, so a `modify()` writes a live count back (after completion: 0x3FF = 1024 transfers). Write the whole configuration with `write()` while the channel is not active."]
    #[inline(always)]
    pub const fn xfercfg(self) -> crate::common::Reg<regs::Xfercfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
}
#[doc = "DMA controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dma {
    ptr: *mut u8,
}
unsafe impl Send for Dma {}
unsafe impl Sync for Dma {}
impl Dma {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "DMA control. Disabling the controller clears any asserted triggers."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Interrupt status summary."]
    #[inline(always)]
    pub const fn intstat(self) -> crate::common::Reg<regs::Intstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Address of the channel descriptor table: 30 descriptors of 16 bytes (channel n at offset 16 * n), aligned to 512 bytes (bits 8:0 are reserved). Each descriptor holds: reserved (in reload descriptors: the transfer configuration, laid out as xfercfg), source end address, destination end address, link to the next descriptor (16-byte aligned)."]
    #[inline(always)]
    pub const fn srambase(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Channel enable: reads return the enables, writing 1 enables a channel. Disabling (enableclr) pauses a channel without resetting it.<br><br>**WARNING:** Use `write()` with only the channels to enable: a `modify()` re-enables every channel that was enabled at its read, undoing an `enableclr` from another context in between."]
    #[inline(always)]
    pub const fn enableset(self) -> crate::common::Reg<regs::Enable, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Channel enable clear: writing 1 disables a channel."]
    #[inline(always)]
    pub const fn enableclr(self) -> crate::common::Reg<regs::Enable, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Channel active: a transfer has started and its last descriptor hasn't completed. Stays set across a whole descriptor chain."]
    #[inline(always)]
    pub const fn active(self) -> crate::common::Reg<regs::Active, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Channel busy: operations of the channel are still in the controller's pipeline (wait for 0 after disabling, before abort)."]
    #[inline(always)]
    pub const fn busy(self) -> crate::common::Reg<regs::Busy, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Error interrupt flags.<br><br>**WARNING:** Write 1 to clear, 0 has no effect: use `write()` with only the flags to clear, never `modify()`, which would also clear the error flags of every other channel."]
    #[inline(always)]
    pub const fn errint(self) -> crate::common::Reg<regs::Errint, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "Interrupt enable: reads return the enables, writing 1 enables a channel's interrupts (A and B; error interrupts always reach the DMA IRQ).<br><br>**WARNING:** Use `write()` with only the channels to enable: a `modify()` re-enables every interrupt that was enabled at its read, undoing an `intenclr` from another context in between."]
    #[inline(always)]
    pub const fn intenset(self) -> crate::common::Reg<regs::Inten, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "Interrupt enable clear: writing 1 disables a channel's interrupts."]
    #[inline(always)]
    pub const fn intenclr(self) -> crate::common::Reg<regs::Inten, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "Interrupt A flags: set when a descriptor with xfercfg.setinta is exhausted.<br><br>**WARNING:** Write 1 to clear, 0 has no effect: use `write()` with only the flags to clear, never `modify()`, which would also clear the flags of every other channel."]
    #[inline(always)]
    pub const fn inta(self) -> crate::common::Reg<regs::Inta, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "Interrupt B flags: set when a descriptor with xfercfg.setintb is exhausted.<br><br>**WARNING:** Write 1 to clear, 0 has no effect: use `write()` with only the flags to clear, never `modify()`, which would also clear the flags of every other channel."]
    #[inline(always)]
    pub const fn intb(self) -> crate::common::Reg<regs::Intb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "Set valid: writing 1 validates the channel's current descriptor (sets ctlstat.validpending if the descriptor has cfgvalid = 0, which is then consumed when the controller reaches it)."]
    #[inline(always)]
    pub const fn setvalid(self) -> crate::common::Reg<regs::Setvalid, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize) as _) }
    }
    #[doc = "Set trigger: writing 1 sets the channel's trigger (software trigger)."]
    #[inline(always)]
    pub const fn settrig(self) -> crate::common::Reg<regs::Settrig, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
    #[doc = "Abort: writing 1 aborts the channel's operation. First disable the channel (enableclr) and wait until busy is 0; abort keeps it from resuming an incomplete operation when enabled again."]
    #[inline(always)]
    pub const fn abort(self) -> crate::common::Reg<regs::Abort, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x78usize) as _) }
    }
    #[doc = "Channel n (0 to 29). Peripheral requests: n < 16: Flexcomm n / 2 (even n RX / I2C slave, odd n TX / I2C master); 16, 17: DMIC channel 0, 1; 18: SPIFI; 19: SHA; 20..23: Flexcomm 8 RX/TX, Flexcomm 9 RX/TX; 24..27: SMARTCARD0 RX/TX, SMARTCARD1 RX/TX; 28, 29: none. Trigger input: inputmux.dma_itrig_inmux(n)."]
    #[inline(always)]
    pub const fn channel(self, n: usize) -> Channel {
        assert!(n < 30usize);
        unsafe { Channel::from_ptr(self.ptr.wrapping_add(0x0400usize + n * 16usize) as _) }
    }
}
pub mod regs;
pub mod vals;
