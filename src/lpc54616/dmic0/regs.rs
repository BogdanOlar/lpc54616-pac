#[doc = "Channel Enable register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Chanen(pub u32);
impl Chanen {
    #[doc = "Enable channel 0. When 1, PDM channel 0 is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn en_ch0(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Enable channel 0. When 1, PDM channel 0 is enabled."]
    #[inline(always)]
    pub const fn set_en_ch0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Enable channel 1. When 1, PDM channel 1 is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn en_ch1(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Enable channel 1. When 1, PDM channel 1 is enabled."]
    #[inline(always)]
    pub const fn set_en_ch1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
}
impl Default for Chanen {
    #[inline(always)]
    fn default() -> Chanen {
        Chanen(0)
    }
}
impl core::fmt::Debug for Chanen {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Chanen")
            .field("en_ch0", &self.en_ch0())
            .field("en_ch1", &self.en_ch1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Chanen {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Chanen {{ en_ch0: {=bool:?}, en_ch1: {=bool:?} }}",
            self.en_ch0(),
            self.en_ch1()
        )
    }
}
#[doc = "DC Control register 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DcCtrl(pub u32);
impl DcCtrl {
    #[doc = "DC block filter."]
    #[must_use]
    #[inline(always)]
    pub const fn dcpole(&self) -> super::vals::Dcpole {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Dcpole::from_bits(val as u8)
    }
    #[doc = "DC block filter."]
    #[inline(always)]
    pub const fn set_dcpole(&mut self, val: super::vals::Dcpole) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "Fine gain adjustment in the form of a number of bits to downshift."]
    #[must_use]
    #[inline(always)]
    pub const fn dcgain(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "Fine gain adjustment in the form of a number of bits to downshift."]
    #[inline(always)]
    pub const fn set_dcgain(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
    }
    #[doc = "Selects 16-bit saturation."]
    #[must_use]
    #[inline(always)]
    pub const fn saturateat16bit(&self) -> super::vals::Saturateat16bit {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Saturateat16bit::from_bits(val as u8)
    }
    #[doc = "Selects 16-bit saturation."]
    #[inline(always)]
    pub const fn set_saturateat16bit(&mut self, val: super::vals::Saturateat16bit) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
}
impl Default for DcCtrl {
    #[inline(always)]
    fn default() -> DcCtrl {
        DcCtrl(0)
    }
}
impl core::fmt::Debug for DcCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DcCtrl")
            .field("dcpole", &self.dcpole())
            .field("dcgain", &self.dcgain())
            .field("saturateat16bit", &self.saturateat16bit())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DcCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "DcCtrl {{ dcpole: {:?}, dcgain: {=u8:?}, saturateat16bit: {:?} }}",
            self.dcpole(),
            self.dcgain(),
            self.saturateat16bit()
        )
    }
}
#[doc = "DMIC Clock Register 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Divhfclk(pub u32);
impl Divhfclk {
    #[doc = "PDM clock divider value. 0 = divide by 1 1 = divide by 2 2 = divide by 3 3 = divide by 4 4 = divide by 6 5 = divide by 8 6 = divide by 12 7 = divide by 16 8 = divide by 24 9 = divide by 32 10 = divide by 48 11 = divide by 64 12 = divide by 96 13 = divide by 128 others = reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn pdmdiv(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "PDM clock divider value. 0 = divide by 1 1 = divide by 2 2 = divide by 3 3 = divide by 4 4 = divide by 6 5 = divide by 8 6 = divide by 12 7 = divide by 16 8 = divide by 24 9 = divide by 32 10 = divide by 48 11 = divide by 64 12 = divide by 96 13 = divide by 128 others = reserved."]
    #[inline(always)]
    pub const fn set_pdmdiv(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Divhfclk {
    #[inline(always)]
    fn default() -> Divhfclk {
        Divhfclk(0)
    }
}
impl core::fmt::Debug for Divhfclk {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Divhfclk")
            .field("pdmdiv", &self.pdmdiv())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Divhfclk {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Divhfclk {{ pdmdiv: {=u8:?} }}", self.pdmdiv())
    }
}
#[doc = "FIFO Control register 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FifoCtrl(pub u32);
impl FifoCtrl {
    #[doc = "FIFO enable."]
    #[must_use]
    #[inline(always)]
    pub const fn enable(&self) -> super::vals::Enable {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::Enable::from_bits(val as u8)
    }
    #[doc = "FIFO enable."]
    #[inline(always)]
    pub const fn set_enable(&mut self, val: super::vals::Enable) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
    #[doc = "FIFO reset."]
    #[must_use]
    #[inline(always)]
    pub const fn resetn(&self) -> super::vals::Resetn {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::Resetn::from_bits(val as u8)
    }
    #[doc = "FIFO reset."]
    #[inline(always)]
    pub const fn set_resetn(&mut self, val: super::vals::Resetn) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
    #[doc = "Interrupt enable."]
    #[must_use]
    #[inline(always)]
    pub const fn inten(&self) -> super::vals::Inten {
        let val = (self.0 >> 2usize) & 0x01;
        super::vals::Inten::from_bits(val as u8)
    }
    #[doc = "Interrupt enable."]
    #[inline(always)]
    pub const fn set_inten(&mut self, val: super::vals::Inten) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
    }
    #[doc = "DMA enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dmaen(&self) -> super::vals::Dmaen {
        let val = (self.0 >> 3usize) & 0x01;
        super::vals::Dmaen::from_bits(val as u8)
    }
    #[doc = "DMA enable."]
    #[inline(always)]
    pub const fn set_dmaen(&mut self, val: super::vals::Dmaen) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val.to_bits() as u32) & 0x01) << 3usize);
    }
    #[doc = "FIFO trigger level. Selects the data trigger level for interrupt or DMA operation. If enabled to do so, the FIFO level can wake up the device just enough to perform DMA, then return to the reduced power mode See Section 4.5.66 'Hardware Wake-up control register'. 0 = trigger when the FIFO has received one entry (is no longer empty). 1 = trigger when the FIFO has received two entries. 15 = trigger when the FIFO has received 16 entries (has become full)."]
    #[must_use]
    #[inline(always)]
    pub const fn triglvl(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x1f;
        val as u8
    }
    #[doc = "FIFO trigger level. Selects the data trigger level for interrupt or DMA operation. If enabled to do so, the FIFO level can wake up the device just enough to perform DMA, then return to the reduced power mode See Section 4.5.66 'Hardware Wake-up control register'. 0 = trigger when the FIFO has received one entry (is no longer empty). 1 = trigger when the FIFO has received two entries. 15 = trigger when the FIFO has received 16 entries (has become full)."]
    #[inline(always)]
    pub const fn set_triglvl(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 16usize)) | (((val as u32) & 0x1f) << 16usize);
    }
}
impl Default for FifoCtrl {
    #[inline(always)]
    fn default() -> FifoCtrl {
        FifoCtrl(0)
    }
}
impl core::fmt::Debug for FifoCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FifoCtrl")
            .field("enable", &self.enable())
            .field("resetn", &self.resetn())
            .field("inten", &self.inten())
            .field("dmaen", &self.dmaen())
            .field("triglvl", &self.triglvl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for FifoCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "FifoCtrl {{ enable: {:?}, resetn: {:?}, inten: {:?}, dmaen: {:?}, triglvl: {=u8:?} }}",
            self.enable(),
            self.resetn(),
            self.inten(),
            self.dmaen(),
            self.triglvl()
        )
    }
}
#[doc = "FIFO Data Register 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FifoData(pub u32);
impl FifoData {
    #[doc = "Data from the top of the input filter FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn data(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "Data from the top of the input filter FIFO."]
    #[inline(always)]
    pub const fn set_data(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for FifoData {
    #[inline(always)]
    fn default() -> FifoData {
        FifoData(0)
    }
}
impl core::fmt::Debug for FifoData {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FifoData")
            .field("data", &self.data())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for FifoData {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "FifoData {{ data: {=u32:?} }}", self.data())
    }
}
#[doc = "FIFO Status register 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FifoStatus(pub u32);
impl FifoStatus {
    #[doc = "Interrupt flag. Asserted when FIFO data reaches the level specified in the FIFOCTRL register. Writing a one to this bit clears the flag. Remark: note that the bus clock to the DMIC subsystem must be running in order for an interrupt to occur."]
    #[must_use]
    #[inline(always)]
    pub const fn int(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt flag. Asserted when FIFO data reaches the level specified in the FIFOCTRL register. Writing a one to this bit clears the flag. Remark: note that the bus clock to the DMIC subsystem must be running in order for an interrupt to occur."]
    #[inline(always)]
    pub const fn set_int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Overrun flag. Indicates that a FIFO overflow has occurred at some point. Writing a one to this bit clears the flag. This flag does not cause an interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn overrun(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Overrun flag. Indicates that a FIFO overflow has occurred at some point. Writing a one to this bit clears the flag. This flag does not cause an interrupt."]
    #[inline(always)]
    pub const fn set_overrun(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Underrun flag. Indicates that a FIFO underflow has occurred at some point. Writing a one to this bit clears the flag."]
    #[must_use]
    #[inline(always)]
    pub const fn underrun(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Underrun flag. Indicates that a FIFO underflow has occurred at some point. Writing a one to this bit clears the flag."]
    #[inline(always)]
    pub const fn set_underrun(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for FifoStatus {
    #[inline(always)]
    fn default() -> FifoStatus {
        FifoStatus(0)
    }
}
impl core::fmt::Debug for FifoStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FifoStatus")
            .field("int", &self.int())
            .field("overrun", &self.overrun())
            .field("underrun", &self.underrun())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for FifoStatus {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "FifoStatus {{ int: {=bool:?}, overrun: {=bool:?}, underrun: {=bool:?} }}",
            self.int(),
            self.overrun(),
            self.underrun()
        )
    }
}
#[doc = "Decimator Gain Shift register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gainshift(pub u32);
impl Gainshift {
    #[doc = "Gain control, as a positive or negative (two's complement) number of bits to shift."]
    #[must_use]
    #[inline(always)]
    pub const fn gain(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x3f;
        val as u8
    }
    #[doc = "Gain control, as a positive or negative (two's complement) number of bits to shift."]
    #[inline(always)]
    pub const fn set_gain(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
    }
}
impl Default for Gainshift {
    #[inline(always)]
    fn default() -> Gainshift {
        Gainshift(0)
    }
}
impl core::fmt::Debug for Gainshift {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Gainshift")
            .field("gain", &self.gain())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Gainshift {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Gainshift {{ gain: {=u8:?} }}", self.gain())
    }
}
#[doc = "HWVAD input gain register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hwvadgain(pub u32);
impl Hwvadgain {
    #[doc = "Shift value for input bits 0x00 -10 bits 0x01 -8 bits 0x02 -6 bits 0x03 -4 bits 0x04 -2 bits 0x05 0 bits (default) 0x06 +2 bits 0x07 +4 bits 0x08 +6 bits 0x09 +8 bits 0x0A +10 bits 0x0B +12 bits 0x0C +14 bits 0x0D to 0x0F Reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn inputgain(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Shift value for input bits 0x00 -10 bits 0x01 -8 bits 0x02 -6 bits 0x03 -4 bits 0x04 -2 bits 0x05 0 bits (default) 0x06 +2 bits 0x07 +4 bits 0x08 +6 bits 0x09 +8 bits 0x0A +10 bits 0x0B +12 bits 0x0C +14 bits 0x0D to 0x0F Reserved."]
    #[inline(always)]
    pub const fn set_inputgain(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Hwvadgain {
    #[inline(always)]
    fn default() -> Hwvadgain {
        Hwvadgain(0)
    }
}
impl core::fmt::Debug for Hwvadgain {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Hwvadgain")
            .field("inputgain", &self.inputgain())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Hwvadgain {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Hwvadgain {{ inputgain: {=u8:?} }}", self.inputgain())
    }
}
#[doc = "HWVAD filter control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hwvadhpfs(pub u32);
impl Hwvadhpfs {
    #[doc = "High pass filter."]
    #[must_use]
    #[inline(always)]
    pub const fn hpfs(&self) -> super::vals::Hpfs {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Hpfs::from_bits(val as u8)
    }
    #[doc = "High pass filter."]
    #[inline(always)]
    pub const fn set_hpfs(&mut self, val: super::vals::Hpfs) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
}
impl Default for Hwvadhpfs {
    #[inline(always)]
    fn default() -> Hwvadhpfs {
        Hwvadhpfs(0)
    }
}
impl core::fmt::Debug for Hwvadhpfs {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Hwvadhpfs")
            .field("hpfs", &self.hpfs())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Hwvadhpfs {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Hwvadhpfs {{ hpfs: {:?} }}", self.hpfs())
    }
}
#[doc = "HWVAD noise envelope estimator register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hwvadlowz(pub u32);
impl Hwvadlowz {
    #[doc = "Noise envelope estimator value."]
    #[must_use]
    #[inline(always)]
    pub const fn lowz(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Noise envelope estimator value."]
    #[inline(always)]
    pub const fn set_lowz(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Hwvadlowz {
    #[inline(always)]
    fn default() -> Hwvadlowz {
        Hwvadlowz(0)
    }
}
impl core::fmt::Debug for Hwvadlowz {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Hwvadlowz")
            .field("lowz", &self.lowz())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Hwvadlowz {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Hwvadlowz {{ lowz: {=u16:?} }}", self.lowz())
    }
}
#[doc = "HWVAD filter reset register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hwvadrstt(pub u32);
impl Hwvadrstt {
    #[doc = "Writing a 1 resets all filter values."]
    #[must_use]
    #[inline(always)]
    pub const fn rstt(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Writing a 1 resets all filter values."]
    #[inline(always)]
    pub const fn set_rstt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
}
impl Default for Hwvadrstt {
    #[inline(always)]
    fn default() -> Hwvadrstt {
        Hwvadrstt(0)
    }
}
impl core::fmt::Debug for Hwvadrstt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Hwvadrstt")
            .field("rstt", &self.rstt())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Hwvadrstt {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Hwvadrstt {{ rstt: {=bool:?} }}", self.rstt())
    }
}
#[doc = "HWVAD control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hwvadst10(pub u32);
impl Hwvadst10 {
    #[doc = "Stage 0."]
    #[must_use]
    #[inline(always)]
    pub const fn st10(&self) -> super::vals::St10 {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::St10::from_bits(val as u8)
    }
    #[doc = "Stage 0."]
    #[inline(always)]
    pub const fn set_st10(&mut self, val: super::vals::St10) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
}
impl Default for Hwvadst10 {
    #[inline(always)]
    fn default() -> Hwvadst10 {
        Hwvadst10(0)
    }
}
impl core::fmt::Debug for Hwvadst10 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Hwvadst10")
            .field("st10", &self.st10())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Hwvadst10 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Hwvadst10 {{ st10: {:?} }}", self.st10())
    }
}
#[doc = "HWVAD noise estimator gain register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hwvadthgn(pub u32);
impl Hwvadthgn {
    #[doc = "Gain value for the noise estimator. Values 0 to 14. 0 corresponds to a gain of 1."]
    #[must_use]
    #[inline(always)]
    pub const fn thgn(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Gain value for the noise estimator. Values 0 to 14. 0 corresponds to a gain of 1."]
    #[inline(always)]
    pub const fn set_thgn(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Hwvadthgn {
    #[inline(always)]
    fn default() -> Hwvadthgn {
        Hwvadthgn(0)
    }
}
impl core::fmt::Debug for Hwvadthgn {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Hwvadthgn")
            .field("thgn", &self.thgn())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Hwvadthgn {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Hwvadthgn {{ thgn: {=u8:?} }}", self.thgn())
    }
}
#[doc = "HWVAD signal estimator gain register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hwvadthgs(pub u32);
impl Hwvadthgs {
    #[doc = "Gain value for the signal estimator. Values 0 to 14. 0 corresponds to a gain of 1."]
    #[must_use]
    #[inline(always)]
    pub const fn thgs(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Gain value for the signal estimator. Values 0 to 14. 0 corresponds to a gain of 1."]
    #[inline(always)]
    pub const fn set_thgs(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Hwvadthgs {
    #[inline(always)]
    fn default() -> Hwvadthgs {
        Hwvadthgs(0)
    }
}
impl core::fmt::Debug for Hwvadthgs {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Hwvadthgs")
            .field("thgs", &self.thgs())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Hwvadthgs {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Hwvadthgs {{ thgs: {=u8:?} }}", self.thgs())
    }
}
#[doc = "I/O Configuration register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Iocfg(pub u32);
impl Iocfg {
    #[doc = "Bypass CLK0. When 1, PDM_DATA1 becomes the clock for PDM channel 0. This provides for the possibility of an external codec taking over the PDM bus."]
    #[must_use]
    #[inline(always)]
    pub const fn clk_bypass0(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Bypass CLK0. When 1, PDM_DATA1 becomes the clock for PDM channel 0. This provides for the possibility of an external codec taking over the PDM bus."]
    #[inline(always)]
    pub const fn set_clk_bypass0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Bypass CLK1. When 1, PDM_DATA1 becomes the clock for PDM channel 1. This provides for the possibility of an external codec taking over the PDM bus."]
    #[must_use]
    #[inline(always)]
    pub const fn clk_bypass1(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Bypass CLK1. When 1, PDM_DATA1 becomes the clock for PDM channel 1. This provides for the possibility of an external codec taking over the PDM bus."]
    #[inline(always)]
    pub const fn set_clk_bypass1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Stereo PDM select. When 1, PDM_DATA0 is routed to both PDM channels in a configuration that supports a single stereo digital microphone."]
    #[must_use]
    #[inline(always)]
    pub const fn stereo_data0(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Stereo PDM select. When 1, PDM_DATA0 is routed to both PDM channels in a configuration that supports a single stereo digital microphone."]
    #[inline(always)]
    pub const fn set_stereo_data0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Iocfg {
    #[inline(always)]
    fn default() -> Iocfg {
        Iocfg(0)
    }
}
impl core::fmt::Debug for Iocfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Iocfg")
            .field("clk_bypass0", &self.clk_bypass0())
            .field("clk_bypass1", &self.clk_bypass1())
            .field("stereo_data0", &self.stereo_data0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Iocfg {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Iocfg {{ clk_bypass0: {=bool:?}, clk_bypass1: {=bool:?}, stereo_data0: {=bool:?} }}",
            self.clk_bypass0(),
            self.clk_bypass1(),
            self.stereo_data0()
        )
    }
}
#[doc = "Oversample Rate register 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Osr(pub u32);
impl Osr {
    #[doc = "Selects the oversample rate for the related input channel."]
    #[must_use]
    #[inline(always)]
    pub const fn osr(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Selects the oversample rate for the related input channel."]
    #[inline(always)]
    pub const fn set_osr(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Osr {
    #[inline(always)]
    fn default() -> Osr {
        Osr(0)
    }
}
impl core::fmt::Debug for Osr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Osr").field("osr", &self.osr()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Osr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Osr {{ osr: {=u8:?} }}", self.osr())
    }
}
#[doc = "PDM Source Configuration register 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PhyCtrl(pub u32);
impl PhyCtrl {
    #[doc = "Capture PDM_DATA."]
    #[must_use]
    #[inline(always)]
    pub const fn phy_fall(&self) -> super::vals::PhyFall {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::PhyFall::from_bits(val as u8)
    }
    #[doc = "Capture PDM_DATA."]
    #[inline(always)]
    pub const fn set_phy_fall(&mut self, val: super::vals::PhyFall) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
    #[doc = "Half rate sampling."]
    #[must_use]
    #[inline(always)]
    pub const fn phy_half(&self) -> super::vals::PhyHalf {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::PhyHalf::from_bits(val as u8)
    }
    #[doc = "Half rate sampling."]
    #[inline(always)]
    pub const fn set_phy_half(&mut self, val: super::vals::PhyHalf) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
}
impl Default for PhyCtrl {
    #[inline(always)]
    fn default() -> PhyCtrl {
        PhyCtrl(0)
    }
}
impl core::fmt::Debug for PhyCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PhyCtrl")
            .field("phy_fall", &self.phy_fall())
            .field("phy_half", &self.phy_half())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for PhyCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "PhyCtrl {{ phy_fall: {:?}, phy_half: {:?} }}",
            self.phy_fall(),
            self.phy_half()
        )
    }
}
#[doc = "Pre-Emphasis Filter Coefficient for 2 FS register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Preac2fscoef(pub u32);
impl Preac2fscoef {
    #[doc = "Pre-emphasis filer coefficient for 2 FS mode. 0 = Compensation = 0 1 = Compensation = 16 2 = Compensation = 15 3 = Compensation = 13."]
    #[must_use]
    #[inline(always)]
    pub const fn comp(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x03;
        val as u8
    }
    #[doc = "Pre-emphasis filer coefficient for 2 FS mode. 0 = Compensation = 0 1 = Compensation = 16 2 = Compensation = 15 3 = Compensation = 13."]
    #[inline(always)]
    pub const fn set_comp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
    }
}
impl Default for Preac2fscoef {
    #[inline(always)]
    fn default() -> Preac2fscoef {
        Preac2fscoef(0)
    }
}
impl core::fmt::Debug for Preac2fscoef {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Preac2fscoef")
            .field("comp", &self.comp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Preac2fscoef {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Preac2fscoef {{ comp: {=u8:?} }}", self.comp())
    }
}
#[doc = "Pre-Emphasis Filter Coefficient for 4 FS register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Preac4fscoef(pub u32);
impl Preac4fscoef {
    #[doc = "Pre-emphasis filer coefficient for 4 FS mode. 0 = Compensation = 0 1 = Compensation = 16 2 = Compensation = 15 3 = Compensation = 13."]
    #[must_use]
    #[inline(always)]
    pub const fn comp(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x03;
        val as u8
    }
    #[doc = "Pre-emphasis filer coefficient for 4 FS mode. 0 = Compensation = 0 1 = Compensation = 16 2 = Compensation = 15 3 = Compensation = 13."]
    #[inline(always)]
    pub const fn set_comp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
    }
}
impl Default for Preac4fscoef {
    #[inline(always)]
    fn default() -> Preac4fscoef {
        Preac4fscoef(0)
    }
}
impl core::fmt::Debug for Preac4fscoef {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Preac4fscoef")
            .field("comp", &self.comp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Preac4fscoef {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Preac4fscoef {{ comp: {=u8:?} }}", self.comp())
    }
}
#[doc = "Use 2FS register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Use2fs(pub u32);
impl Use2fs {
    #[doc = "Use 2FS register."]
    #[must_use]
    #[inline(always)]
    pub const fn use2fs(&self) -> super::vals::Use2fs {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::Use2fs::from_bits(val as u8)
    }
    #[doc = "Use 2FS register."]
    #[inline(always)]
    pub const fn set_use2fs(&mut self, val: super::vals::Use2fs) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
}
impl Default for Use2fs {
    #[inline(always)]
    fn default() -> Use2fs {
        Use2fs(0)
    }
}
impl core::fmt::Debug for Use2fs {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Use2fs")
            .field("use2fs", &self.use2fs())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Use2fs {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Use2fs {{ use2fs: {:?} }}", self.use2fs())
    }
}
