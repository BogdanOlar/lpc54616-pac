#[doc = "Capture control, per capture channel n. Both edges may be enabled together. A channel used as the count input (ctcr.cinsel in counter mode) must have all three bits clear."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ccr(pub u32);
impl Ccr {
    #[doc = "Load cr(n) with TC on a rising edge of capture input n."]
    #[must_use]
    #[inline(always)]
    pub const fn capre(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 0usize + n * 3usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Load cr(n) with TC on a rising edge of capture input n."]
    #[inline(always)]
    pub const fn set_capre(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 0usize + n * 3usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Load cr(n) with TC on a falling edge of capture input n."]
    #[must_use]
    #[inline(always)]
    pub const fn capfe(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 1usize + n * 3usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Load cr(n) with TC on a falling edge of capture input n."]
    #[inline(always)]
    pub const fn set_capfe(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 1usize + n * 3usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Interrupt when cr(n) is loaded."]
    #[must_use]
    #[inline(always)]
    pub const fn capi(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 2usize + n * 3usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Interrupt when cr(n) is loaded."]
    #[inline(always)]
    pub const fn set_capi(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 2usize + n * 3usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Ccr {
    #[inline(always)]
    fn default() -> Ccr {
        Ccr(0)
    }
}
impl core::fmt::Debug for Ccr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ccr")
            .field("capre[0]", &self.capre(0usize))
            .field("capre[1]", &self.capre(1usize))
            .field("capre[2]", &self.capre(2usize))
            .field("capre[3]", &self.capre(3usize))
            .field("capfe[0]", &self.capfe(0usize))
            .field("capfe[1]", &self.capfe(1usize))
            .field("capfe[2]", &self.capfe(2usize))
            .field("capfe[3]", &self.capfe(3usize))
            .field("capi[0]", &self.capi(0usize))
            .field("capi[1]", &self.capi(1usize))
            .field("capi[2]", &self.capi(2usize))
            .field("capi[3]", &self.capi(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ccr {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ccr {{ capre[0]: {=bool:?}, capre[1]: {=bool:?}, capre[2]: {=bool:?}, capre[3]: {=bool:?}, capfe[0]: {=bool:?}, capfe[1]: {=bool:?}, capfe[2]: {=bool:?}, capfe[3]: {=bool:?}, capi[0]: {=bool:?}, capi[1]: {=bool:?}, capi[2]: {=bool:?}, capi[3]: {=bool:?} }}" , self . capre (0usize) , self . capre (1usize) , self . capre (2usize) , self . capre (3usize) , self . capfe (0usize) , self . capfe (1usize) , self . capfe (2usize) , self . capfe (3usize) , self . capi (0usize) , self . capi (1usize) , self . capi (2usize) , self . capi (3usize))
    }
}
#[doc = "Count Control Register. The CTCR selects between Timer and Counter mode, and in Counter mode selects the signal and edge(s) for counting."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctcr(pub u32);
impl Ctcr {
    #[doc = "Counter/Timer Mode This field selects which rising APB bus clock edges can increment Timer's Prescale Counter (PC), or clear PC and increment Timer Counter (TC). Timer Mode: the TC is incremented when the Prescale Counter matches the Prescale Register."]
    #[must_use]
    #[inline(always)]
    pub const fn ctmode(&self) -> super::vals::Ctmode {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Ctmode::from_bits(val as u8)
    }
    #[doc = "Counter/Timer Mode This field selects which rising APB bus clock edges can increment Timer's Prescale Counter (PC), or clear PC and increment Timer Counter (TC). Timer Mode: the TC is incremented when the Prescale Counter matches the Prescale Register."]
    #[inline(always)]
    pub const fn set_ctmode(&mut self, val: super::vals::Ctmode) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "Count Input Select When bits 1:0 in this register are not 00, these bits select which CAP pin is sampled for clocking. Note: If Counter mode is selected for a particular CAPn input in the CTCR, the 3 bits for that input in the Capture Control Register (CCR) must be programmed as 000. However, capture and/or interrupt can be selected for the other 3 CAPn inputs in the same timer."]
    #[must_use]
    #[inline(always)]
    pub const fn cinsel(&self) -> super::vals::Cinsel {
        let val = (self.0 >> 2usize) & 0x03;
        super::vals::Cinsel::from_bits(val as u8)
    }
    #[doc = "Count Input Select When bits 1:0 in this register are not 00, these bits select which CAP pin is sampled for clocking. Note: If Counter mode is selected for a particular CAPn input in the CTCR, the 3 bits for that input in the Capture Control Register (CCR) must be programmed as 000. However, capture and/or interrupt can be selected for the other 3 CAPn inputs in the same timer."]
    #[inline(always)]
    pub const fn set_cinsel(&mut self, val: super::vals::Cinsel) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
    }
    #[doc = "Setting this bit to 1 enables clearing of the timer and the prescaler when the capture-edge event specified in bits 7:5 occurs."]
    #[must_use]
    #[inline(always)]
    pub const fn encc(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Setting this bit to 1 enables clearing of the timer and the prescaler when the capture-edge event specified in bits 7:5 occurs."]
    #[inline(always)]
    pub const fn set_encc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Edge select. When bit 4 is 1, these bits select which capture input edge will cause the timer and prescaler to be cleared. These bits have no effect when bit 4 is low. Values 0x2 to 0x3 and 0x6 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn selcc(&self) -> super::vals::Selcc {
        let val = (self.0 >> 5usize) & 0x07;
        super::vals::Selcc::from_bits(val as u8)
    }
    #[doc = "Edge select. When bit 4 is 1, these bits select which capture input edge will cause the timer and prescaler to be cleared. These bits have no effect when bit 4 is low. Values 0x2 to 0x3 and 0x6 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_selcc(&mut self, val: super::vals::Selcc) {
        self.0 = (self.0 & !(0x07 << 5usize)) | (((val.to_bits() as u32) & 0x07) << 5usize);
    }
}
impl Default for Ctcr {
    #[inline(always)]
    fn default() -> Ctcr {
        Ctcr(0)
    }
}
impl core::fmt::Debug for Ctcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ctcr")
            .field("ctmode", &self.ctmode())
            .field("cinsel", &self.cinsel())
            .field("encc", &self.encc())
            .field("selcc", &self.selcc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctcr {{ ctmode: {:?}, cinsel: {:?}, encc: {=bool:?}, selcc: {:?} }}",
            self.ctmode(),
            self.cinsel(),
            self.encc(),
            self.selcc()
        )
    }
}
#[doc = "External match control and status, per match channel n. In PWM mode (pwmc.pwmen(n)) the PWM rules drive the output instead."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Emr(pub u32);
impl Emr {
    #[doc = "State of match output MATn (driven to the pin if IOCON selects it). Writable, to set the initial level."]
    #[must_use]
    #[inline(always)]
    pub const fn em(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "State of match output MATn (driven to the pin if IOCON selects it). Writable, to set the initial level."]
    #[inline(always)]
    pub const fn set_em(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "What a match on mr(n) does to em(n)."]
    #[must_use]
    #[inline(always)]
    pub const fn emc(&self, n: usize) -> super::vals::Emc {
        assert!(n < 4usize);
        let offs = 4usize + n * 2usize;
        let val = (self.0 >> offs) & 0x03;
        super::vals::Emc::from_bits(val as u8)
    }
    #[doc = "What a match on mr(n) does to em(n)."]
    #[inline(always)]
    pub const fn set_emc(&mut self, n: usize, val: super::vals::Emc) {
        assert!(n < 4usize);
        let offs = 4usize + n * 2usize;
        self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
    }
}
impl Default for Emr {
    #[inline(always)]
    fn default() -> Emr {
        Emr(0)
    }
}
impl core::fmt::Debug for Emr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Emr")
            .field("em[0]", &self.em(0usize))
            .field("em[1]", &self.em(1usize))
            .field("em[2]", &self.em(2usize))
            .field("em[3]", &self.em(3usize))
            .field("emc[0]", &self.emc(0usize))
            .field("emc[1]", &self.emc(1usize))
            .field("emc[2]", &self.emc(2usize))
            .field("emc[3]", &self.emc(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Emr {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Emr {{ em[0]: {=bool:?}, em[1]: {=bool:?}, em[2]: {=bool:?}, em[3]: {=bool:?}, emc[0]: {:?}, emc[1]: {:?}, emc[2]: {:?}, emc[3]: {:?} }}" , self . em (0usize) , self . em (1usize) , self . em (2usize) , self . em (3usize) , self . emc (0usize) , self . emc (1usize) , self . emc (2usize) , self . emc (3usize))
    }
}
#[doc = "Interrupt flags, per match channel and capture channel n."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ir(pub u32);
impl Ir {
    #[doc = "Match channel n interrupt flag. Clearing it also clears the channel's DMA request (MR0 and MR1 only)."]
    #[must_use]
    #[inline(always)]
    pub const fn mrint(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Match channel n interrupt flag. Clearing it also clears the channel's DMA request (MR0 and MR1 only)."]
    #[inline(always)]
    pub const fn set_mrint(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Capture channel n interrupt flag."]
    #[must_use]
    #[inline(always)]
    pub const fn crint(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 4usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Capture channel n interrupt flag."]
    #[inline(always)]
    pub const fn set_crint(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 4usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Ir {
    #[inline(always)]
    fn default() -> Ir {
        Ir(0)
    }
}
impl core::fmt::Debug for Ir {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ir")
            .field("mrint[0]", &self.mrint(0usize))
            .field("mrint[1]", &self.mrint(1usize))
            .field("mrint[2]", &self.mrint(2usize))
            .field("mrint[3]", &self.mrint(3usize))
            .field("crint[0]", &self.crint(0usize))
            .field("crint[1]", &self.crint(1usize))
            .field("crint[2]", &self.crint(2usize))
            .field("crint[3]", &self.crint(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ir {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ir {{ mrint[0]: {=bool:?}, mrint[1]: {=bool:?}, mrint[2]: {=bool:?}, mrint[3]: {=bool:?}, crint[0]: {=bool:?}, crint[1]: {=bool:?}, crint[2]: {=bool:?}, crint[3]: {=bool:?} }}" , self . mrint (0usize) , self . mrint (1usize) , self . mrint (2usize) , self . mrint (3usize) , self . crint (0usize) , self . crint (1usize) , self . crint (2usize) , self . crint (3usize))
    }
}
#[doc = "Match control, per match channel n."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mcr(pub u32);
impl Mcr {
    #[doc = "Interrupt when mr(n) matches TC."]
    #[must_use]
    #[inline(always)]
    pub const fn mri(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 0usize + n * 3usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Interrupt when mr(n) matches TC."]
    #[inline(always)]
    pub const fn set_mri(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 0usize + n * 3usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Reset TC when mr(n) matches it."]
    #[must_use]
    #[inline(always)]
    pub const fn mrr(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 1usize + n * 3usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Reset TC when mr(n) matches it."]
    #[inline(always)]
    pub const fn set_mrr(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 1usize + n * 3usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Stop TC and PC (and clear tcr.cen) when mr(n) matches TC."]
    #[must_use]
    #[inline(always)]
    pub const fn mrs(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 2usize + n * 3usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Stop TC and PC (and clear tcr.cen) when mr(n) matches TC."]
    #[inline(always)]
    pub const fn set_mrs(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 2usize + n * 3usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Reload mr(n) from msr(n) whenever TC is reset to 0 (by a match or by tcr.crst)."]
    #[must_use]
    #[inline(always)]
    pub const fn mrrl(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 24usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Reload mr(n) from msr(n) whenever TC is reset to 0 (by a match or by tcr.crst)."]
    #[inline(always)]
    pub const fn set_mrrl(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 24usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Mcr {
    #[inline(always)]
    fn default() -> Mcr {
        Mcr(0)
    }
}
impl core::fmt::Debug for Mcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mcr")
            .field("mri[0]", &self.mri(0usize))
            .field("mri[1]", &self.mri(1usize))
            .field("mri[2]", &self.mri(2usize))
            .field("mri[3]", &self.mri(3usize))
            .field("mrr[0]", &self.mrr(0usize))
            .field("mrr[1]", &self.mrr(1usize))
            .field("mrr[2]", &self.mrr(2usize))
            .field("mrr[3]", &self.mrr(3usize))
            .field("mrs[0]", &self.mrs(0usize))
            .field("mrs[1]", &self.mrs(1usize))
            .field("mrs[2]", &self.mrs(2usize))
            .field("mrs[3]", &self.mrs(3usize))
            .field("mrrl[0]", &self.mrrl(0usize))
            .field("mrrl[1]", &self.mrrl(1usize))
            .field("mrrl[2]", &self.mrrl(2usize))
            .field("mrrl[3]", &self.mrrl(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mcr {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Mcr {{ mri[0]: {=bool:?}, mri[1]: {=bool:?}, mri[2]: {=bool:?}, mri[3]: {=bool:?}, mrr[0]: {=bool:?}, mrr[1]: {=bool:?}, mrr[2]: {=bool:?}, mrr[3]: {=bool:?}, mrs[0]: {=bool:?}, mrs[1]: {=bool:?}, mrs[2]: {=bool:?}, mrs[3]: {=bool:?}, mrrl[0]: {=bool:?}, mrrl[1]: {=bool:?}, mrrl[2]: {=bool:?}, mrrl[3]: {=bool:?} }}" , self . mri (0usize) , self . mri (1usize) , self . mri (2usize) , self . mri (3usize) , self . mrr (0usize) , self . mrr (1usize) , self . mrr (2usize) , self . mrr (3usize) , self . mrs (0usize) , self . mrs (1usize) , self . mrs (2usize) , self . mrs (3usize) , self . mrrl (0usize) , self . mrrl (1usize) , self . mrrl (2usize) , self . mrrl (3usize))
    }
}
#[doc = "PWM control, per match channel n. Up to three PWM outputs; one more match channel (MR3 recommended) sets the cycle with mcr.mrr."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pwmc(pub u32);
impl Pwmc {
    #[doc = "true: MATn is a single-edge PWM output. false: MATn is controlled by emr.em(n)."]
    #[must_use]
    #[inline(always)]
    pub const fn pwmen(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "true: MATn is a single-edge PWM output. false: MATn is controlled by emr.em(n)."]
    #[inline(always)]
    pub const fn set_pwmen(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Pwmc {
    #[inline(always)]
    fn default() -> Pwmc {
        Pwmc(0)
    }
}
impl core::fmt::Debug for Pwmc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pwmc")
            .field("pwmen[0]", &self.pwmen(0usize))
            .field("pwmen[1]", &self.pwmen(1usize))
            .field("pwmen[2]", &self.pwmen(2usize))
            .field("pwmen[3]", &self.pwmen(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pwmc {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pwmc {{ pwmen[0]: {=bool:?}, pwmen[1]: {=bool:?}, pwmen[2]: {=bool:?}, pwmen[3]: {=bool:?} }}" , self . pwmen (0usize) , self . pwmen (1usize) , self . pwmen (2usize) , self . pwmen (3usize))
    }
}
#[doc = "Timer control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tcr(pub u32);
impl Tcr {
    #[doc = "Counter enable: TC and PC count. Cleared by the hardware on a stop-on-match (mcr.mrs)."]
    #[must_use]
    #[inline(always)]
    pub const fn cen(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Counter enable: TC and PC count. Cleared by the hardware on a stop-on-match (mcr.mrs)."]
    #[inline(always)]
    pub const fn set_cen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Counter reset: TC and PC are reset on the next APB clock edge and held at 0 until crst is cleared again. Also reloads the match registers enabled in mcr.mrrl."]
    #[must_use]
    #[inline(always)]
    pub const fn crst(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Counter reset: TC and PC are reset on the next APB clock edge and held at 0 until crst is cleared again. Also reloads the match registers enabled in mcr.mrrl."]
    #[inline(always)]
    pub const fn set_crst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
}
impl Default for Tcr {
    #[inline(always)]
    fn default() -> Tcr {
        Tcr(0)
    }
}
impl core::fmt::Debug for Tcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tcr")
            .field("cen", &self.cen())
            .field("crst", &self.crst())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Tcr {{ cen: {=bool:?}, crst: {=bool:?} }}",
            self.cen(),
            self.crst()
        )
    }
}
