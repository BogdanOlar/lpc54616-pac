#[doc = "12-bit ADC: 12 channels, two conversion sequences (A, B), threshold compare."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Adc {
    ptr: *mut u8,
}
unsafe impl Send for Adc {}
unsafe impl Sync for Adc {}
impl Adc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Clock divider, resolution, sampling time and mode."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Input select: the temperature sensor as an alternative input of channel 0."]
    #[inline(always)]
    pub const fn insel(self) -> crate::common::Reg<regs::Insel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Conversion sequence n (A, B): trigger, channels and interrupt mode."]
    #[inline(always)]
    pub const fn seq_ctrl(self, n: usize) -> crate::common::Reg<regs::SeqCtrl, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize + n * 4usize) as _) }
    }
    #[doc = "Last result of sequence n (A, B).<br><br>**WARNING:** A read clears datavalid and overrun (and flags.seqn_int in end-of-conversion mode); a debugger view does too."]
    #[inline(always)]
    pub const fn seq_gdat(self, n: usize) -> crate::common::Reg<regs::SeqGdat, crate::common::R> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize + n * 4usize) as _) }
    }
    #[doc = "Last result of channel n.<br><br>**WARNING:** A read clears datavalid and overrun (and flags.overrun(n)); a debugger view does too."]
    #[inline(always)]
    pub const fn dat(self, n: usize) -> crate::common::Reg<regs::Dat, crate::common::R> {
        assert!(n < 12usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize + n * 4usize) as _) }
    }
    #[doc = "Low threshold of threshold pair n."]
    #[inline(always)]
    pub const fn thr_low(self, n: usize) -> crate::common::Reg<regs::ThrLow, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize + n * 4usize) as _) }
    }
    #[doc = "High threshold of threshold pair n."]
    #[inline(always)]
    pub const fn thr_high(self, n: usize) -> crate::common::Reg<regs::ThrHigh, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize + n * 4usize) as _) }
    }
    #[doc = "Threshold pair of each channel."]
    #[inline(always)]
    pub const fn chan_thrsel(self) -> crate::common::Reg<regs::ChanThrsel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "Interrupt enables: sequence A/B, threshold compare per channel, overrun."]
    #[inline(always)]
    pub const fn inten(self) -> crate::common::Reg<regs::Inten, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x64usize) as _) }
    }
    #[doc = "Interrupt and DMA flags.<br><br>**WARNING:** thcmp(n) and, in end-of-sequence mode, seqa_int/seqb_int are write-1-to-clear; the overrun bits mirror the data registers (cleared by reading them). Clear with `write()`, never `modify()`."]
    #[inline(always)]
    pub const fn flags(self) -> crate::common::Reg<regs::Flags, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize) as _) }
    }
    #[doc = "Startup."]
    #[inline(always)]
    pub const fn startup(self) -> crate::common::Reg<regs::Startup, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x6cusize) as _) }
    }
    #[doc = "Calibration."]
    #[inline(always)]
    pub const fn calib(self) -> crate::common::Reg<regs::Calib, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
}
pub mod regs;
pub mod vals;
