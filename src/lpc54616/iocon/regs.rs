#[doc = "Digital I/O control for port 0 pins PIO0_0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio00(pub u32);
impl Pio00 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio00Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio00Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio00Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio00Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio00Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio00Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio00Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio00Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio00Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio00Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio00Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio00Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio00Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio00Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio00Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio00Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio00Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio00Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio00Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio00Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio00Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio00 {
    #[inline(always)]
    fn default() -> Pio00 {
        Pio00(0)
    }
}
impl core::fmt::Debug for Pio00 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio00")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio00 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio00 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio01(pub u32);
impl Pio01 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio01Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio01Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio01Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio01Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio01Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio01Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio01Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio01Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio01Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio01Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio01Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio01Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio01Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio01Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio01Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio01Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio01Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio01Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio01Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio01Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio01Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio01 {
    #[inline(always)]
    fn default() -> Pio01 {
        Pio01(0)
    }
}
impl core::fmt::Debug for Pio01 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio01")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio01 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio01 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_10."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio010(pub u32);
impl Pio010 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio010Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio010Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio010Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio010Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio010Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio010Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio010Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio010Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio010Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio010Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio010Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio010Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio010Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio010Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio010Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio010Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio010Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio010Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio010 {
    #[inline(always)]
    fn default() -> Pio010 {
        Pio010(0)
    }
}
impl core::fmt::Debug for Pio010 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio010")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio010 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio010 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_11."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio011(pub u32);
impl Pio011 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio011Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio011Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio011Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio011Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio011Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio011Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio011Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio011Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio011Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio011Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio011Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio011Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio011Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio011Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio011Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio011Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio011Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio011Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio011Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio011Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio011Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio011 {
    #[inline(always)]
    fn default() -> Pio011 {
        Pio011(0)
    }
}
impl core::fmt::Debug for Pio011 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio011")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio011 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio011 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_12."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio012(pub u32);
impl Pio012 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio012Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio012Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio012Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio012Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio012Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio012Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio012Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio012Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio012Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio012Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio012Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio012Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio012Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio012Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio012Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio012Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio012Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio012Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio012Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio012Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio012Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio012 {
    #[inline(always)]
    fn default() -> Pio012 {
        Pio012(0)
    }
}
impl core::fmt::Debug for Pio012 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio012")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio012 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio012 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_13."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio013(pub u32);
impl Pio013 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio013Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio013Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio013Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Controls slew rate of I2C pad."]
    #[must_use]
    #[inline(always)]
    pub const fn i2cslew(&self) -> super::vals::Pio013I2cslew {
        let val = (self.0 >> 6usize) & 0x01;
        super::vals::Pio013I2cslew::from_bits(val as u8)
    }
    #[doc = "Controls slew rate of I2C pad."]
    #[inline(always)]
    pub const fn set_i2cslew(&mut self, val: super::vals::Pio013I2cslew) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val.to_bits() as u32) & 0x01) << 6usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio013Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio013Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio013Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio013Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio013Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio013Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio013Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio013Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio013Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Controls the current sink capability of the pin."]
    #[must_use]
    #[inline(always)]
    pub const fn i2cdrive(&self) -> super::vals::Pio013I2cdrive {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio013I2cdrive::from_bits(val as u8)
    }
    #[doc = "Controls the current sink capability of the pin."]
    #[inline(always)]
    pub const fn set_i2cdrive(&mut self, val: super::vals::Pio013I2cdrive) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Configures I2C features for standard mode, fast mode, and Fast Mode Plus operation."]
    #[must_use]
    #[inline(always)]
    pub const fn i2cfilter(&self) -> super::vals::Pio013I2cfilter {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio013I2cfilter::from_bits(val as u8)
    }
    #[doc = "Configures I2C features for standard mode, fast mode, and Fast Mode Plus operation."]
    #[inline(always)]
    pub const fn set_i2cfilter(&mut self, val: super::vals::Pio013I2cfilter) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio013 {
    #[inline(always)]
    fn default() -> Pio013 {
        Pio013(0)
    }
}
impl core::fmt::Debug for Pio013 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio013")
            .field("func", &self.func())
            .field("i2cslew", &self.i2cslew())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("i2cdrive", &self.i2cdrive())
            .field("i2cfilter", &self.i2cfilter())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio013 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio013 {{ func: {:?}, i2cslew: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, i2cdrive: {:?}, i2cfilter: {:?} }}" , self . func () , self . i2cslew () , self . invert () , self . digimode () , self . filteroff () , self . i2cdrive () , self . i2cfilter ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_14."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio014(pub u32);
impl Pio014 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio014Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio014Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio014Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Controls slew rate of I2C pad."]
    #[must_use]
    #[inline(always)]
    pub const fn i2cslew(&self) -> super::vals::Pio014I2cslew {
        let val = (self.0 >> 6usize) & 0x01;
        super::vals::Pio014I2cslew::from_bits(val as u8)
    }
    #[doc = "Controls slew rate of I2C pad."]
    #[inline(always)]
    pub const fn set_i2cslew(&mut self, val: super::vals::Pio014I2cslew) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val.to_bits() as u32) & 0x01) << 6usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio014Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio014Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio014Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio014Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio014Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio014Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio014Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio014Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio014Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Controls the current sink capability of the pin."]
    #[must_use]
    #[inline(always)]
    pub const fn i2cdrive(&self) -> super::vals::Pio014I2cdrive {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio014I2cdrive::from_bits(val as u8)
    }
    #[doc = "Controls the current sink capability of the pin."]
    #[inline(always)]
    pub const fn set_i2cdrive(&mut self, val: super::vals::Pio014I2cdrive) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Configures I2C features for standard mode, fast mode, and Fast Mode Plus operation."]
    #[must_use]
    #[inline(always)]
    pub const fn i2cfilter(&self) -> super::vals::Pio014I2cfilter {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio014I2cfilter::from_bits(val as u8)
    }
    #[doc = "Configures I2C features for standard mode, fast mode, and Fast Mode Plus operation."]
    #[inline(always)]
    pub const fn set_i2cfilter(&mut self, val: super::vals::Pio014I2cfilter) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio014 {
    #[inline(always)]
    fn default() -> Pio014 {
        Pio014(0)
    }
}
impl core::fmt::Debug for Pio014 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio014")
            .field("func", &self.func())
            .field("i2cslew", &self.i2cslew())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("i2cdrive", &self.i2cdrive())
            .field("i2cfilter", &self.i2cfilter())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio014 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio014 {{ func: {:?}, i2cslew: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, i2cdrive: {:?}, i2cfilter: {:?} }}" , self . func () , self . i2cslew () , self . invert () , self . digimode () , self . filteroff () , self . i2cdrive () , self . i2cfilter ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_15."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio015(pub u32);
