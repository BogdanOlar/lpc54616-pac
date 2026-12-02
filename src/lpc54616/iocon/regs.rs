#[doc = "Pin configuration. Fields depend on the pin type (UM10912 10.5): D (digital), A (analog: no slew), I (I2C: P0_13, P0_14, P3_23, P3_24; slew and od have other meanings there)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio(pub u32);
impl Pio {
    #[doc = "Pin function (UM10912 tables 256 to 258). All types."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::Func {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::Func::from_bits(val as u8)
    }
    #[doc = "Pin function (UM10912 tables 256 to 258). All types."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::Func) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
    #[doc = "Pull-up/pull-down resistor control. Types D and A."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Pull-up/pull-down resistor control. Types D and A."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Slew rate of the I2C pad: false = I2C mode, true = GPIO mode. Type I only (reserved on types D and A)."]
    #[must_use]
    #[inline(always)]
    pub const fn i2cslew(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Slew rate of the I2C pad: false = I2C mode, true = GPIO mode. Type I only (reserved on types D and A)."]
    #[inline(always)]
    pub const fn set_i2cslew(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Invert the input. All types."]
    #[must_use]
    #[inline(always)]
    pub const fn invert(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Invert the input. All types."]
    #[inline(always)]
    pub const fn set_invert(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Analog or digital mode. Select Analog (and GPIO in func) to use the pin as an ADC input. All types."]
    #[must_use]
    #[inline(always)]
    pub const fn digimode(&self) -> super::vals::Digimode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Digimode::from_bits(val as u8)
    }
    #[doc = "Analog or digital mode. Select Analog (and GPIO in func) to use the pin as an ADC input. All types."]
    #[inline(always)]
    pub const fn set_digimode(&mut self, val: super::vals::Digimode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Disable the input glitch filter (about 10 ns). All types."]
    #[must_use]
    #[inline(always)]
    pub const fn filteroff(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Disable the input glitch filter (about 10 ns). All types."]
    #[inline(always)]
    pub const fn set_filteroff(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Output slew rate. Type D. Reserved on type A.<br><br>**WARNING:** On type I pins this bit is I2CDRIVE, the current sink: Standard = 4 mA (Standard and Fast mode), Fast = 20 mA (Fast mode Plus)."]
    #[must_use]
    #[inline(always)]
    pub const fn slew(&self) -> super::vals::Slew {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Slew::from_bits(val as u8)
    }
    #[doc = "Output slew rate. Type D. Reserved on type A.<br><br>**WARNING:** On type I pins this bit is I2CDRIVE, the current sink: Standard = 4 mA (Standard and Fast mode), Fast = 20 mA (Fast mode Plus)."]
    #[inline(always)]
    pub const fn set_slew(&mut self, val: super::vals::Slew) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
    #[doc = "Simulated open-drain output (high drive disabled). Types D and A.<br><br>**WARNING:** On type I pins this bit is I2CFILTEROFF (UM10912 table 253; I2CFILTER in the SVD and SDK): true disables the 50 ns I2C glitch filter (Standard mode), false enables it (Fast mode and Fast mode Plus)."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Simulated open-drain output (high drive disabled). Types D and A.<br><br>**WARNING:** On type I pins this bit is I2CFILTEROFF (UM10912 table 253; I2CFILTER in the SVD and SDK): true disables the 50 ns I2C glitch filter (Standard mode), false enables it (Fast mode and Fast mode Plus)."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
}
impl Default for Pio {
    #[inline(always)]
    fn default() -> Pio {
        Pio(0)
    }
}
impl core::fmt::Debug for Pio {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("i2cslew", &self.i2cslew())
            .field("invert", &self.invert())
            .field("digimode", &self.digimode())
            .field("filteroff", &self.filteroff())
            .field("slew", &self.slew())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pio {{ func: {:?}, mode: {:?}, i2cslew: {=bool:?}, invert: {=bool:?}, digimode: {:?}, filteroff: {=bool:?}, slew: {:?}, od: {=bool:?} }}" , self . func () , self . mode () , self . i2cslew () , self . invert () , self . digimode () , self . filteroff () , self . slew () , self . od ())
    }
}
