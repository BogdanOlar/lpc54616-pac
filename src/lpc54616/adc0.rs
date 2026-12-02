#[doc = "LPC5411x 12-bit ADC controller (ADC)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Adc0 {
    ptr: *mut u8,
}
unsafe impl Send for Adc0 {}
unsafe impl Sync for Adc0 {}
impl Adc0 {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "ADC Control register. Contains the clock divide value, resolution selection, sampling time selection, and mode controls."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Input Select. Allows selection of the temperature sensor as an alternate input to ADC channel 0."]
    #[inline(always)]
    pub const fn insel(self) -> crate::common::Reg<regs::Insel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "ADC Conversion Sequence-n control register: Controls triggering and channel selection for conversion sequence-n. Also specifies interrupt mode for sequence-n."]
    #[inline(always)]
    pub const fn seq_ctrl(self, n: usize) -> crate::common::Reg<regs::SeqCtrl, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize + n * 4usize) as _) }
    }
    #[doc = "ADC Sequence-n Global Data register. This register contains the result of the most recent ADC conversion performed under sequence-n."]
    #[inline(always)]
    pub const fn seq_gdat(self, n: usize) -> crate::common::Reg<regs::SeqGdat, crate::common::R> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize + n * 4usize) as _) }
    }
    #[doc = "ADC Channel 0 Data register. This register contains the result of the most recent conversion completed on channel 0."]
    #[inline(always)]
    pub const fn dat(self, n: usize) -> crate::common::Reg<regs::Dat, crate::common::R> {
        assert!(n < 12usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize + n * 4usize) as _) }
    }
    #[doc = "ADC Low Compare Threshold register 0: Contains the lower threshold level for automatic threshold comparison for any channels linked to threshold pair 0."]
    #[inline(always)]
    pub const fn thr0_low(self) -> crate::common::Reg<regs::Thr0Low, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "ADC Low Compare Threshold register 1: Contains the lower threshold level for automatic threshold comparison for any channels linked to threshold pair 1."]
    #[inline(always)]
    pub const fn thr1_low(self) -> crate::common::Reg<regs::Thr1Low, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "ADC High Compare Threshold register 0: Contains the upper threshold level for automatic threshold comparison for any channels linked to threshold pair 0."]
    #[inline(always)]
    pub const fn thr0_high(self) -> crate::common::Reg<regs::Thr0High, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "ADC High Compare Threshold register 1: Contains the upper threshold level for automatic threshold comparison for any channels linked to threshold pair 1."]
    #[inline(always)]
    pub const fn thr1_high(self) -> crate::common::Reg<regs::Thr1High, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "ADC Channel-Threshold Select register. Specifies which set of threshold compare registers are to be used for each channel."]
    #[inline(always)]
    pub const fn chan_thrsel(self) -> crate::common::Reg<regs::ChanThrsel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "ADC Interrupt Enable register. This register contains enable bits that enable the sequence-A, sequence-B, threshold compare and data overrun interrupts to be generated."]
    #[inline(always)]
    pub const fn inten(self) -> crate::common::Reg<regs::Inten, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x64usize) as _) }
    }
    #[doc = "ADC Flags register. Contains the four interrupt/DMA trigger flags and the individual component overrun and threshold-compare flags. (The overrun bits replicate information stored in the result registers)."]
    #[inline(always)]
    pub const fn flags(self) -> crate::common::Reg<regs::Flags, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize) as _) }
    }
    #[doc = "ADC Startup register."]
    #[inline(always)]
    pub const fn startup(self) -> crate::common::Reg<regs::Startup, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x6cusize) as _) }
    }
    #[doc = "ADC Calibration register."]
    #[inline(always)]
    pub const fn calib(self) -> crate::common::Reg<regs::Calib, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
}
pub mod regs;
pub mod vals;