impl Pio015 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio015Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio015Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio015Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio015Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio015Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio015Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio015Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio015Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio015Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio015Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio015Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio015Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio015Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio015Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio015Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio015Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio015Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio015Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio015 {
    #[inline(always)]
    fn default() -> Pio015 {
        Pio015(0)
    }
}
impl core::fmt::Debug for Pio015 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio015")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio015 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio015 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_16."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio016(pub u32);
impl Pio016 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio016Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio016Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio016Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio016Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio016Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio016Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio016Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio016Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio016Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio016Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio016Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio016Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio016Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio016Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio016Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio016Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio016Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio016Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio016 {
    #[inline(always)]
    fn default() -> Pio016 {
        Pio016(0)
    }
}
impl core::fmt::Debug for Pio016 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio016")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio016 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio016 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_17."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio017(pub u32);
impl Pio017 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio017Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio017Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio017Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio017Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio017Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio017Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio017Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio017Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio017Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio017Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio017Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio017Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio017Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio017Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio017Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio017Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio017Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio017Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio017Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio017Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio017Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio017 {
    #[inline(always)]
    fn default() -> Pio017 {
        Pio017(0)
    }
}
impl core::fmt::Debug for Pio017 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio017")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio017 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio017 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_18."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio018(pub u32);
impl Pio018 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio018Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio018Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio018Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio018Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio018Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio018Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio018Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio018Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio018Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio018Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio018Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio018Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio018Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio018Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio018Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio018Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio018Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio018Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio018Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio018Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio018Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio018 {
    #[inline(always)]
    fn default() -> Pio018 {
        Pio018(0)
    }
}
impl core::fmt::Debug for Pio018 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio018")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio018 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio018 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_19."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio019(pub u32);
impl Pio019 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio019Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio019Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio019Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio019Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio019Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio019Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio019Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio019Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio019Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio019Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio019Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio019Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio019Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio019Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio019Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio019Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio019Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio019Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio019Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio019Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio019Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio019 {
    #[inline(always)]
    fn default() -> Pio019 {
        Pio019(0)
    }
}
impl core::fmt::Debug for Pio019 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio019")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio019 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio019 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio02(pub u32);
impl Pio02 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio02Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio02Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio02Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio02Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio02Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio02Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio02Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio02Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio02Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio02Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio02Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio02Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio02Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio02Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio02Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio02Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio02Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio02Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio02Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio02Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio02Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio02 {
    #[inline(always)]
    fn default() -> Pio02 {
        Pio02(0)
    }
}
impl core::fmt::Debug for Pio02 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio02")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio02 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio02 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_20."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio020(pub u32);
impl Pio020 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio020Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio020Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio020Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio020Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio020Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio020Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio020Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio020Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio020Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio020Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio020Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio020Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio020Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio020Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio020Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio020Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio020Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio020Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio020Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio020Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio020Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio020 {
    #[inline(always)]
    fn default() -> Pio020 {
        Pio020(0)
    }
}
impl core::fmt::Debug for Pio020 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio020")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio020 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio020 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_21."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio021(pub u32);
impl Pio021 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio021Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio021Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio021Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio021Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio021Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio021Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio021Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio021Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio021Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio021Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio021Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio021Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio021Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio021Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio021Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio021Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio021Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio021Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio021Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio021Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio021Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio021 {
    #[inline(always)]
    fn default() -> Pio021 {
        Pio021(0)
    }
}
impl core::fmt::Debug for Pio021 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio021")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio021 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio021 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_22."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio022(pub u32);
impl Pio022 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio022Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio022Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio022Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio022Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio022Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio022Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio022Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio022Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio022Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio022Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio022Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio022Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio022Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio022Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio022Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio022Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio022Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio022Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio022Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio022Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio022Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio022 {
    #[inline(always)]
    fn default() -> Pio022 {
        Pio022(0)
    }
}
impl core::fmt::Debug for Pio022 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio022")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio022 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio022 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_23."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio023(pub u32);
impl Pio023 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio023Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio023Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio023Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio023Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio023Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio023Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio023Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio023Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio023Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio023Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio023Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio023Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio023Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio023Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio023Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio023Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio023Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio023Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio023 {
    #[inline(always)]
    fn default() -> Pio023 {
        Pio023(0)
    }
}
impl core::fmt::Debug for Pio023 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio023")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio023 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio023 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_24."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio024(pub u32);
impl Pio024 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio024Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio024Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio024Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio024Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio024Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio024Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio024Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio024Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio024Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio024Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio024Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio024Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio024Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio024Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio024Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio024Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio024Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio024Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio024Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio024Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio024Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio024 {
    #[inline(always)]
    fn default() -> Pio024 {
        Pio024(0)
    }
}
impl core::fmt::Debug for Pio024 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio024")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio024 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio024 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_25."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio025(pub u32);
impl Pio025 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio025Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio025Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio025Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio025Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio025Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio025Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio025Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio025Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio025Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio025Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio025Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio025Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio025Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio025Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio025Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio025Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio025Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio025Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio025Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio025Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio025Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio025 {
    #[inline(always)]
    fn default() -> Pio025 {
        Pio025(0)
    }
}
impl core::fmt::Debug for Pio025 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio025")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio025 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio025 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_26."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio026(pub u32);
impl Pio026 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio026Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio026Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio026Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio026Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio026Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio026Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio026Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio026Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio026Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio026Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio026Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio026Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio026Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio026Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio026Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio026Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio026Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio026Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio026Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio026Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio026Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio026 {
    #[inline(always)]
    fn default() -> Pio026 {
        Pio026(0)
    }
}
impl core::fmt::Debug for Pio026 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio026")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio026 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio026 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_27."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio027(pub u32);
impl Pio027 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio027Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio027Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio027Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio027Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio027Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio027Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio027Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio027Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio027Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio027Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio027Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio027Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio027Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio027Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio027Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio027Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio027Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio027Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio027Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio027Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio027Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio027 {
    #[inline(always)]
    fn default() -> Pio027 {
        Pio027(0)
    }
}
impl core::fmt::Debug for Pio027 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio027")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio027 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio027 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_28."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio028(pub u32);
impl Pio028 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio028Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio028Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio028Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio028Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio028Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio028Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio028Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio028Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio028Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio028Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio028Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio028Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio028Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio028Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio028Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio028Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio028Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio028Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio028Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio028Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio028Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio028 {
    #[inline(always)]
    fn default() -> Pio028 {
        Pio028(0)
    }
}
impl core::fmt::Debug for Pio028 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio028")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio028 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio028 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_29."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio029(pub u32);
impl Pio029 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio029Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio029Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio029Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio029Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio029Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio029Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio029Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio029Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio029Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio029Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio029Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio029Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio029Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio029Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio029Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio029Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio029Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio029Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio029Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio029Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio029Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio029 {
    #[inline(always)]
    fn default() -> Pio029 {
        Pio029(0)
    }
}
impl core::fmt::Debug for Pio029 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio029")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio029 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio029 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_3."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio03(pub u32);
impl Pio03 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio03Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio03Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio03Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio03Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio03Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio03Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio03Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio03Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio03Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio03Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio03Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio03Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio03Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio03Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio03Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio03Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio03Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio03Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio03Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio03Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio03Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio03 {
    #[inline(always)]
    fn default() -> Pio03 {
        Pio03(0)
    }
}
impl core::fmt::Debug for Pio03 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio03")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio03 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio03 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_30."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio030(pub u32);
impl Pio030 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio030Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio030Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio030Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio030Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio030Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio030Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio030Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio030Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio030Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio030Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio030Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio030Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio030Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio030Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio030Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio030Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio030Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio030Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio030Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio030Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio030Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio030 {
    #[inline(always)]
    fn default() -> Pio030 {
        Pio030(0)
    }
}
impl core::fmt::Debug for Pio030 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio030")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio030 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio030 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_31."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio031(pub u32);
impl Pio031 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio031Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio031Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio031Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio031Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio031Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio031Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio031Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio031Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio031Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio031Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio031Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio031Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio031Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio031Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio031Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio031Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio031Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio031Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio031 {
    #[inline(always)]
    fn default() -> Pio031 {
        Pio031(0)
    }
}
impl core::fmt::Debug for Pio031 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio031")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio031 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio031 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_4."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio04(pub u32);
impl Pio04 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio04Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio04Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio04Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio04Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio04Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio04Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio04Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio04Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio04Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio04Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio04Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio04Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio04Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio04Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio04Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio04Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio04Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio04Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio04Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio04Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio04Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio04 {
    #[inline(always)]
    fn default() -> Pio04 {
        Pio04(0)
    }
}
impl core::fmt::Debug for Pio04 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio04")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio04 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio04 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_5."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio05(pub u32);
impl Pio05 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio05Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio05Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio05Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio05Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio05Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio05Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio05Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio05Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio05Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio05Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio05Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio05Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio05Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio05Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio05Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio05Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio05Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio05Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio05Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio05Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio05Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio05 {
    #[inline(always)]
    fn default() -> Pio05 {
        Pio05(0)
    }
}
impl core::fmt::Debug for Pio05 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio05")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio05 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio05 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_6."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio06(pub u32);
impl Pio06 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio06Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio06Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio06Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio06Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio06Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio06Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio06Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio06Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio06Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio06Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio06Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio06Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio06Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio06Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio06Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio06Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio06Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio06Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio06Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio06Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio06Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio06 {
    #[inline(always)]
    fn default() -> Pio06 {
        Pio06(0)
    }
}
impl core::fmt::Debug for Pio06 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio06")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio06 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio06 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_7."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio07(pub u32);
impl Pio07 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio07Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio07Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio07Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio07Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio07Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio07Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio07Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio07Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio07Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio07Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio07Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio07Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio07Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio07Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio07Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio07Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio07Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio07Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio07Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio07Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio07Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio07 {
    #[inline(always)]
    fn default() -> Pio07 {
        Pio07(0)
    }
}
impl core::fmt::Debug for Pio07 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio07")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio07 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio07 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_8."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio08(pub u32);
impl Pio08 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio08Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio08Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio08Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio08Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio08Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio08Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio08Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio08Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio08Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio08Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio08Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio08Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio08Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio08Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio08Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio08Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio08Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio08Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio08Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio08Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio08Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio08 {
    #[inline(always)]
    fn default() -> Pio08 {
        Pio08(0)
    }
}
impl core::fmt::Debug for Pio08 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio08")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio08 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio08 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 0 pins PIO0_9."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio09(pub u32);
impl Pio09 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio09Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio09Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio09Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio09Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio09Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio09Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio09Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio09Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio09Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio09Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio09Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio09Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio09Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio09Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio09Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio09Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio09Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio09Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio09Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio09Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio09Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio09 {
    #[inline(always)]
    fn default() -> Pio09 {
        Pio09(0)
    }
}
impl core::fmt::Debug for Pio09 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio09")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio09 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio09 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio10(pub u32);
impl Pio10 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio10Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio10Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio10Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio10Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio10Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio10Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio10Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio10Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio10Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio10Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio10Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio10Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio10Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio10Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio10Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio10Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio10Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio10Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio10 {
    #[inline(always)]
    fn default() -> Pio10 {
        Pio10(0)
    }
}
impl core::fmt::Debug for Pio10 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio10")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio10 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio10 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio11(pub u32);
impl Pio11 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio11Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio11Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio11Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio11Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio11Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio11Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio11Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio11Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio11Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio11Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio11Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio11Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio11Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio11Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio11Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio11Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio11Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio11Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio11Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio11Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio11Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio11 {
    #[inline(always)]
    fn default() -> Pio11 {
        Pio11(0)
    }
}
impl core::fmt::Debug for Pio11 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio11")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio11 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio11 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_10."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio110(pub u32);
impl Pio110 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio110Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio110Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio110Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio110Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio110Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio110Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio110Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio110Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio110Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio110Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio110Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio110Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio110Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio110Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio110Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio110Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio110Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio110Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio110Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio110Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio110Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio110 {
    #[inline(always)]
    fn default() -> Pio110 {
        Pio110(0)
    }
}
impl core::fmt::Debug for Pio110 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio110")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio110 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio110 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_11."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio111(pub u32);
impl Pio111 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio111Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio111Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio111Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio111Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio111Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio111Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio111Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio111Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio111Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio111Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio111Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio111Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio111Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio111Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio111Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio111Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio111Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio111Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio111Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio111Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio111Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio111 {
    #[inline(always)]
    fn default() -> Pio111 {
        Pio111(0)
    }
}
impl core::fmt::Debug for Pio111 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio111")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio111 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio111 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_12."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio112(pub u32);
impl Pio112 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio112Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio112Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio112Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio112Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio112Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio112Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio112Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio112Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio112Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio112Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio112Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio112Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio112Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio112Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio112Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio112Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio112Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio112Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio112Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio112Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio112Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio112 {
    #[inline(always)]
    fn default() -> Pio112 {
        Pio112(0)
    }
}
impl core::fmt::Debug for Pio112 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio112")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio112 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio112 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_13."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio113(pub u32);
impl Pio113 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio113Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio113Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio113Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio113Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio113Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio113Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio113Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio113Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio113Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio113Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio113Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio113Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio113Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio113Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio113Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio113Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio113Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio113Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio113Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio113Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio113Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio113 {
    #[inline(always)]
    fn default() -> Pio113 {
        Pio113(0)
    }
}
impl core::fmt::Debug for Pio113 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio113")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio113 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio113 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_14."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio114(pub u32);
impl Pio114 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio114Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio114Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio114Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio114Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio114Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio114Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio114Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio114Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio114Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio114Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio114Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio114Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio114Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio114Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio114Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio114Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio114Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio114Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio114Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio114Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio114Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio114 {
    #[inline(always)]
    fn default() -> Pio114 {
        Pio114(0)
    }
}
impl core::fmt::Debug for Pio114 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio114")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio114 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio114 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_15."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio115(pub u32);
impl Pio115 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio115Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio115Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio115Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio115Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio115Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio115Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio115Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio115Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio115Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio115Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio115Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio115Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio115Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio115Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio115Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio115Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio115Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio115Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio115Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio115Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio115Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio115 {
    #[inline(always)]
    fn default() -> Pio115 {
        Pio115(0)
    }
}
impl core::fmt::Debug for Pio115 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio115")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio115 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio115 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_16."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio116(pub u32);
impl Pio116 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio116Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio116Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio116Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio116Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio116Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio116Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio116Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio116Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio116Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio116Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio116Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio116Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio116Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio116Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio116Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio116Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio116Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio116Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio116Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio116Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio116Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio116 {
    #[inline(always)]
    fn default() -> Pio116 {
        Pio116(0)
    }
}
impl core::fmt::Debug for Pio116 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio116")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio116 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio116 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_17."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio117(pub u32);
impl Pio117 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio117Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio117Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio117Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio117Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio117Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio117Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio117Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio117Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio117Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio117Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio117Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio117Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio117Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio117Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio117Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio117Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio117Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio117Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio117Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio117Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio117Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio117 {
    #[inline(always)]
    fn default() -> Pio117 {
        Pio117(0)
    }
}
impl core::fmt::Debug for Pio117 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio117")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio117 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio117 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_18."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio118(pub u32);
impl Pio118 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio118Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio118Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio118Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio118Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio118Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio118Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio118Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio118Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio118Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio118Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio118Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio118Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio118Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio118Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio118Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio118Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio118Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio118Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio118Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio118Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio118Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio118 {
    #[inline(always)]
    fn default() -> Pio118 {
        Pio118(0)
    }
}
impl core::fmt::Debug for Pio118 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio118")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio118 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio118 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_19."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio119(pub u32);
impl Pio119 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio119Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio119Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio119Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio119Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio119Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio119Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio119Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio119Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio119Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio119Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio119Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio119Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio119Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio119Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio119Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio119Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio119Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio119Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio119Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio119Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio119Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio119 {
    #[inline(always)]
    fn default() -> Pio119 {
        Pio119(0)
    }
}
impl core::fmt::Debug for Pio119 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio119")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio119 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio119 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio12(pub u32);
impl Pio12 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio12Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio12Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio12Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio12Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio12Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio12Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio12Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio12Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio12Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio12Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio12Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio12Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio12Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio12Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio12Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio12Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio12Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio12Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio12Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio12Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio12Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio12 {
    #[inline(always)]
    fn default() -> Pio12 {
        Pio12(0)
    }
}
impl core::fmt::Debug for Pio12 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio12")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio12 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio12 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_20."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio120(pub u32);
impl Pio120 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio120Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio120Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio120Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio120Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio120Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio120Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio120Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio120Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio120Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio120Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio120Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio120Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio120Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio120Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio120Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio120Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio120Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio120Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio120Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio120Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio120Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio120 {
    #[inline(always)]
    fn default() -> Pio120 {
        Pio120(0)
    }
}
impl core::fmt::Debug for Pio120 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio120")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio120 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio120 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_21."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio121(pub u32);
impl Pio121 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio121Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio121Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio121Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio121Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio121Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio121Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio121Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio121Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio121Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio121Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio121Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio121Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio121Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio121Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio121Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio121Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio121Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio121Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio121Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio121Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio121Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio121 {
    #[inline(always)]
    fn default() -> Pio121 {
        Pio121(0)
    }
}
impl core::fmt::Debug for Pio121 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio121")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio121 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio121 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_22."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio122(pub u32);
impl Pio122 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio122Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio122Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio122Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio122Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio122Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio122Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio122Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio122Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio122Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio122Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio122Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio122Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio122Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio122Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio122Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio122Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio122Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio122Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio122Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio122Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio122Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio122 {
    #[inline(always)]
    fn default() -> Pio122 {
        Pio122(0)
    }
}
impl core::fmt::Debug for Pio122 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio122")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio122 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio122 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_23."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio123(pub u32);
impl Pio123 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio123Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio123Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio123Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio123Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio123Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio123Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio123Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio123Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio123Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio123Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio123Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio123Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio123Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio123Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio123Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio123Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio123Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio123Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio123Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio123Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio123Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio123 {
    #[inline(always)]
    fn default() -> Pio123 {
        Pio123(0)
    }
}
impl core::fmt::Debug for Pio123 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio123")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio123 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio123 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_24."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio124(pub u32);
impl Pio124 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio124Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio124Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio124Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio124Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio124Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio124Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio124Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio124Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio124Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio124Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio124Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio124Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio124Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio124Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio124Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio124Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio124Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio124Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio124Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio124Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio124Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio124 {
    #[inline(always)]
    fn default() -> Pio124 {
        Pio124(0)
    }
}
impl core::fmt::Debug for Pio124 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio124")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio124 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio124 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_25."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio125(pub u32);
impl Pio125 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio125Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio125Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio125Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio125Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio125Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio125Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio125Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio125Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio125Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio125Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio125Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio125Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio125Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio125Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio125Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio125Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio125Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio125Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio125Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio125Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio125Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio125 {
    #[inline(always)]
    fn default() -> Pio125 {
        Pio125(0)
    }
}
impl core::fmt::Debug for Pio125 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio125")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio125 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio125 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_26."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio126(pub u32);
impl Pio126 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio126Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio126Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio126Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio126Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio126Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio126Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio126Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio126Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio126Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio126Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio126Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio126Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio126Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio126Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio126Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio126Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio126Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio126Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio126Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio126Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio126Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio126 {
    #[inline(always)]
    fn default() -> Pio126 {
        Pio126(0)
    }
}
impl core::fmt::Debug for Pio126 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio126")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio126 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio126 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_27."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio127(pub u32);
impl Pio127 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio127Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio127Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio127Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio127Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio127Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio127Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio127Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio127Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio127Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio127Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio127Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio127Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio127Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio127Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio127Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio127Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio127Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio127Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio127Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio127Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio127Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio127 {
    #[inline(always)]
    fn default() -> Pio127 {
        Pio127(0)
    }
}
impl core::fmt::Debug for Pio127 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio127")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio127 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio127 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_28."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio128(pub u32);
impl Pio128 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio128Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio128Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio128Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio128Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio128Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio128Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio128Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio128Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio128Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio128Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio128Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio128Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio128Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio128Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio128Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio128Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio128Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio128Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio128Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio128Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio128Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio128 {
    #[inline(always)]
    fn default() -> Pio128 {
        Pio128(0)
    }
}
impl core::fmt::Debug for Pio128 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio128")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio128 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio128 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_29."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio129(pub u32);
impl Pio129 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio129Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio129Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio129Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio129Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio129Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio129Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio129Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio129Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio129Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio129Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio129Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio129Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio129Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio129Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio129Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio129Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio129Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio129Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio129Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio129Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio129Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio129 {
    #[inline(always)]
    fn default() -> Pio129 {
        Pio129(0)
    }
}
impl core::fmt::Debug for Pio129 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio129")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio129 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio129 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_3."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio13(pub u32);
impl Pio13 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio13Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio13Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio13Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio13Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio13Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio13Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio13Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio13Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio13Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio13Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio13Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio13Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio13Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio13Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio13Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio13Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio13Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio13Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio13Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio13Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio13Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio13 {
    #[inline(always)]
    fn default() -> Pio13 {
        Pio13(0)
    }
}
impl core::fmt::Debug for Pio13 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio13")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio13 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio13 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_30."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio130(pub u32);
impl Pio130 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio130Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio130Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio130Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio130Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio130Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio130Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio130Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio130Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio130Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio130Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio130Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio130Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio130Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio130Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio130Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio130Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio130Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio130Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio130Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio130Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio130Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio130 {
    #[inline(always)]
    fn default() -> Pio130 {
        Pio130(0)
    }
}
impl core::fmt::Debug for Pio130 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio130")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio130 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio130 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_31."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio131(pub u32);
impl Pio131 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio131Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio131Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio131Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio131Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio131Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio131Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio131Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio131Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio131Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio131Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio131Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio131Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio131Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio131Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio131Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio131Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio131Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio131Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio131Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio131Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio131Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio131 {
    #[inline(always)]
    fn default() -> Pio131 {
        Pio131(0)
    }
}
impl core::fmt::Debug for Pio131 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio131")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio131 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio131 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_4."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio14(pub u32);
impl Pio14 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio14Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio14Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio14Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio14Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio14Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio14Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio14Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio14Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio14Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio14Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio14Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio14Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio14Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio14Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio14Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio14Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio14Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio14Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio14Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio14Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio14Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio14 {
    #[inline(always)]
    fn default() -> Pio14 {
        Pio14(0)
    }
}
impl core::fmt::Debug for Pio14 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio14")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio14 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio14 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_5."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio15(pub u32);
impl Pio15 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio15Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio15Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio15Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio15Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio15Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio15Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio15Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio15Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio15Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio15Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio15Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio15Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio15Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio15Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio15Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio15Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio15Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio15Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio15Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio15Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio15Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio15 {
    #[inline(always)]
    fn default() -> Pio15 {
        Pio15(0)
    }
}
impl core::fmt::Debug for Pio15 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio15")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio15 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio15 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_6."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio16(pub u32);
impl Pio16 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio16Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio16Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio16Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio16Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio16Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio16Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio16Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio16Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio16Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio16Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio16Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio16Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio16Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio16Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio16Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio16Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio16Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio16Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio16Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio16Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio16Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio16 {
    #[inline(always)]
    fn default() -> Pio16 {
        Pio16(0)
    }
}
impl core::fmt::Debug for Pio16 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio16")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio16 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio16 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_7."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio17(pub u32);
impl Pio17 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio17Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio17Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio17Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio17Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio17Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio17Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio17Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio17Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio17Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio17Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio17Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio17Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio17Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio17Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio17Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio17Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio17Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio17Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio17Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio17Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio17Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio17 {
    #[inline(always)]
    fn default() -> Pio17 {
        Pio17(0)
    }
}
impl core::fmt::Debug for Pio17 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio17")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio17 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio17 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_8."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio18(pub u32);
impl Pio18 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio18Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio18Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio18Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio18Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio18Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio18Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio18Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio18Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio18Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio18Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio18Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio18Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio18Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio18Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio18Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio18Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio18Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio18Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio18Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio18Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio18Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio18 {
    #[inline(always)]
    fn default() -> Pio18 {
        Pio18(0)
    }
}
impl core::fmt::Debug for Pio18 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio18")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio18 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio18 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 1 pins PIO1_9."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio19(pub u32);
impl Pio19 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio19Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio19Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio19Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio19Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio19Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio19Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio19Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio19Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio19Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio19Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio19Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio19Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio19Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio19Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio19Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio19Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio19Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio19Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio19Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio19Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio19Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio19 {
    #[inline(always)]
    fn default() -> Pio19 {
        Pio19(0)
    }
}
impl core::fmt::Debug for Pio19 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio19")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio19 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio19 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio20(pub u32);
impl Pio20 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio20Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio20Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio20Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio20Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio20Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio20Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio20Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio20Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio20Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio20Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio20Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio20Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio20Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio20Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio20Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio20Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio20Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio20Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio20 {
    #[inline(always)]
    fn default() -> Pio20 {
        Pio20(0)
    }
}
impl core::fmt::Debug for Pio20 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio20")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio20 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio20 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio21(pub u32);
impl Pio21 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio21Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio21Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio21Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio21Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio21Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio21Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio21Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio21Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio21Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio21Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio21Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio21Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio21Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio21Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio21Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio21Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio21Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio21Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio21 {
    #[inline(always)]
    fn default() -> Pio21 {
        Pio21(0)
    }
}
impl core::fmt::Debug for Pio21 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio21")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio21 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio21 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_10."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio210(pub u32);
impl Pio210 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio210Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio210Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio210Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio210Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio210Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio210Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio210Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio210Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio210Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio210Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio210Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio210Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio210Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio210Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio210Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio210Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio210Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio210Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio210Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio210Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio210Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio210 {
    #[inline(always)]
    fn default() -> Pio210 {
        Pio210(0)
    }
}
impl core::fmt::Debug for Pio210 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio210")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio210 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio210 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_11."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio211(pub u32);
impl Pio211 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio211Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio211Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio211Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio211Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio211Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio211Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio211Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio211Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio211Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio211Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio211Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio211Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio211Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio211Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio211Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio211Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio211Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio211Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio211Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio211Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio211Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio211 {
    #[inline(always)]
    fn default() -> Pio211 {
        Pio211(0)
    }
}
impl core::fmt::Debug for Pio211 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio211")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio211 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio211 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_12."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio212(pub u32);
impl Pio212 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio212Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio212Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio212Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio212Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio212Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio212Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio212Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio212Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio212Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio212Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio212Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio212Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio212Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio212Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio212Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio212Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio212Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio212Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio212Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio212Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio212Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio212 {
    #[inline(always)]
    fn default() -> Pio212 {
        Pio212(0)
    }
}
impl core::fmt::Debug for Pio212 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio212")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio212 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio212 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_13."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio213(pub u32);
impl Pio213 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio213Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio213Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio213Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio213Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio213Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio213Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio213Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio213Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio213Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio213Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio213Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio213Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio213Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio213Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio213Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio213Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio213Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio213Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio213Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio213Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio213Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio213 {
    #[inline(always)]
    fn default() -> Pio213 {
        Pio213(0)
    }
}
impl core::fmt::Debug for Pio213 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio213")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio213 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio213 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_14."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio214(pub u32);
impl Pio214 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio214Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio214Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio214Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio214Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio214Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio214Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio214Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio214Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio214Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio214Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio214Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio214Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio214Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio214Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio214Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio214Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio214Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio214Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio214Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio214Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio214Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio214 {
    #[inline(always)]
    fn default() -> Pio214 {
        Pio214(0)
    }
}
impl core::fmt::Debug for Pio214 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio214")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio214 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio214 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_15."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio215(pub u32);
impl Pio215 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio215Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio215Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio215Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio215Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio215Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio215Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio215Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio215Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio215Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio215Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio215Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio215Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio215Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio215Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio215Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio215Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio215Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio215Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio215Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio215Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio215Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio215 {
    #[inline(always)]
    fn default() -> Pio215 {
        Pio215(0)
    }
}
impl core::fmt::Debug for Pio215 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio215")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio215 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio215 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_16."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio216(pub u32);
impl Pio216 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio216Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio216Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio216Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio216Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio216Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio216Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio216Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio216Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio216Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio216Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio216Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio216Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio216Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio216Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio216Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio216Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio216Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio216Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio216Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio216Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio216Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio216 {
    #[inline(always)]
    fn default() -> Pio216 {
        Pio216(0)
    }
}
impl core::fmt::Debug for Pio216 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio216")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio216 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio216 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_17."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio217(pub u32);
impl Pio217 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio217Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio217Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio217Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio217Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio217Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio217Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio217Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio217Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio217Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio217Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio217Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio217Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio217Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio217Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio217Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio217Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio217Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio217Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio217Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio217Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio217Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio217 {
    #[inline(always)]
    fn default() -> Pio217 {
        Pio217(0)
    }
}
impl core::fmt::Debug for Pio217 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio217")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio217 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio217 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_18."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio218(pub u32);
impl Pio218 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio218Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio218Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio218Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio218Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio218Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio218Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio218Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio218Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio218Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio218Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio218Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio218Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio218Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio218Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio218Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio218Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio218Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio218Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio218Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio218Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio218Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio218 {
    #[inline(always)]
    fn default() -> Pio218 {
        Pio218(0)
    }
}
impl core::fmt::Debug for Pio218 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio218")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio218 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio218 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_19."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio219(pub u32);
impl Pio219 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio219Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio219Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio219Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio219Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio219Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio219Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio219Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio219Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio219Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio219Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio219Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio219Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio219Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio219Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio219Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio219Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio219Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio219Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio219Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio219Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio219Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio219 {
    #[inline(always)]
    fn default() -> Pio219 {
        Pio219(0)
    }
}
impl core::fmt::Debug for Pio219 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio219")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio219 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio219 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio22(pub u32);
impl Pio22 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio22Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio22Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio22Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio22Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio22Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio22Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio22Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio22Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio22Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio22Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio22Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio22Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio22Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio22Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio22Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio22Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio22Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio22Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio22Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio22Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio22Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio22 {
    #[inline(always)]
    fn default() -> Pio22 {
        Pio22(0)
    }
}
impl core::fmt::Debug for Pio22 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio22")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio22 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio22 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_20."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio220(pub u32);
impl Pio220 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio220Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio220Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio220Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio220Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio220Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio220Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio220Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio220Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio220Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio220Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio220Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio220Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio220Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio220Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio220Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio220Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio220Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio220Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio220Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio220Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio220Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio220 {
    #[inline(always)]
    fn default() -> Pio220 {
        Pio220(0)
    }
}
impl core::fmt::Debug for Pio220 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio220")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio220 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio220 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_21."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio221(pub u32);
impl Pio221 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio221Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio221Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio221Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio221Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio221Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio221Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio221Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio221Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio221Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio221Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio221Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio221Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio221Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio221Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio221Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio221Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio221Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio221Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio221Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio221Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio221Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio221 {
    #[inline(always)]
    fn default() -> Pio221 {
        Pio221(0)
    }
}
impl core::fmt::Debug for Pio221 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio221")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio221 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio221 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_22."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio222(pub u32);
impl Pio222 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio222Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio222Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio222Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio222Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio222Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio222Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio222Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio222Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio222Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio222Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio222Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio222Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio222Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio222Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio222Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio222Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio222Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio222Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio222Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio222Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio222Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio222 {
    #[inline(always)]
    fn default() -> Pio222 {
        Pio222(0)
    }
}
impl core::fmt::Debug for Pio222 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio222")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio222 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio222 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_23."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio223(pub u32);
impl Pio223 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio223Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio223Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio223Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio223Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio223Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio223Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio223Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio223Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio223Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio223Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio223Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio223Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio223Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio223Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio223Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio223Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio223Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio223Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio223Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio223Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio223Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio223 {
    #[inline(always)]
    fn default() -> Pio223 {
        Pio223(0)
    }
}
impl core::fmt::Debug for Pio223 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio223")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio223 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio223 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_24."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio224(pub u32);
impl Pio224 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio224Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio224Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio224Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio224Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio224Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio224Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio224Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio224Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio224Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio224Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio224Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio224Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio224Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio224Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio224Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio224Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio224Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio224Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio224Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio224Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio224Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio224 {
    #[inline(always)]
    fn default() -> Pio224 {
        Pio224(0)
    }
}
impl core::fmt::Debug for Pio224 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio224")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio224 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio224 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_25."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio225(pub u32);
impl Pio225 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio225Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio225Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio225Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio225Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio225Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio225Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio225Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio225Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio225Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio225Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio225Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio225Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio225Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio225Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio225Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio225Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio225Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio225Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio225Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio225Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio225Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio225 {
    #[inline(always)]
    fn default() -> Pio225 {
        Pio225(0)
    }
}
impl core::fmt::Debug for Pio225 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio225")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio225 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio225 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_26."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio226(pub u32);
impl Pio226 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio226Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio226Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio226Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio226Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio226Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio226Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio226Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio226Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio226Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio226Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio226Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio226Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio226Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio226Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio226Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio226Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio226Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio226Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio226Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio226Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio226Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio226 {
    #[inline(always)]
    fn default() -> Pio226 {
        Pio226(0)
    }
}
impl core::fmt::Debug for Pio226 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio226")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio226 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio226 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_27."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio227(pub u32);
impl Pio227 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio227Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio227Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio227Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio227Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio227Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio227Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio227Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio227Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio227Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio227Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio227Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio227Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio227Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio227Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio227Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio227Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio227Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio227Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio227Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio227Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio227Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio227 {
    #[inline(always)]
    fn default() -> Pio227 {
        Pio227(0)
    }
}
impl core::fmt::Debug for Pio227 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio227")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio227 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio227 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_28."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio228(pub u32);
impl Pio228 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio228Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio228Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio228Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio228Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio228Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio228Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio228Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio228Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio228Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio228Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio228Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio228Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio228Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio228Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio228Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio228Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio228Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio228Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio228Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio228Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio228Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio228 {
    #[inline(always)]
    fn default() -> Pio228 {
        Pio228(0)
    }
}
impl core::fmt::Debug for Pio228 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio228")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio228 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio228 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_29."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio229(pub u32);
impl Pio229 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio229Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio229Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio229Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio229Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio229Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio229Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio229Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio229Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio229Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio229Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio229Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio229Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio229Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio229Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio229Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio229Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio229Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio229Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio229Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio229Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio229Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio229 {
    #[inline(always)]
    fn default() -> Pio229 {
        Pio229(0)
    }
}
impl core::fmt::Debug for Pio229 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio229")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio229 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio229 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_3."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio23(pub u32);
impl Pio23 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio23Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio23Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio23Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio23Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio23Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio23Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio23Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio23Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio23Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio23Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio23Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio23Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio23Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio23Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio23Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio23Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio23Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio23Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio23Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio23Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio23Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio23 {
    #[inline(always)]
    fn default() -> Pio23 {
        Pio23(0)
    }
}
impl core::fmt::Debug for Pio23 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio23")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio23 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio23 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_30."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio230(pub u32);
impl Pio230 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio230Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio230Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio230Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio230Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio230Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio230Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio230Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio230Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio230Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio230Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio230Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio230Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio230Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio230Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio230Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio230Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio230Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio230Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio230Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio230Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio230Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio230 {
    #[inline(always)]
    fn default() -> Pio230 {
        Pio230(0)
    }
}
impl core::fmt::Debug for Pio230 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio230")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio230 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio230 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_31."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio231(pub u32);
impl Pio231 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio231Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio231Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio231Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio231Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio231Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio231Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio231Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio231Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio231Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio231Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio231Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio231Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio231Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio231Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio231Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio231Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio231Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio231Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio231Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio231Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio231Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio231 {
    #[inline(always)]
    fn default() -> Pio231 {
        Pio231(0)
    }
}
impl core::fmt::Debug for Pio231 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio231")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio231 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio231 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_4."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio24(pub u32);
impl Pio24 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio24Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio24Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio24Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio24Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio24Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio24Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio24Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio24Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio24Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio24Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio24Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio24Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio24Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio24Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio24Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio24Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio24Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio24Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio24Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio24Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio24Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio24 {
    #[inline(always)]
    fn default() -> Pio24 {
        Pio24(0)
    }
}
impl core::fmt::Debug for Pio24 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio24")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio24 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio24 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_5."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio25(pub u32);
impl Pio25 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio25Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio25Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio25Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio25Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio25Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio25Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio25Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio25Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio25Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio25Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio25Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio25Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio25Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio25Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio25Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio25Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio25Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio25Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio25Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio25Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio25Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio25 {
    #[inline(always)]
    fn default() -> Pio25 {
        Pio25(0)
    }
}
impl core::fmt::Debug for Pio25 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio25")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio25 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio25 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_6."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio26(pub u32);
impl Pio26 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio26Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio26Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio26Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio26Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio26Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio26Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio26Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio26Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio26Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio26Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio26Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio26Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio26Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio26Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio26Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio26Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio26Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio26Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio26Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio26Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio26Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio26 {
    #[inline(always)]
    fn default() -> Pio26 {
        Pio26(0)
    }
}
impl core::fmt::Debug for Pio26 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio26")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio26 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio26 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_7."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio27(pub u32);
impl Pio27 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio27Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio27Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio27Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio27Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio27Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio27Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio27Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio27Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio27Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio27Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio27Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio27Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio27Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio27Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio27Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio27Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio27Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio27Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio27Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio27Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio27Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio27 {
    #[inline(always)]
    fn default() -> Pio27 {
        Pio27(0)
    }
}
impl core::fmt::Debug for Pio27 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio27")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio27 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio27 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_8."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio28(pub u32);
impl Pio28 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio28Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio28Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio28Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio28Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio28Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio28Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio28Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio28Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio28Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio28Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio28Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio28Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio28Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio28Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio28Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio28Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio28Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio28Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio28Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio28Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio28Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio28 {
    #[inline(always)]
    fn default() -> Pio28 {
        Pio28(0)
    }
}
impl core::fmt::Debug for Pio28 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio28")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio28 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio28 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 2 pins PIO2_9."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio29(pub u32);
impl Pio29 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio29Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio29Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio29Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio29Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio29Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio29Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio29Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio29Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio29Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio29Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio29Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio29Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio29Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio29Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio29Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio29Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio29Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio29Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio29Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio29Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio29Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio29 {
    #[inline(always)]
    fn default() -> Pio29 {
        Pio29(0)
    }
}
impl core::fmt::Debug for Pio29 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio29")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio29 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio29 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio30(pub u32);
impl Pio30 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio30Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio30Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio30Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio30Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio30Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio30Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio30Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio30Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio30Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio30Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio30Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio30Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio30Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio30Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio30Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio30Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio30Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio30Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio30Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio30Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio30Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio30 {
    #[inline(always)]
    fn default() -> Pio30 {
        Pio30(0)
    }
}
impl core::fmt::Debug for Pio30 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio30")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio30 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio30 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio31(pub u32);
impl Pio31 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio31Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio31Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio31Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio31Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio31Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio31Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio31Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio31Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio31Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio31Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio31Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio31Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio31Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio31Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio31Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio31Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio31Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio31Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio31Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio31Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio31Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio31 {
    #[inline(always)]
    fn default() -> Pio31 {
        Pio31(0)
    }
}
impl core::fmt::Debug for Pio31 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio31")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio31 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio31 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_10."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio310(pub u32);
impl Pio310 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio310Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio310Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio310Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio310Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio310Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio310Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio310Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio310Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio310Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio310Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio310Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio310Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio310Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio310Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio310Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio310Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio310Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio310Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio310Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio310Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio310Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio310 {
    #[inline(always)]
    fn default() -> Pio310 {
        Pio310(0)
    }
}
impl core::fmt::Debug for Pio310 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio310")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio310 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio310 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_11."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio311(pub u32);
impl Pio311 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio311Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio311Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio311Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio311Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio311Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio311Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio311Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio311Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio311Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio311Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio311Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio311Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio311Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio311Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio311Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio311Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio311Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio311Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio311Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio311Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio311Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio311 {
    #[inline(always)]
    fn default() -> Pio311 {
        Pio311(0)
    }
}
impl core::fmt::Debug for Pio311 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio311")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio311 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio311 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_12."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio312(pub u32);
impl Pio312 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio312Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio312Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio312Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio312Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio312Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio312Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio312Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio312Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio312Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio312Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio312Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio312Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio312Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio312Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio312Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio312Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio312Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio312Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio312Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio312Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio312Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio312 {
    #[inline(always)]
    fn default() -> Pio312 {
        Pio312(0)
    }
}
impl core::fmt::Debug for Pio312 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio312")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio312 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio312 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_13."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio313(pub u32);
impl Pio313 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio313Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio313Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio313Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio313Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio313Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio313Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio313Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio313Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio313Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio313Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio313Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio313Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio313Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio313Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio313Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio313Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio313Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio313Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio313Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio313Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio313Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio313 {
    #[inline(always)]
    fn default() -> Pio313 {
        Pio313(0)
    }
}
impl core::fmt::Debug for Pio313 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio313")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio313 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio313 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_14."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio314(pub u32);
impl Pio314 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio314Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio314Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio314Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio314Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio314Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio314Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio314Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio314Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio314Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio314Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio314Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio314Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio314Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio314Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio314Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio314Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio314Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio314Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio314Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio314Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio314Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio314 {
    #[inline(always)]
    fn default() -> Pio314 {
        Pio314(0)
    }
}
impl core::fmt::Debug for Pio314 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio314")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio314 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio314 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_15."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio315(pub u32);
impl Pio315 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio315Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio315Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio315Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio315Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio315Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio315Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio315Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio315Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio315Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio315Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio315Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio315Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio315Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio315Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio315Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio315Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio315Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio315Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio315Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio315Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio315Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio315 {
    #[inline(always)]
    fn default() -> Pio315 {
        Pio315(0)
    }
}
impl core::fmt::Debug for Pio315 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio315")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio315 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio315 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_16."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio316(pub u32);
impl Pio316 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio316Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio316Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio316Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio316Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio316Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio316Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio316Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio316Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio316Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio316Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio316Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio316Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio316Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio316Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio316Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio316Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio316Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio316Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio316Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio316Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio316Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio316 {
    #[inline(always)]
    fn default() -> Pio316 {
        Pio316(0)
    }
}
impl core::fmt::Debug for Pio316 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio316")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio316 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio316 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_17."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio317(pub u32);
impl Pio317 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio317Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio317Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio317Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio317Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio317Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio317Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio317Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio317Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio317Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio317Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio317Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio317Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio317Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio317Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio317Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio317Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio317Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio317Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio317Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio317Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio317Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio317 {
    #[inline(always)]
    fn default() -> Pio317 {
        Pio317(0)
    }
}
impl core::fmt::Debug for Pio317 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio317")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio317 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio317 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_18."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio318(pub u32);
impl Pio318 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio318Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio318Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio318Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio318Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio318Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio318Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio318Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio318Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio318Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio318Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio318Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio318Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio318Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio318Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio318Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio318Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio318Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio318Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio318Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio318Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio318Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio318 {
    #[inline(always)]
    fn default() -> Pio318 {
        Pio318(0)
    }
}
impl core::fmt::Debug for Pio318 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio318")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio318 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio318 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_19."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio319(pub u32);
impl Pio319 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio319Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio319Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio319Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio319Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio319Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio319Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio319Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio319Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio319Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio319Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio319Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio319Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio319Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio319Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio319Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio319Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio319Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio319Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio319Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio319Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio319Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio319 {
    #[inline(always)]
    fn default() -> Pio319 {
        Pio319(0)
    }
}
impl core::fmt::Debug for Pio319 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio319")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio319 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio319 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio32(pub u32);
impl Pio32 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio32Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio32Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio32Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio32Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio32Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio32Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio32Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio32Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio32Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio32Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio32Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio32Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio32Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio32Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio32Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio32Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio32Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio32Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio32Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio32Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio32Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio32 {
    #[inline(always)]
    fn default() -> Pio32 {
        Pio32(0)
    }
}
impl core::fmt::Debug for Pio32 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio32")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio32 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio32 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_20."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio320(pub u32);
impl Pio320 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio320Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio320Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio320Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio320Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio320Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio320Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio320Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio320Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio320Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio320Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio320Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio320Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio320Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio320Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio320Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio320Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio320Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio320Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio320Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio320Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio320Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio320 {
    #[inline(always)]
    fn default() -> Pio320 {
        Pio320(0)
    }
}
impl core::fmt::Debug for Pio320 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio320")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio320 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio320 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_21."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio321(pub u32);
impl Pio321 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio321Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio321Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio321Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio321Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio321Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio321Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio321Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio321Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio321Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio321Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio321Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio321Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio321Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio321Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio321Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio321Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio321Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio321Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio321 {
    #[inline(always)]
    fn default() -> Pio321 {
        Pio321(0)
    }
}
impl core::fmt::Debug for Pio321 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio321")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio321 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio321 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_22."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio322(pub u32);
impl Pio322 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio322Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio322Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio322Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio322Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio322Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio322Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio322Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio322Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio322Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio322Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio322Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio322Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio322Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio322Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio322Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio322Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio322Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio322Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio322 {
    #[inline(always)]
    fn default() -> Pio322 {
        Pio322(0)
    }
}
impl core::fmt::Debug for Pio322 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio322")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio322 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio322 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_23."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio323(pub u32);
impl Pio323 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio323Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio323Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio323Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Controls slew rate of I2C pad."]
    #[must_use]
    #[inline(always)]
    pub const fn i2cslew(&self) -> super::vals::Pio323I2cslew {
        let val = (self.0 >> 6usize) & 0x01;
        super::vals::Pio323I2cslew::from_bits(val as u8)
    }
    #[doc = "Controls slew rate of I2C pad."]
    #[inline(always)]
    pub const fn set_i2cslew(&mut self, val: super::vals::Pio323I2cslew) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val.to_bits() as u32) & 0x01) << 6usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio323Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio323Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio323Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio323Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio323Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio323Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio323Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio323Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio323Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Controls the current sink capability of the pin."]
    #[must_use]
    #[inline(always)]
    pub const fn i2cdrive(&self) -> super::vals::Pio323I2cdrive {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio323I2cdrive::from_bits(val as u8)
    }
    #[doc = "Controls the current sink capability of the pin."]
    #[inline(always)]
    pub const fn set_i2cdrive(&mut self, val: super::vals::Pio323I2cdrive) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Configures I2C features for standard mode, fast mode, and Fast Mode Plus operation."]
    #[must_use]
    #[inline(always)]
    pub const fn i2cfilter(&self) -> super::vals::Pio323I2cfilter {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio323I2cfilter::from_bits(val as u8)
    }
    #[doc = "Configures I2C features for standard mode, fast mode, and Fast Mode Plus operation."]
    #[inline(always)]
    pub const fn set_i2cfilter(&mut self, val: super::vals::Pio323I2cfilter) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio323 {
    #[inline(always)]
    fn default() -> Pio323 {
        Pio323(0)
    }
}
impl core::fmt::Debug for Pio323 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio323")
            .field("func", &self.func())
            .field("i2cslew", &self.i2cslew())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("i2cdrive", &self.i2cdrive())
            .field("i2cfilter", &self.i2cfilter())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio323 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio323 {{ func: {:?}, i2cslew: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, i2cdrive: {:?}, i2cfilter: {:?} }}" , self . func () , self . i2cslew () , self . invert () , self . digimode () , self . filteroff () , self . i2cdrive () , self . i2cfilter ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_24."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio324(pub u32);
