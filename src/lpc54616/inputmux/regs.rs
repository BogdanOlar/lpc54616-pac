#[doc = "Trigger select register for DMA channel."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaItrigInmux(pub u32);
impl DmaItrigInmux {
    #[doc = "Trigger input number (decimal value) for DMA channel n (n = 0 to 21). 0 = ADC0 Sequence A interrupt 1 = ADC0 Sequence B interrupt 2 = SCT0 DMA request 0 3 = SCT0 DMA request 1 4 = Timer CTIMER0 Match 0 5 = Timer CTIMER0 Match 1 6 = Timer CTIMER1 Match 0 7 = Timer CTIMER2 Match 0 8 = Timer CTIMER2 Match 1 9 = Timer CTIMER3 Match 0 10 = Timer CTIMER4 Match 0 11 = Timer CTIMER4 Match 1 12 = Pin interrupt 0 13 = Pin interrupt 1 14 = Pin interrupt 2 15 = Pin interrupt 3 16 = DMA output trigger mux 0 17 = DMA output trigger mux 1 18 = DMA output trigger mux 2 19 = DMA output trigger mux 3."]
    #[must_use]
    #[inline(always)]
    pub const fn inp(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Trigger input number (decimal value) for DMA channel n (n = 0 to 21). 0 = ADC0 Sequence A interrupt 1 = ADC0 Sequence B interrupt 2 = SCT0 DMA request 0 3 = SCT0 DMA request 1 4 = Timer CTIMER0 Match 0 5 = Timer CTIMER0 Match 1 6 = Timer CTIMER1 Match 0 7 = Timer CTIMER2 Match 0 8 = Timer CTIMER2 Match 1 9 = Timer CTIMER3 Match 0 10 = Timer CTIMER4 Match 0 11 = Timer CTIMER4 Match 1 12 = Pin interrupt 0 13 = Pin interrupt 1 14 = Pin interrupt 2 15 = Pin interrupt 3 16 = DMA output trigger mux 0 17 = DMA output trigger mux 1 18 = DMA output trigger mux 2 19 = DMA output trigger mux 3."]
    #[inline(always)]
    pub const fn set_inp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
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
        defmt::write!(f, "DmaItrigInmux {{ inp: {=u8:?} }}", self.inp())
    }
}
#[doc = "DMA output trigger selection to become DMA trigger."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaOtrigInmux(pub u32);
impl DmaOtrigInmux {
    #[doc = "DMA trigger output number (decimal value) for DMA channel n (n = 0 to 19)."]
    #[must_use]
    #[inline(always)]
    pub const fn inp(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "DMA trigger output number (decimal value) for DMA channel n (n = 0 to 19)."]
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
#[doc = "Selection for frequency measurement reference clock."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FreqmeasRef(pub u32);
impl FreqmeasRef {
    #[doc = "Clock source number (decimal value) for frequency measure function target clock: 0 = CLK_IN 1 = FRO 12 MHz oscillator 2 = Watchdog oscillator 3 = 32 kHz RTC oscillator 4 = Main clock (see Section 4.5.23) 5 = PIO0_4 6 = PIO0_20 7 = PIO0_24 8 = PIO1_4."]
    #[must_use]
    #[inline(always)]
    pub const fn clkin(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Clock source number (decimal value) for frequency measure function target clock: 0 = CLK_IN 1 = FRO 12 MHz oscillator 2 = Watchdog oscillator 3 = 32 kHz RTC oscillator 4 = Main clock (see Section 4.5.23) 5 = PIO0_4 6 = PIO0_20 7 = PIO0_24 8 = PIO1_4."]
    #[inline(always)]
    pub const fn set_clkin(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
}
impl Default for FreqmeasRef {
    #[inline(always)]
    fn default() -> FreqmeasRef {
        FreqmeasRef(0)
    }
}
impl core::fmt::Debug for FreqmeasRef {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FreqmeasRef")
            .field("clkin", &self.clkin())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for FreqmeasRef {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "FreqmeasRef {{ clkin: {=u8:?} }}", self.clkin())
    }
}
#[doc = "Selection for frequency measurement target clock."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FreqmeasTarget(pub u32);
impl FreqmeasTarget {
    #[doc = "Clock source number (decimal value) for frequency measure function target clock: 0 = CLK_IN 1 = FRO 12 MHz oscillator 2 = Watchdog oscillator 3 = 32 kHz RTC oscillator 4 = Main clock (see Section 4.5.23) 5 = PIO0_4 6 = PIO0_20 7 = PIO0_24 8 = PIO1_4."]
    #[must_use]
    #[inline(always)]
    pub const fn clkin(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Clock source number (decimal value) for frequency measure function target clock: 0 = CLK_IN 1 = FRO 12 MHz oscillator 2 = Watchdog oscillator 3 = 32 kHz RTC oscillator 4 = Main clock (see Section 4.5.23) 5 = PIO0_4 6 = PIO0_20 7 = PIO0_24 8 = PIO1_4."]
    #[inline(always)]
    pub const fn set_clkin(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
}
impl Default for FreqmeasTarget {
    #[inline(always)]
    fn default() -> FreqmeasTarget {
        FreqmeasTarget(0)
    }
}
impl core::fmt::Debug for FreqmeasTarget {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FreqmeasTarget")
            .field("clkin", &self.clkin())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for FreqmeasTarget {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "FreqmeasTarget {{ clkin: {=u8:?} }}", self.clkin())
    }
}
#[doc = "Pin interrupt select register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pintsel(pub u32);
impl Pintsel {
    #[doc = "Pin number select for pin interrupt or pattern match engine input. (PIO0_0 to PIO1_31 correspond to numbers 0 to 63)."]
    #[must_use]
    #[inline(always)]
    pub const fn intpin(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Pin number select for pin interrupt or pattern match engine input. (PIO0_0 to PIO1_31 correspond to numbers 0 to 63)."]
    #[inline(always)]
    pub const fn set_intpin(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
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
#[doc = "Trigger select register for DMA channel."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sct0Inmux(pub u32);
impl Sct0Inmux {
    #[doc = "Input number to SCT0 inputs 0 to 6.."]
    #[must_use]
    #[inline(always)]
    pub const fn inp_n(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Input number to SCT0 inputs 0 to 6.."]
    #[inline(always)]
    pub const fn set_inp_n(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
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
        defmt::write!(f, "Sct0Inmux {{ inp_n: {=u8:?} }}", self.inp_n())
    }
}
