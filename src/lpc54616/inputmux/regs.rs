#[doc = "DMA trigger input mux."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaItrigInmux(pub u32);
impl DmaItrigInmux {
    #[doc = "Trigger input of the DMA channel."]
    #[must_use]
    #[inline(always)]
    pub const fn inp(&self) -> super::vals::DmaTrigger {
        let val = (self.0 >> 0usize) & 0x1f;
        super::vals::DmaTrigger::from_bits(val as u8)
    }
    #[doc = "Trigger input of the DMA channel."]
    #[inline(always)]
    pub const fn set_inp(&mut self, val: super::vals::DmaTrigger) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val.to_bits() as u32) & 0x1f) << 0usize);
    }
}
impl Default for DmaItrigInmux {
    #[inline(always)]
    fn default() -> DmaItrigInmux {
        DmaItrigInmux(0)
    }
}
impl core::fmt::Debug for DmaItrigInmux {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaItrigInmux")
            .field("inp", &self.inp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaItrigInmux {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "DmaItrigInmux {{ inp: {:?} }}", self.inp())
    }
}
#[doc = "DMA output trigger feedback mux."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaOtrigInmux(pub u32);
impl DmaOtrigInmux {
    #[doc = "DMA channel (0 to 29) whose trigger output is fed back. 0x1F (reset): none."]
    #[must_use]
    #[inline(always)]
    pub const fn inp(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "DMA channel (0 to 29) whose trigger output is fed back. 0x1F (reset): none."]
    #[inline(always)]
    pub const fn set_inp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
}
impl Default for DmaOtrigInmux {
    #[inline(always)]
    fn default() -> DmaOtrigInmux {
        DmaOtrigInmux(0)
    }
}
impl core::fmt::Debug for DmaOtrigInmux {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaOtrigInmux")
            .field("inp", &self.inp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaOtrigInmux {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "DmaOtrigInmux {{ inp: {=u8:?} }}", self.inp())
    }
}
#[doc = "Frequency measure clock select."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Freqmeas(pub u32);
impl Freqmeas {
    #[doc = "Clock. 4 bits wide on the board (UM10912: 5 bits, reset 0x1F)."]
    #[must_use]
    #[inline(always)]
    pub const fn clkin(&self) -> super::vals::FreqmeasClock {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::FreqmeasClock::from_bits(val as u8)
    }
    #[doc = "Clock. 4 bits wide on the board (UM10912: 5 bits, reset 0x1F)."]
    #[inline(always)]
    pub const fn set_clkin(&mut self, val: super::vals::FreqmeasClock) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
}
impl Default for Freqmeas {
    #[inline(always)]
    fn default() -> Freqmeas {
        Freqmeas(0)
    }
}
impl core::fmt::Debug for Freqmeas {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Freqmeas")
            .field("clkin", &self.clkin())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Freqmeas {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Freqmeas {{ clkin: {:?} }}", self.clkin())
    }
}
#[doc = "Pin interrupt select."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pintsel(pub u32);
impl Pintsel {
    #[doc = "Pin number port * 32 + pin, ports 0 and 1 only (0..63, the same index as iocon.pin(n)). 0x7F (reset): no pin. 7 bits wide on the board (UM10912: 8 bits, reset 0)."]
    #[must_use]
    #[inline(always)]
    pub const fn intpin(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x7f;
        val as u8
    }
    #[doc = "Pin number port * 32 + pin, ports 0 and 1 only (0..63, the same index as iocon.pin(n)). 0x7F (reset): no pin. 7 bits wide on the board (UM10912: 8 bits, reset 0)."]
    #[inline(always)]
    pub const fn set_intpin(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
    }
}
impl Default for Pintsel {
    #[inline(always)]
    fn default() -> Pintsel {
        Pintsel(0)
    }
}
impl core::fmt::Debug for Pintsel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pintsel")
            .field("intpin", &self.intpin())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pintsel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Pintsel {{ intpin: {=u8:?} }}", self.intpin())
    }
}
#[doc = "SCT0 input mux."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sct0Inmux(pub u32);
impl Sct0Inmux {
    #[doc = "Source of the SCT0 input."]
    #[must_use]
    #[inline(always)]
    pub const fn inp_n(&self) -> super::vals::Sct0Input {
        let val = (self.0 >> 0usize) & 0x1f;
        super::vals::Sct0Input::from_bits(val as u8)
    }
    #[doc = "Source of the SCT0 input."]
    #[inline(always)]
    pub const fn set_inp_n(&mut self, val: super::vals::Sct0Input) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val.to_bits() as u32) & 0x1f) << 0usize);
    }
}
impl Default for Sct0Inmux {
    #[inline(always)]
    fn default() -> Sct0Inmux {
        Sct0Inmux(0)
    }
}
impl core::fmt::Debug for Sct0Inmux {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sct0Inmux")
            .field("inp_n", &self.inp_n())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sct0Inmux {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Sct0Inmux {{ inp_n: {:?} }}", self.inp_n())
    }
}