impl Pio324 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio324Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio324Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio324Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Controls slew rate of I2C pad."]
    #[must_use]
    #[inline(always)]
    pub const fn i2cslew(&self) -> super::vals::Pio324I2cslew {
        let val = (self.0 >> 6usize) & 0x01;
        super::vals::Pio324I2cslew::from_bits(val as u8)
    }
    #[doc = "Controls slew rate of I2C pad."]
    #[inline(always)]
    pub const fn set_i2cslew(&mut self, val: super::vals::Pio324I2cslew) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val.to_bits() as u32) & 0x01) << 6usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio324Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio324Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio324Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio324Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio324Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio324Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio324Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio324Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio324Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Controls the current sink capability of the pin."]
    #[must_use]
    #[inline(always)]
    pub const fn i2cdrive(&self) -> super::vals::Pio324I2cdrive {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio324I2cdrive::from_bits(val as u8)
    }
    #[doc = "Controls the current sink capability of the pin."]
    #[inline(always)]
    pub const fn set_i2cdrive(&mut self, val: super::vals::Pio324I2cdrive) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Configures I2C features for standard mode, fast mode, and Fast Mode Plus operation."]
    #[must_use]
    #[inline(always)]
    pub const fn i2cfilter(&self) -> super::vals::Pio324I2cfilter {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio324I2cfilter::from_bits(val as u8)
    }
    #[doc = "Configures I2C features for standard mode, fast mode, and Fast Mode Plus operation."]
    #[inline(always)]
    pub const fn set_i2cfilter(&mut self, val: super::vals::Pio324I2cfilter) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio324 {
    #[inline(always)]
    fn default() -> Pio324 {
        Pio324(0)
    }
}
impl core::fmt::Debug for Pio324 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio324")
            .field("func", &self.func())
            .field("i2cslew", &self.i2cslew())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("i2cdrive", &self.i2cdrive())
            .field("i2cfilter", &self.i2cfilter())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio324 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio324 {{ func: {:?}, i2cslew: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, i2cdrive: {:?}, i2cfilter: {:?} }}" , self . func () , self . i2cslew () , self . invert () , self . digimode () , self . filteroff () , self . i2cdrive () , self . i2cfilter ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_25."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio325(pub u32);
impl Pio325 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio325Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio325Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio325Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio325Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio325Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio325Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio325Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio325Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio325Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio325Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio325Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio325Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio325Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio325Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio325Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio325Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio325Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio325Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio325Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio325Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio325Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio325 {
    #[inline(always)]
    fn default() -> Pio325 {
        Pio325(0)
    }
}
impl core::fmt::Debug for Pio325 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio325")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio325 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio325 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_26."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio326(pub u32);
impl Pio326 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio326Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio326Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio326Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio326Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio326Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio326Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio326Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio326Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio326Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio326Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio326Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio326Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio326Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio326Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio326Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio326Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio326Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio326Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio326Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio326Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio326Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio326 {
    #[inline(always)]
    fn default() -> Pio326 {
        Pio326(0)
    }
}
impl core::fmt::Debug for Pio326 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio326")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio326 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio326 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_27."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio327(pub u32);
impl Pio327 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio327Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio327Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio327Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio327Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio327Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio327Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio327Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio327Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio327Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio327Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio327Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio327Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio327Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio327Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio327Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio327Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio327Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio327Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio327Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio327Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio327Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio327 {
    #[inline(always)]
    fn default() -> Pio327 {
        Pio327(0)
    }
}
impl core::fmt::Debug for Pio327 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio327")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio327 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio327 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_28."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio328(pub u32);
impl Pio328 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio328Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio328Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio328Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio328Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio328Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio328Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio328Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio328Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio328Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio328Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio328Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio328Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio328Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio328Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio328Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio328Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio328Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio328Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio328Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio328Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio328Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio328 {
    #[inline(always)]
    fn default() -> Pio328 {
        Pio328(0)
    }
}
impl core::fmt::Debug for Pio328 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio328")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio328 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio328 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_29."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio329(pub u32);
impl Pio329 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio329Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio329Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio329Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio329Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio329Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio329Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio329Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio329Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio329Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio329Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio329Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio329Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio329Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio329Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio329Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio329Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio329Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio329Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio329Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio329Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio329Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio329 {
    #[inline(always)]
    fn default() -> Pio329 {
        Pio329(0)
    }
}
impl core::fmt::Debug for Pio329 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio329")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio329 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio329 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_3."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio33(pub u32);
impl Pio33 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio33Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio33Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio33Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio33Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio33Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio33Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio33Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio33Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio33Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio33Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio33Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio33Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio33Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio33Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio33Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio33Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio33Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio33Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio33Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio33Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio33Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio33 {
    #[inline(always)]
    fn default() -> Pio33 {
        Pio33(0)
    }
}
impl core::fmt::Debug for Pio33 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio33")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio33 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio33 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_30."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio330(pub u32);
impl Pio330 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio330Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio330Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio330Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio330Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio330Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio330Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio330Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio330Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio330Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio330Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio330Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio330Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio330Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio330Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio330Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio330Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio330Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio330Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio330Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio330Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio330Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio330 {
    #[inline(always)]
    fn default() -> Pio330 {
        Pio330(0)
    }
}
impl core::fmt::Debug for Pio330 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio330")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio330 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio330 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_31."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio331(pub u32);
impl Pio331 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio331Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio331Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio331Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio331Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio331Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio331Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio331Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio331Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio331Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio331Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio331Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio331Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio331Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio331Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio331Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio331Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio331Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio331Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio331Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio331Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio331Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio331 {
    #[inline(always)]
    fn default() -> Pio331 {
        Pio331(0)
    }
}
impl core::fmt::Debug for Pio331 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio331")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio331 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio331 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_4."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio34(pub u32);
impl Pio34 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio34Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio34Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio34Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio34Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio34Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio34Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio34Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio34Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio34Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio34Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio34Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio34Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio34Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio34Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio34Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio34Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio34Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio34Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio34Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio34Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio34Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio34 {
    #[inline(always)]
    fn default() -> Pio34 {
        Pio34(0)
    }
}
impl core::fmt::Debug for Pio34 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio34")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio34 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio34 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_5."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio35(pub u32);
impl Pio35 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio35Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio35Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio35Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio35Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio35Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio35Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio35Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio35Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio35Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio35Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio35Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio35Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio35Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio35Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio35Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio35Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio35Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio35Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio35Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio35Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio35Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio35 {
    #[inline(always)]
    fn default() -> Pio35 {
        Pio35(0)
    }
}
impl core::fmt::Debug for Pio35 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio35")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio35 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio35 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_6."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio36(pub u32);
impl Pio36 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio36Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio36Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio36Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio36Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio36Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio36Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio36Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio36Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio36Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio36Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio36Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio36Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio36Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio36Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio36Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio36Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio36Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio36Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio36Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio36Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio36Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio36 {
    #[inline(always)]
    fn default() -> Pio36 {
        Pio36(0)
    }
}
impl core::fmt::Debug for Pio36 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio36")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio36 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio36 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_7."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio37(pub u32);
impl Pio37 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio37Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio37Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio37Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio37Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio37Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio37Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio37Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio37Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio37Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio37Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio37Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio37Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio37Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio37Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio37Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio37Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio37Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio37Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio37Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio37Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio37Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio37 {
    #[inline(always)]
    fn default() -> Pio37 {
        Pio37(0)
    }
}
impl core::fmt::Debug for Pio37 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio37")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio37 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio37 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_8."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio38(pub u32);
impl Pio38 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio38Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio38Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio38Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio38Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio38Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio38Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio38Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio38Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio38Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio38Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio38Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio38Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio38Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio38Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio38Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio38Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio38Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio38Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio38Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio38Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio38Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio38 {
    #[inline(always)]
    fn default() -> Pio38 {
        Pio38(0)
    }
}
impl core::fmt::Debug for Pio38 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio38")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio38 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio38 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 3 pins PIO3_9."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio39(pub u32);
impl Pio39 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio39Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio39Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio39Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio39Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio39Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio39Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio39Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio39Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio39Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio39Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio39Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio39Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio39Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio39Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio39Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio39Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio39Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio39Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio39Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio39Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio39Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio39 {
    #[inline(always)]
    fn default() -> Pio39 {
        Pio39(0)
    }
}
impl core::fmt::Debug for Pio39 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio39")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio39 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio39 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio40(pub u32);
impl Pio40 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio40Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio40Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio40Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio40Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio40Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio40Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio40Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio40Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio40Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio40Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio40Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio40Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio40Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio40Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio40Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio40Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio40Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio40Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio40Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio40Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio40Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio40 {
    #[inline(always)]
    fn default() -> Pio40 {
        Pio40(0)
    }
}
impl core::fmt::Debug for Pio40 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio40")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio40 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio40 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio41(pub u32);
impl Pio41 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio41Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio41Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio41Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio41Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio41Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio41Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio41Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio41Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio41Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio41Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio41Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio41Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio41Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio41Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio41Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio41Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio41Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio41Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio41Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio41Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio41Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio41 {
    #[inline(always)]
    fn default() -> Pio41 {
        Pio41(0)
    }
}
impl core::fmt::Debug for Pio41 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio41")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio41 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio41 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_10."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio410(pub u32);
impl Pio410 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio410Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio410Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio410Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio410Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio410Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio410Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio410Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio410Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio410Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio410Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio410Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio410Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio410Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio410Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio410Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio410Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio410Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio410Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio410Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio410Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio410Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio410 {
    #[inline(always)]
    fn default() -> Pio410 {
        Pio410(0)
    }
}
impl core::fmt::Debug for Pio410 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio410")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio410 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio410 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_11."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio411(pub u32);
impl Pio411 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio411Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio411Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio411Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio411Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio411Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio411Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio411Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio411Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio411Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio411Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio411Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio411Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio411Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio411Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio411Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio411Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio411Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio411Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio411Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio411Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio411Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio411 {
    #[inline(always)]
    fn default() -> Pio411 {
        Pio411(0)
    }
}
impl core::fmt::Debug for Pio411 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio411")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio411 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio411 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_12."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio412(pub u32);
impl Pio412 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio412Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio412Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio412Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio412Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio412Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio412Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio412Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio412Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio412Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio412Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio412Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio412Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio412Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio412Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio412Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio412Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio412Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio412Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio412Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio412Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio412Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio412 {
    #[inline(always)]
    fn default() -> Pio412 {
        Pio412(0)
    }
}
impl core::fmt::Debug for Pio412 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio412")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio412 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio412 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_13."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio413(pub u32);
impl Pio413 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio413Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio413Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio413Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio413Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio413Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio413Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio413Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio413Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio413Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio413Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio413Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio413Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio413Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio413Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio413Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio413Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio413Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio413Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio413Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio413Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio413Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio413 {
    #[inline(always)]
    fn default() -> Pio413 {
        Pio413(0)
    }
}
impl core::fmt::Debug for Pio413 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio413")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio413 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio413 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_14."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio414(pub u32);
impl Pio414 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio414Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio414Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio414Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio414Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio414Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio414Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio414Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio414Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio414Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio414Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio414Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio414Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio414Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio414Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio414Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio414Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio414Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio414Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio414Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio414Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio414Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio414 {
    #[inline(always)]
    fn default() -> Pio414 {
        Pio414(0)
    }
}
impl core::fmt::Debug for Pio414 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio414")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio414 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio414 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_15."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio415(pub u32);
impl Pio415 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio415Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio415Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio415Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio415Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio415Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio415Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio415Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio415Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio415Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio415Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio415Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio415Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio415Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio415Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio415Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio415Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio415Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio415Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio415Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio415Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio415Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio415 {
    #[inline(always)]
    fn default() -> Pio415 {
        Pio415(0)
    }
}
impl core::fmt::Debug for Pio415 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio415")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio415 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio415 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_16."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio416(pub u32);
impl Pio416 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio416Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio416Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio416Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio416Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio416Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio416Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio416Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio416Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio416Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio416Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio416Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio416Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio416Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio416Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio416Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio416Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio416Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio416Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio416Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio416Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio416Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio416 {
    #[inline(always)]
    fn default() -> Pio416 {
        Pio416(0)
    }
}
impl core::fmt::Debug for Pio416 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio416")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio416 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio416 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_17."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio417(pub u32);
impl Pio417 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio417Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio417Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio417Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio417Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio417Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio417Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio417Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio417Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio417Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio417Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio417Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio417Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio417Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio417Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio417Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio417Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio417Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio417Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio417Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio417Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio417Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio417 {
    #[inline(always)]
    fn default() -> Pio417 {
        Pio417(0)
    }
}
impl core::fmt::Debug for Pio417 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio417")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio417 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio417 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_18."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio418(pub u32);
impl Pio418 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio418Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio418Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio418Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio418Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio418Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio418Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio418Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio418Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio418Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio418Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio418Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio418Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio418Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio418Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio418Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio418Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio418Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio418Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio418Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio418Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio418Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio418 {
    #[inline(always)]
    fn default() -> Pio418 {
        Pio418(0)
    }
}
impl core::fmt::Debug for Pio418 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio418")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio418 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio418 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_19."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio419(pub u32);
impl Pio419 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio419Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio419Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio419Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio419Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio419Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio419Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio419Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio419Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio419Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio419Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio419Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio419Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio419Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio419Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio419Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio419Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio419Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio419Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio419Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio419Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio419Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio419 {
    #[inline(always)]
    fn default() -> Pio419 {
        Pio419(0)
    }
}
impl core::fmt::Debug for Pio419 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio419")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio419 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio419 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio42(pub u32);
impl Pio42 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio42Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio42Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio42Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio42Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio42Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio42Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio42Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio42Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio42Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio42Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio42Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio42Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio42Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio42Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio42Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio42Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio42Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio42Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio42Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio42Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio42Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio42 {
    #[inline(always)]
    fn default() -> Pio42 {
        Pio42(0)
    }
}
impl core::fmt::Debug for Pio42 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio42")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio42 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio42 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_20."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio420(pub u32);
impl Pio420 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio420Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio420Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio420Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio420Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio420Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio420Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio420Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio420Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio420Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio420Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio420Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio420Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio420Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio420Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio420Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio420Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio420Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio420Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio420Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio420Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio420Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio420 {
    #[inline(always)]
    fn default() -> Pio420 {
        Pio420(0)
    }
}
impl core::fmt::Debug for Pio420 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio420")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio420 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio420 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_21."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio421(pub u32);
impl Pio421 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio421Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio421Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio421Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio421Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio421Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio421Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio421Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio421Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio421Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio421Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio421Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio421Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio421Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio421Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio421Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio421Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio421Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio421Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio421Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio421Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio421Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio421 {
    #[inline(always)]
    fn default() -> Pio421 {
        Pio421(0)
    }
}
impl core::fmt::Debug for Pio421 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio421")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio421 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio421 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_22."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio422(pub u32);
impl Pio422 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio422Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio422Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio422Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio422Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio422Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio422Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio422Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio422Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio422Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio422Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio422Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio422Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio422Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio422Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio422Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio422Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio422Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio422Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio422Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio422Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio422Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio422 {
    #[inline(always)]
    fn default() -> Pio422 {
        Pio422(0)
    }
}
impl core::fmt::Debug for Pio422 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio422")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio422 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio422 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_23."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio423(pub u32);
impl Pio423 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio423Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio423Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio423Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio423Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio423Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio423Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio423Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio423Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio423Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio423Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio423Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio423Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio423Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio423Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio423Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio423Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio423Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio423Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio423Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio423Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio423Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio423 {
    #[inline(always)]
    fn default() -> Pio423 {
        Pio423(0)
    }
}
impl core::fmt::Debug for Pio423 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio423")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio423 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio423 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_24."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio424(pub u32);
impl Pio424 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio424Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio424Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio424Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio424Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio424Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio424Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio424Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio424Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio424Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio424Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio424Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio424Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio424Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio424Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio424Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio424Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio424Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio424Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio424Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio424Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio424Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio424 {
    #[inline(always)]
    fn default() -> Pio424 {
        Pio424(0)
    }
}
impl core::fmt::Debug for Pio424 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio424")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio424 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio424 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_25."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio425(pub u32);
impl Pio425 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio425Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio425Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio425Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio425Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio425Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio425Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio425Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio425Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio425Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio425Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio425Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio425Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio425Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio425Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio425Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio425Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio425Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio425Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio425Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio425Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio425Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio425 {
    #[inline(always)]
    fn default() -> Pio425 {
        Pio425(0)
    }
}
impl core::fmt::Debug for Pio425 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio425")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio425 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio425 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_26."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio426(pub u32);
impl Pio426 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio426Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio426Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio426Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio426Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio426Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio426Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio426Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio426Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio426Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio426Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio426Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio426Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio426Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio426Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio426Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio426Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio426Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio426Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio426Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio426Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio426Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio426 {
    #[inline(always)]
    fn default() -> Pio426 {
        Pio426(0)
    }
}
impl core::fmt::Debug for Pio426 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio426")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio426 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio426 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_27."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio427(pub u32);
impl Pio427 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio427Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio427Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio427Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio427Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio427Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio427Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio427Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio427Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio427Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio427Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio427Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio427Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio427Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio427Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio427Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio427Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio427Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio427Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio427Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio427Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio427Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio427 {
    #[inline(always)]
    fn default() -> Pio427 {
        Pio427(0)
    }
}
impl core::fmt::Debug for Pio427 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio427")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio427 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio427 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_28."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio428(pub u32);
impl Pio428 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio428Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio428Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio428Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio428Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio428Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio428Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio428Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio428Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio428Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio428Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio428Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio428Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio428Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio428Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio428Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio428Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio428Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio428Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio428Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio428Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio428Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio428 {
    #[inline(always)]
    fn default() -> Pio428 {
        Pio428(0)
    }
}
impl core::fmt::Debug for Pio428 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio428")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio428 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio428 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_29."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio429(pub u32);
impl Pio429 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio429Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio429Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio429Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio429Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio429Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio429Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio429Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio429Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio429Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio429Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio429Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio429Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio429Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio429Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio429Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio429Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio429Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio429Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio429Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio429Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio429Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio429 {
    #[inline(always)]
    fn default() -> Pio429 {
        Pio429(0)
    }
}
impl core::fmt::Debug for Pio429 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio429")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio429 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio429 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_3."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio43(pub u32);
impl Pio43 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio43Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio43Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio43Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio43Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio43Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio43Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio43Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio43Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio43Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio43Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio43Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio43Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio43Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio43Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio43Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio43Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio43Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio43Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio43Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio43Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio43Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio43 {
    #[inline(always)]
    fn default() -> Pio43 {
        Pio43(0)
    }
}
impl core::fmt::Debug for Pio43 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio43")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio43 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio43 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_30."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio430(pub u32);
impl Pio430 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio430Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio430Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio430Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio430Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio430Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio430Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio430Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio430Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio430Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio430Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio430Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio430Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio430Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio430Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio430Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio430Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio430Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio430Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio430Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio430Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio430Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio430 {
    #[inline(always)]
    fn default() -> Pio430 {
        Pio430(0)
    }
}
impl core::fmt::Debug for Pio430 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio430")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio430 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio430 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_31."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio431(pub u32);
impl Pio431 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio431Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio431Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio431Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio431Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio431Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio431Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio431Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio431Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio431Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio431Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio431Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio431Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio431Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio431Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio431Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio431Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio431Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio431Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio431Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio431Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio431Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio431 {
    #[inline(always)]
    fn default() -> Pio431 {
        Pio431(0)
    }
}
impl core::fmt::Debug for Pio431 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio431")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio431 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio431 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_4."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio44(pub u32);
impl Pio44 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio44Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio44Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio44Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio44Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio44Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio44Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio44Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio44Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio44Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio44Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio44Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio44Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio44Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio44Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio44Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio44Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio44Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio44Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio44Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio44Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio44Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio44 {
    #[inline(always)]
    fn default() -> Pio44 {
        Pio44(0)
    }
}
impl core::fmt::Debug for Pio44 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio44")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio44 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio44 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_5."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio45(pub u32);
impl Pio45 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio45Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio45Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio45Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio45Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio45Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio45Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio45Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio45Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio45Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio45Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio45Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio45Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio45Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio45Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio45Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio45Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio45Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio45Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio45Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio45Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio45Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio45 {
    #[inline(always)]
    fn default() -> Pio45 {
        Pio45(0)
    }
}
impl core::fmt::Debug for Pio45 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio45")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio45 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio45 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_6."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio46(pub u32);
impl Pio46 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio46Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio46Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio46Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio46Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio46Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio46Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio46Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio46Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio46Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio46Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio46Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio46Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio46Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio46Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio46Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio46Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio46Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio46Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio46Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio46Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio46Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio46 {
    #[inline(always)]
    fn default() -> Pio46 {
        Pio46(0)
    }
}
impl core::fmt::Debug for Pio46 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio46")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio46 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio46 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_7."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio47(pub u32);
impl Pio47 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio47Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio47Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio47Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio47Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio47Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio47Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio47Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio47Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio47Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio47Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio47Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio47Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio47Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio47Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio47Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio47Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio47Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio47Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio47Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio47Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio47Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio47 {
    #[inline(always)]
    fn default() -> Pio47 {
        Pio47(0)
    }
}
impl core::fmt::Debug for Pio47 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio47")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio47 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio47 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_8."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio48(pub u32);
impl Pio48 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio48Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio48Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio48Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio48Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio48Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio48Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio48Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio48Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio48Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio48Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio48Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio48Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio48Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio48Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio48Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio48Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio48Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio48Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio48Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio48Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio48Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio48 {
    #[inline(always)]
    fn default() -> Pio48 {
        Pio48(0)
    }
}
impl core::fmt::Debug for Pio48 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio48")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio48 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio48 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 4 pins PIO4_9."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio49(pub u32);
impl Pio49 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio49Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio49Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio49Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio49Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio49Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio49Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio49Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio49Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio49Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio49Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio49Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio49Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio49Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio49Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio49Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio49Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio49Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio49Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio49Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio49Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio49Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio49 {
    #[inline(always)]
    fn default() -> Pio49 {
        Pio49(0)
    }
}
impl core::fmt::Debug for Pio49 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio49")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio49 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio49 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio50(pub u32);
impl Pio50 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio50Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio50Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio50Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio50Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio50Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio50Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio50Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio50Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio50Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio50Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio50Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio50Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio50Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio50Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio50Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio50Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio50Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio50Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio50Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio50Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio50Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio50 {
    #[inline(always)]
    fn default() -> Pio50 {
        Pio50(0)
    }
}
impl core::fmt::Debug for Pio50 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio50")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio50 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio50 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio51(pub u32);
impl Pio51 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio51Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio51Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio51Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio51Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio51Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio51Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio51Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio51Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio51Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio51Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio51Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio51Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio51Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio51Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio51Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio51Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio51Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio51Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio51Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio51Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio51Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio51 {
    #[inline(always)]
    fn default() -> Pio51 {
        Pio51(0)
    }
}
impl core::fmt::Debug for Pio51 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio51")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio51 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio51 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_10."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio510(pub u32);
impl Pio510 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio510Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio510Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio510Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio510Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio510Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio510Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio510Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio510Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio510Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio510Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio510Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio510Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio510Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio510Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio510Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio510Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio510Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio510Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio510Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio510Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio510Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio510 {
    #[inline(always)]
    fn default() -> Pio510 {
        Pio510(0)
    }
}
impl core::fmt::Debug for Pio510 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio510")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio510 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio510 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_11."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio511(pub u32);
impl Pio511 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio511Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio511Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio511Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio511Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio511Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio511Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio511Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio511Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio511Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio511Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio511Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio511Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio511Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio511Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio511Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio511Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio511Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio511Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio511Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio511Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio511Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio511 {
    #[inline(always)]
    fn default() -> Pio511 {
        Pio511(0)
    }
}
impl core::fmt::Debug for Pio511 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio511")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio511 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio511 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_12."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio512(pub u32);
impl Pio512 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio512Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio512Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio512Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio512Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio512Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio512Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio512Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio512Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio512Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio512Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio512Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio512Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio512Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio512Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio512Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio512Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio512Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio512Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio512Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio512Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio512Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio512 {
    #[inline(always)]
    fn default() -> Pio512 {
        Pio512(0)
    }
}
impl core::fmt::Debug for Pio512 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio512")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio512 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio512 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_13."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio513(pub u32);
impl Pio513 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio513Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio513Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio513Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio513Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio513Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio513Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio513Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio513Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio513Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio513Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio513Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio513Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio513Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio513Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio513Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio513Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio513Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio513Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio513Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio513Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio513Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio513 {
    #[inline(always)]
    fn default() -> Pio513 {
        Pio513(0)
    }
}
impl core::fmt::Debug for Pio513 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio513")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio513 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio513 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_14."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio514(pub u32);
impl Pio514 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio514Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio514Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio514Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio514Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio514Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio514Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio514Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio514Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio514Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio514Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio514Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio514Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio514Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio514Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio514Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio514Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio514Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio514Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio514Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio514Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio514Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio514 {
    #[inline(always)]
    fn default() -> Pio514 {
        Pio514(0)
    }
}
impl core::fmt::Debug for Pio514 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio514")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio514 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio514 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_15."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio515(pub u32);
impl Pio515 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio515Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio515Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio515Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio515Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio515Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio515Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio515Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio515Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio515Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio515Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio515Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio515Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio515Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio515Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio515Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio515Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio515Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio515Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio515Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio515Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio515Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio515 {
    #[inline(always)]
    fn default() -> Pio515 {
        Pio515(0)
    }
}
impl core::fmt::Debug for Pio515 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio515")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio515 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio515 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_16."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio516(pub u32);
impl Pio516 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio516Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio516Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio516Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio516Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio516Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio516Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio516Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio516Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio516Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio516Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio516Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio516Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio516Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio516Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio516Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio516Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio516Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio516Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio516Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio516Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio516Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio516 {
    #[inline(always)]
    fn default() -> Pio516 {
        Pio516(0)
    }
}
impl core::fmt::Debug for Pio516 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio516")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio516 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio516 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_17."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio517(pub u32);
impl Pio517 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio517Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio517Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio517Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio517Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio517Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio517Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio517Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio517Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio517Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio517Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio517Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio517Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio517Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio517Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio517Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio517Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio517Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio517Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio517Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio517Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio517Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio517 {
    #[inline(always)]
    fn default() -> Pio517 {
        Pio517(0)
    }
}
impl core::fmt::Debug for Pio517 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio517")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio517 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio517 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_18."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio518(pub u32);
impl Pio518 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio518Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio518Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio518Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio518Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio518Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio518Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio518Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio518Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio518Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio518Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio518Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio518Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio518Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio518Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio518Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio518Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio518Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio518Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio518Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio518Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio518Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio518 {
    #[inline(always)]
    fn default() -> Pio518 {
        Pio518(0)
    }
}
impl core::fmt::Debug for Pio518 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio518")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio518 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio518 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_19."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio519(pub u32);
impl Pio519 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio519Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio519Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio519Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio519Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio519Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio519Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio519Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio519Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio519Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio519Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio519Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio519Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio519Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio519Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio519Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio519Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio519Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio519Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio519Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio519Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio519Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio519 {
    #[inline(always)]
    fn default() -> Pio519 {
        Pio519(0)
    }
}
impl core::fmt::Debug for Pio519 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio519")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio519 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio519 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_2."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio52(pub u32);
impl Pio52 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio52Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio52Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio52Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio52Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio52Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio52Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio52Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio52Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio52Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio52Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio52Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio52Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio52Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio52Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio52Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio52Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio52Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio52Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio52Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio52Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio52Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio52 {
    #[inline(always)]
    fn default() -> Pio52 {
        Pio52(0)
    }
}
impl core::fmt::Debug for Pio52 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio52")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio52 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio52 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_20."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio520(pub u32);
impl Pio520 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio520Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio520Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio520Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio520Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio520Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio520Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio520Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio520Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio520Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio520Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio520Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio520Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio520Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio520Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio520Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio520Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio520Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio520Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio520Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio520Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio520Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio520 {
    #[inline(always)]
    fn default() -> Pio520 {
        Pio520(0)
    }
}
impl core::fmt::Debug for Pio520 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio520")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio520 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio520 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_21."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio521(pub u32);
impl Pio521 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio521Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio521Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio521Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio521Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio521Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio521Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio521Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio521Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio521Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio521Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio521Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio521Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio521Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio521Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio521Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio521Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio521Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio521Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio521Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio521Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio521Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio521 {
    #[inline(always)]
    fn default() -> Pio521 {
        Pio521(0)
    }
}
impl core::fmt::Debug for Pio521 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio521")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio521 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio521 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_22."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio522(pub u32);
impl Pio522 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio522Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio522Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio522Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio522Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio522Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio522Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio522Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio522Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio522Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio522Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio522Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio522Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio522Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio522Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio522Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio522Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio522Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio522Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio522Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio522Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio522Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio522 {
    #[inline(always)]
    fn default() -> Pio522 {
        Pio522(0)
    }
}
impl core::fmt::Debug for Pio522 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio522")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio522 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio522 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_23."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio523(pub u32);
impl Pio523 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio523Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio523Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio523Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio523Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio523Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio523Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio523Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio523Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio523Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio523Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio523Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio523Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio523Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio523Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio523Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio523Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio523Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio523Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio523Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio523Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio523Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio523 {
    #[inline(always)]
    fn default() -> Pio523 {
        Pio523(0)
    }
}
impl core::fmt::Debug for Pio523 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio523")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio523 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio523 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_24."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio524(pub u32);
impl Pio524 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio524Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio524Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio524Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio524Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio524Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio524Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio524Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio524Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio524Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio524Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio524Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio524Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio524Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio524Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio524Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio524Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio524Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio524Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio524Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio524Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio524Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio524 {
    #[inline(always)]
    fn default() -> Pio524 {
        Pio524(0)
    }
}
impl core::fmt::Debug for Pio524 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio524")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio524 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio524 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_25."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio525(pub u32);
impl Pio525 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio525Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio525Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio525Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio525Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio525Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio525Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio525Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio525Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio525Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio525Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio525Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio525Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio525Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio525Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio525Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio525Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio525Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio525Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio525Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio525Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio525Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio525 {
    #[inline(always)]
    fn default() -> Pio525 {
        Pio525(0)
    }
}
impl core::fmt::Debug for Pio525 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio525")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio525 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio525 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_26."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio526(pub u32);
impl Pio526 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio526Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio526Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio526Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio526Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio526Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio526Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio526Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio526Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio526Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio526Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio526Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio526Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio526Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio526Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio526Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio526Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio526Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio526Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio526Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio526Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio526Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio526 {
    #[inline(always)]
    fn default() -> Pio526 {
        Pio526(0)
    }
}
impl core::fmt::Debug for Pio526 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio526")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio526 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio526 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_27."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio527(pub u32);
impl Pio527 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio527Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio527Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio527Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio527Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio527Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio527Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio527Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio527Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio527Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio527Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio527Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio527Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio527Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio527Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio527Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio527Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio527Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio527Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio527Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio527Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio527Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio527 {
    #[inline(always)]
    fn default() -> Pio527 {
        Pio527(0)
    }
}
impl core::fmt::Debug for Pio527 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio527")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio527 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio527 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_28."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio528(pub u32);
impl Pio528 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio528Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio528Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio528Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio528Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio528Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio528Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio528Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio528Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio528Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio528Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio528Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio528Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio528Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio528Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio528Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio528Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio528Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio528Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio528Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio528Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio528Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio528 {
    #[inline(always)]
    fn default() -> Pio528 {
        Pio528(0)
    }
}
impl core::fmt::Debug for Pio528 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio528")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio528 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio528 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_29."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio529(pub u32);
impl Pio529 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio529Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio529Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio529Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio529Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio529Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio529Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio529Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio529Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio529Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio529Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio529Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio529Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio529Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio529Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio529Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio529Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio529Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio529Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio529Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio529Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio529Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio529 {
    #[inline(always)]
    fn default() -> Pio529 {
        Pio529(0)
    }
}
impl core::fmt::Debug for Pio529 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio529")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio529 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio529 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_3."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio53(pub u32);
impl Pio53 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio53Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio53Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio53Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio53Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio53Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio53Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio53Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio53Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio53Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio53Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio53Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio53Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio53Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio53Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio53Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio53Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio53Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio53Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio53Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio53Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio53Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio53 {
    #[inline(always)]
    fn default() -> Pio53 {
        Pio53(0)
    }
}
impl core::fmt::Debug for Pio53 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio53")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio53 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio53 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_30."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio530(pub u32);
impl Pio530 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio530Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio530Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio530Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio530Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio530Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio530Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio530Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio530Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio530Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio530Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio530Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio530Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio530Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio530Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio530Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio530Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio530Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio530Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio530Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio530Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio530Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio530 {
    #[inline(always)]
    fn default() -> Pio530 {
        Pio530(0)
    }
}
impl core::fmt::Debug for Pio530 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio530")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio530 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio530 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_31."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio531(pub u32);
impl Pio531 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio531Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio531Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio531Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio531Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio531Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio531Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio531Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio531Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio531Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio531Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio531Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio531Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio531Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio531Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio531Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio531Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio531Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio531Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio531Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio531Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio531Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio531 {
    #[inline(always)]
    fn default() -> Pio531 {
        Pio531(0)
    }
}
impl core::fmt::Debug for Pio531 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio531")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio531 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio531 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_4."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio54(pub u32);
impl Pio54 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio54Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio54Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio54Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio54Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio54Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio54Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio54Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio54Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio54Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio54Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio54Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio54Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio54Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio54Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio54Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio54Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio54Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio54Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio54Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio54Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio54Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio54 {
    #[inline(always)]
    fn default() -> Pio54 {
        Pio54(0)
    }
}
impl core::fmt::Debug for Pio54 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio54")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio54 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio54 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_5."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio55(pub u32);
impl Pio55 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio55Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio55Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio55Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio55Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio55Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio55Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio55Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio55Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio55Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio55Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio55Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio55Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio55Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio55Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio55Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio55Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio55Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio55Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio55Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio55Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio55Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio55 {
    #[inline(always)]
    fn default() -> Pio55 {
        Pio55(0)
    }
}
impl core::fmt::Debug for Pio55 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio55")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio55 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio55 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_6."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio56(pub u32);
impl Pio56 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio56Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio56Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio56Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio56Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio56Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio56Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio56Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio56Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio56Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio56Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio56Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio56Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio56Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio56Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio56Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio56Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio56Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio56Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio56Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio56Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio56Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio56 {
    #[inline(always)]
    fn default() -> Pio56 {
        Pio56(0)
    }
}
impl core::fmt::Debug for Pio56 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio56")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio56 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio56 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_7."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio57(pub u32);
impl Pio57 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio57Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio57Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio57Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio57Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio57Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio57Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio57Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio57Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio57Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio57Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio57Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio57Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio57Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio57Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio57Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio57Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio57Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio57Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio57Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio57Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio57Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio57 {
    #[inline(always)]
    fn default() -> Pio57 {
        Pio57(0)
    }
}
impl core::fmt::Debug for Pio57 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio57")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio57 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio57 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_8."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio58(pub u32);
impl Pio58 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio58Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio58Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio58Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio58Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio58Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio58Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio58Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio58Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio58Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio58Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio58Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio58Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio58Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio58Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio58Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio58Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio58Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio58Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio58Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio58Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio58Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio58 {
    #[inline(always)]
    fn default() -> Pio58 {
        Pio58(0)
    }
}
impl core::fmt::Debug for Pio58 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio58")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio58 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio58 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
#[doc = "Digital I/O control for port 5 pins PIO5_9."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio59(pub u32);
impl Pio59 {
    #[doc = "Selects pin function."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Pio59Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Pio59Func::from_bits(val as u8)
    }
    #[doc = "Selects pin function."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Pio59Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Pio59Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Pio59Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Pio59Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Input polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> super::vals::Pio59Invert {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Pio59Invert::from_bits(val as u8)
    }
    #[doc = "Input polarity."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: super::vals::Pio59Invert) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Select Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Pio59Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Pio59Digimode::from_bits(val as u8)
    }
    #[doc = "Select Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Pio59Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Controls input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> super::vals::Pio59Filteroff {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Pio59Filteroff::from_bits(val as u8)
    }
    #[doc = "Controls input glitch filter."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: super::vals::Pio59Filteroff) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
    #[doc = "Driver slew rate."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Pio59Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Pio59Slew::from_bits(val as u8)
    }
    #[doc = "Driver slew rate."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Pio59Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Controls open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Pio59Od {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Pio59Od::from_bits(val as u8)
    }
    #[doc = "Controls open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Pio59Od) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio59 {
    #[inline(always)]
    fn default() -> Pio59 {
        Pio59(0)
    }
}
impl core::fmt::Debug for Pio59 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio59")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio59 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio59 {{ func: {:?}, mode: {:?}, invert: {:?}, digimode: {:?}, filteroff: {:?}, slew: {:?}, od: {:?} }}" , self . func () , self . mode () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
