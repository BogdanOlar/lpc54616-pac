#[doc = "ADC clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Adcclkdiv(pub u32);
impl Adcclkdiv {
    #[doc = "Clock divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Adcclkdiv {
    #[inline(always)]
    fn default() -> Adcclkdiv {
        Adcclkdiv(0)
    }
}
impl core::fmt::Debug for Adcclkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Adcclkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Adcclkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Adcclkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reset(),
            self.halt(),
            self.reqflag()
        )
    }
}
#[doc = "ADC clock source select."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Adcclksel(pub u32);
impl Adcclksel {
    #[doc = "ADC clock source selection."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::AdcclkselSel {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::AdcclkselSel::from_bits(val as u8)
    }
    #[doc = "ADC clock source selection."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::AdcclkselSel) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
}
impl Default for Adcclksel {
    #[inline(always)]
    fn default() -> Adcclksel {
        Adcclksel(0)
    }
}
impl core::fmt::Debug for Adcclksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Adcclksel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Adcclksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Adcclksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "AHB Clock control n."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ahbclkctrl0(pub u32);
impl Ahbclkctrl0 {
    #[doc = "Enables the clock for the Boot ROM. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn rom(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the Boot ROM. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_rom(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Enables the clock for SRAM1. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn sram1(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for SRAM1. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_sram1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Enables the clock for SRAM2. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn sram2(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for SRAM2. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_sram2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Enables the clock for SRAM3."]
    #[must_use]
    #[inline(always)]
    pub const fn sram3(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for SRAM3."]
    #[inline(always)]
    pub const fn set_sram3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Enables the clock for the flash controller. 0 = Disable; 1 = Enable. This clock is needed for flash programming, not for flash read."]
    #[must_use]
    #[inline(always)]
    pub const fn flash(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the flash controller. 0 = Disable; 1 = Enable. This clock is needed for flash programming, not for flash read."]
    #[inline(always)]
    pub const fn set_flash(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Enables the clock for the Flash accelerator. 0 = Disable; 1 = Enable. This clock is needed if the flash is being read."]
    #[must_use]
    #[inline(always)]
    pub const fn fmc(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the Flash accelerator. 0 = Disable; 1 = Enable. This clock is needed if the flash is being read."]
    #[inline(always)]
    pub const fn set_fmc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Enables the clock for EEPROM."]
    #[must_use]
    #[inline(always)]
    pub const fn eeprom(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for EEPROM."]
    #[inline(always)]
    pub const fn set_eeprom(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Enables the clock for the SPIFI. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn spifi(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the SPIFI. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_spifi(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Enables the clock for the input muxes. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn inputmux(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the input muxes. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_inputmux(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Enables the clock for the IOCON block. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn iocon(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the IOCON block. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_iocon(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Enables the clock for the GPIO0 port registers. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn gpio0(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the GPIO0 port registers. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_gpio0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Enables the clock for the GPIO1 port registers. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn gpio1(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the GPIO1 port registers. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_gpio1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Enables the clock for the GPIO2 port registers."]
    #[must_use]
    #[inline(always)]
    pub const fn gpio2(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the GPIO2 port registers."]
    #[inline(always)]
    pub const fn set_gpio2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Enables the clock for the GPIO3 port registers."]
    #[must_use]
    #[inline(always)]
    pub const fn gpio3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the GPIO3 port registers."]
    #[inline(always)]
    pub const fn set_gpio3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Enables the clock for the pin interrupt block.0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn pint(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the pin interrupt block.0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_pint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Enables the clock for the grouped pin interrupt block. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn gint(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the grouped pin interrupt block. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_gint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Enables the clock for the DMA controller. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dma(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the DMA controller. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_dma(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Enables the clock for the CRC engine. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn crc(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the CRC engine. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_crc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Enables the clock for the Watchdog Timer. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn wwdt(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the Watchdog Timer. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_wwdt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Enables the bus clock for the RTC. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn rtc(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the bus clock for the RTC. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_rtc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "Enables the clock for the ADC0 register interface."]
    #[must_use]
    #[inline(always)]
    pub const fn adc0(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the ADC0 register interface."]
    #[inline(always)]
    pub const fn set_adc0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
}
impl Default for Ahbclkctrl0 {
    #[inline(always)]
    fn default() -> Ahbclkctrl0 {
        Ahbclkctrl0(0)
    }
}
impl core::fmt::Debug for Ahbclkctrl0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ahbclkctrl0")
            .field("rom", &self.rom())
            .field("sram1", &self.sram1())
            .field("sram2", &self.sram2())
            .field("sram3", &self.sram3())
            .field("flash", &self.flash())
            .field("fmc", &self.fmc())
            .field("eeprom", &self.eeprom())
            .field("spifi", &self.spifi())
            .field("inputmux", &self.inputmux())
            .field("iocon", &self.iocon())
            .field("gpio0", &self.gpio0())
            .field("gpio1", &self.gpio1())
            .field("gpio2", &self.gpio2())
            .field("gpio3", &self.gpio3())
            .field("pint", &self.pint())
            .field("gint", &self.gint())
            .field("dma", &self.dma())
            .field("crc", &self.crc())
            .field("wwdt", &self.wwdt())
            .field("rtc", &self.rtc())
            .field("adc0", &self.adc0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ahbclkctrl0 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ahbclkctrl0 {{ rom: {=bool:?}, sram1: {=bool:?}, sram2: {=bool:?}, sram3: {=bool:?}, flash: {=bool:?}, fmc: {=bool:?}, eeprom: {=bool:?}, spifi: {=bool:?}, inputmux: {=bool:?}, iocon: {=bool:?}, gpio0: {=bool:?}, gpio1: {=bool:?}, gpio2: {=bool:?}, gpio3: {=bool:?}, pint: {=bool:?}, gint: {=bool:?}, dma: {=bool:?}, crc: {=bool:?}, wwdt: {=bool:?}, rtc: {=bool:?}, adc0: {=bool:?} }}" , self . rom () , self . sram1 () , self . sram2 () , self . sram3 () , self . flash () , self . fmc () , self . eeprom () , self . spifi () , self . inputmux () , self . iocon () , self . gpio0 () , self . gpio1 () , self . gpio2 () , self . gpio3 () , self . pint () , self . gint () , self . dma () , self . crc () , self . wwdt () , self . rtc () , self . adc0 ())
    }
}
#[doc = "AHB Clock control n."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ahbclkctrl1(pub u32);
impl Ahbclkctrl1 {
    #[doc = "Enables the clock for the Multi-Rate Timer."]
    #[must_use]
    #[inline(always)]
    pub const fn mrt(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the Multi-Rate Timer."]
    #[inline(always)]
    pub const fn set_mrt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Enables the clock for the Repetitive Interrupt Timer."]
    #[must_use]
    #[inline(always)]
    pub const fn rit(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the Repetitive Interrupt Timer."]
    #[inline(always)]
    pub const fn set_rit(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Enables the clock for SCT0."]
    #[must_use]
    #[inline(always)]
    pub const fn sct0(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for SCT0."]
    #[inline(always)]
    pub const fn set_sct0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Enables the clock for MCAN0."]
    #[must_use]
    #[inline(always)]
    pub const fn mcan0(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for MCAN0."]
    #[inline(always)]
    pub const fn set_mcan0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Enables the clock for MCAN1."]
    #[must_use]
    #[inline(always)]
    pub const fn mcan1(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for MCAN1."]
    #[inline(always)]
    pub const fn set_mcan1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Enables the clock for the Micro-tick Timer. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn utick(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the Micro-tick Timer. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_utick(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Enables the clock for Flexcomm 0. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm0(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for Flexcomm 0. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_flexcomm0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Enables the clock for Flexcomm 1. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm1(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for Flexcomm 1. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_flexcomm1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Enables the clock for Flexcomm 2. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm2(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for Flexcomm 2. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_flexcomm2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Enables the clock for Flexcomm 3. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm3(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for Flexcomm 3. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_flexcomm3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Enables the clock for Flexcomm 4. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm4(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for Flexcomm 4. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_flexcomm4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Enables the clock for Flexcomm 5. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm5(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for Flexcomm 5. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_flexcomm5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Enables the clock for Flexcomm 6. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm6(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for Flexcomm 6. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_flexcomm6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Enables the clock for Flexcomm 7. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm7(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for Flexcomm 7. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_flexcomm7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Enables the clock for the digital microphone interface. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dmic(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the digital microphone interface. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_dmic(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Enables the clock for CTIMER 2. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ctimer2(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for CTIMER 2. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_ctimer2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Enables the clock for the USB0 device interface. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn usb0d(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the USB0 device interface. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_usb0d(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Enables the clock for timer CTIMER0. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ctimer0(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for timer CTIMER0. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_ctimer0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Enables the clock for timer CTIMER1. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ctimer1(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for timer CTIMER1. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_ctimer1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
}
impl Default for Ahbclkctrl1 {
    #[inline(always)]
    fn default() -> Ahbclkctrl1 {
        Ahbclkctrl1(0)
    }
}
impl core::fmt::Debug for Ahbclkctrl1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ahbclkctrl1")
            .field("mrt", &self.mrt())
            .field("rit", &self.rit())
            .field("sct0", &self.sct0())
            .field("mcan0", &self.mcan0())
            .field("mcan1", &self.mcan1())
            .field("utick", &self.utick())
            .field("flexcomm0", &self.flexcomm0())
            .field("flexcomm1", &self.flexcomm1())
            .field("flexcomm2", &self.flexcomm2())
            .field("flexcomm3", &self.flexcomm3())
            .field("flexcomm4", &self.flexcomm4())
            .field("flexcomm5", &self.flexcomm5())
            .field("flexcomm6", &self.flexcomm6())
            .field("flexcomm7", &self.flexcomm7())
            .field("dmic", &self.dmic())
            .field("ctimer2", &self.ctimer2())
            .field("usb0d", &self.usb0d())
            .field("ctimer0", &self.ctimer0())
            .field("ctimer1", &self.ctimer1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ahbclkctrl1 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ahbclkctrl1 {{ mrt: {=bool:?}, rit: {=bool:?}, sct0: {=bool:?}, mcan0: {=bool:?}, mcan1: {=bool:?}, utick: {=bool:?}, flexcomm0: {=bool:?}, flexcomm1: {=bool:?}, flexcomm2: {=bool:?}, flexcomm3: {=bool:?}, flexcomm4: {=bool:?}, flexcomm5: {=bool:?}, flexcomm6: {=bool:?}, flexcomm7: {=bool:?}, dmic: {=bool:?}, ctimer2: {=bool:?}, usb0d: {=bool:?}, ctimer0: {=bool:?}, ctimer1: {=bool:?} }}" , self . mrt () , self . rit () , self . sct0 () , self . mcan0 () , self . mcan1 () , self . utick () , self . flexcomm0 () , self . flexcomm1 () , self . flexcomm2 () , self . flexcomm3 () , self . flexcomm4 () , self . flexcomm5 () , self . flexcomm6 () , self . flexcomm7 () , self . dmic () , self . ctimer2 () , self . usb0d () , self . ctimer0 () , self . ctimer1 ())
    }
}
#[doc = "AHB Clock control n."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ahbclkctrl2(pub u32);
impl Ahbclkctrl2 {
    #[doc = "Enables the clock for the LCD interface."]
    #[must_use]
    #[inline(always)]
    pub const fn lcd(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the LCD interface."]
    #[inline(always)]
    pub const fn set_lcd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Enables the clock for the SDIO interface."]
    #[must_use]
    #[inline(always)]
    pub const fn sdio(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the SDIO interface."]
    #[inline(always)]
    pub const fn set_sdio(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Enables the clock for the USB1 host interface."]
    #[must_use]
    #[inline(always)]
    pub const fn usb1h(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the USB1 host interface."]
    #[inline(always)]
    pub const fn set_usb1h(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Enables the clock for the USB1 device interface."]
    #[must_use]
    #[inline(always)]
    pub const fn usb1d(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the USB1 device interface."]
    #[inline(always)]
    pub const fn set_usb1d(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Enables the clock for the USB1 RAM interface."]
    #[must_use]
    #[inline(always)]
    pub const fn usb1ram(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the USB1 RAM interface."]
    #[inline(always)]
    pub const fn set_usb1ram(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Enables the clock for the EMC interface."]
    #[must_use]
    #[inline(always)]
    pub const fn emc(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the EMC interface."]
    #[inline(always)]
    pub const fn set_emc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Enables the clock for the ethernet interface."]
    #[must_use]
    #[inline(always)]
    pub const fn eth(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the ethernet interface."]
    #[inline(always)]
    pub const fn set_eth(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Enables the clock for the GPIO4 interface."]
    #[must_use]
    #[inline(always)]
    pub const fn gpio4(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the GPIO4 interface."]
    #[inline(always)]
    pub const fn set_gpio4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Enables the clock for the GPIO5 interface."]
    #[must_use]
    #[inline(always)]
    pub const fn gpio5(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the GPIO5 interface."]
    #[inline(always)]
    pub const fn set_gpio5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Enables the clock for the AES interface."]
    #[must_use]
    #[inline(always)]
    pub const fn aes(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the AES interface."]
    #[inline(always)]
    pub const fn set_aes(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Enables the clock for the OTP interface."]
    #[must_use]
    #[inline(always)]
    pub const fn otp(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the OTP interface."]
    #[inline(always)]
    pub const fn set_otp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Enables the clock for the RNG interface."]
    #[must_use]
    #[inline(always)]
    pub const fn rng(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the RNG interface."]
    #[inline(always)]
    pub const fn set_rng(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Enables the clock for the Flexcomm8 interface."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm8(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the Flexcomm8 interface."]
    #[inline(always)]
    pub const fn set_flexcomm8(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Enables the clock for the Flexcomm9 interface."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm9(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the Flexcomm9 interface."]
    #[inline(always)]
    pub const fn set_flexcomm9(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Enables the clock for the USB host master interface."]
    #[must_use]
    #[inline(always)]
    pub const fn usb0hmr(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the USB host master interface."]
    #[inline(always)]
    pub const fn set_usb0hmr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Enables the clock for the USB host slave interface."]
    #[must_use]
    #[inline(always)]
    pub const fn usb0hsl(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the USB host slave interface."]
    #[inline(always)]
    pub const fn set_usb0hsl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Enables the clock for the SHA interface."]
    #[must_use]
    #[inline(always)]
    pub const fn sha0(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the SHA interface."]
    #[inline(always)]
    pub const fn set_sha0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Enables the clock for the Smart card0 interface."]
    #[must_use]
    #[inline(always)]
    pub const fn sc0(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the Smart card0 interface."]
    #[inline(always)]
    pub const fn set_sc0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Enables the clock for the Smart card1 interface."]
    #[must_use]
    #[inline(always)]
    pub const fn sc1(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the clock for the Smart card1 interface."]
    #[inline(always)]
    pub const fn set_sc1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
}
impl Default for Ahbclkctrl2 {
    #[inline(always)]
    fn default() -> Ahbclkctrl2 {
        Ahbclkctrl2(0)
    }
}
impl core::fmt::Debug for Ahbclkctrl2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ahbclkctrl2")
            .field("lcd", &self.lcd())
            .field("sdio", &self.sdio())
            .field("usb1h", &self.usb1h())
            .field("usb1d", &self.usb1d())
            .field("usb1ram", &self.usb1ram())
            .field("emc", &self.emc())
            .field("eth", &self.eth())
            .field("gpio4", &self.gpio4())
            .field("gpio5", &self.gpio5())
            .field("aes", &self.aes())
            .field("otp", &self.otp())
            .field("rng", &self.rng())
            .field("flexcomm8", &self.flexcomm8())
            .field("flexcomm9", &self.flexcomm9())
            .field("usb0hmr", &self.usb0hmr())
            .field("usb0hsl", &self.usb0hsl())
            .field("sha0", &self.sha0())
            .field("sc0", &self.sc0())
            .field("sc1", &self.sc1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ahbclkctrl2 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ahbclkctrl2 {{ lcd: {=bool:?}, sdio: {=bool:?}, usb1h: {=bool:?}, usb1d: {=bool:?}, usb1ram: {=bool:?}, emc: {=bool:?}, eth: {=bool:?}, gpio4: {=bool:?}, gpio5: {=bool:?}, aes: {=bool:?}, otp: {=bool:?}, rng: {=bool:?}, flexcomm8: {=bool:?}, flexcomm9: {=bool:?}, usb0hmr: {=bool:?}, usb0hsl: {=bool:?}, sha0: {=bool:?}, sc0: {=bool:?}, sc1: {=bool:?} }}" , self . lcd () , self . sdio () , self . usb1h () , self . usb1d () , self . usb1ram () , self . emc () , self . eth () , self . gpio4 () , self . gpio5 () , self . aes () , self . otp () , self . rng () , self . flexcomm8 () , self . flexcomm9 () , self . usb0hmr () , self . usb0hsl () , self . sha0 () , self . sc0 () , self . sc1 ())
    }
}
#[doc = "AHB clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ahbclkdiv(pub u32);
impl Ahbclkdiv {
    #[doc = "Clock divider value. 0: Divide by 1 up to 255: Divide by 256."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value. 0: Divide by 1 up to 255: Divide by 256."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Ahbclkdiv {
    #[inline(always)]
    fn default() -> Ahbclkdiv {
        Ahbclkdiv(0)
    }
}
impl core::fmt::Debug for Ahbclkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ahbclkdiv")
            .field("div", &self.div())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ahbclkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ahbclkdiv {{ div: {=u8:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reqflag()
        )
    }
}
#[doc = "AHB multilayer matrix priority control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ahbmatprio(pub u32);
impl Ahbmatprio {
    #[doc = "I-Code bus priority."]
    #[must_use]
    #[inline(always)]
    pub const fn pri_icode(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x03;
        val as u8
    }
    #[doc = "I-Code bus priority."]
    #[inline(always)]
    pub const fn set_pri_icode(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
    }
    #[doc = "D-Code bus priority."]
    #[must_use]
    #[inline(always)]
    pub const fn pri_dcode(&self) -> u8 {
        let val = (self.0 >> 2usize) & 0x03;
        val as u8
    }
    #[doc = "D-Code bus priority."]
    #[inline(always)]
    pub const fn set_pri_dcode(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val as u32) & 0x03) << 2usize);
    }
    #[doc = "System bus priority."]
    #[must_use]
    #[inline(always)]
    pub const fn pri_sys(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x03;
        val as u8
    }
    #[doc = "System bus priority."]
    #[inline(always)]
    pub const fn set_pri_sys(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val as u32) & 0x03) << 4usize);
    }
    #[doc = "DMA controller priority."]
    #[must_use]
    #[inline(always)]
    pub const fn pri_dma(&self) -> u8 {
        let val = (self.0 >> 6usize) & 0x0f;
        val as u8
    }
    #[doc = "DMA controller priority."]
    #[inline(always)]
    pub const fn set_pri_dma(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 6usize)) | (((val as u32) & 0x0f) << 6usize);
    }
    #[doc = "Ethernet DMA priority."]
    #[must_use]
    #[inline(always)]
    pub const fn pri_eth(&self) -> u8 {
        let val = (self.0 >> 10usize) & 0x03;
        val as u8
    }
    #[doc = "Ethernet DMA priority."]
    #[inline(always)]
    pub const fn set_pri_eth(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 10usize)) | (((val as u32) & 0x03) << 10usize);
    }
    #[doc = "LCD DMA priority."]
    #[must_use]
    #[inline(always)]
    pub const fn pri_lcd(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x03;
        val as u8
    }
    #[doc = "LCD DMA priority."]
    #[inline(always)]
    pub const fn set_pri_lcd(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 12usize)) | (((val as u32) & 0x03) << 12usize);
    }
    #[doc = "USB0 DMA priority."]
    #[must_use]
    #[inline(always)]
    pub const fn pri_usb0(&self) -> u8 {
        let val = (self.0 >> 14usize) & 0x03;
        val as u8
    }
    #[doc = "USB0 DMA priority."]
    #[inline(always)]
    pub const fn set_pri_usb0(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 14usize)) | (((val as u32) & 0x03) << 14usize);
    }
    #[doc = "USB1 DMA priority."]
    #[must_use]
    #[inline(always)]
    pub const fn pri_usb1(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x03;
        val as u8
    }
    #[doc = "USB1 DMA priority."]
    #[inline(always)]
    pub const fn set_pri_usb1(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 16usize)) | (((val as u32) & 0x03) << 16usize);
    }
    #[doc = "SDIO priority."]
    #[must_use]
    #[inline(always)]
    pub const fn pri_sdio(&self) -> u8 {
        let val = (self.0 >> 18usize) & 0x03;
        val as u8
    }
    #[doc = "SDIO priority."]
    #[inline(always)]
    pub const fn set_pri_sdio(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 18usize)) | (((val as u32) & 0x03) << 18usize);
    }
    #[doc = "MCAN1 priority."]
    #[must_use]
    #[inline(always)]
    pub const fn pri_mcan1(&self) -> u8 {
        let val = (self.0 >> 20usize) & 0x03;
        val as u8
    }
    #[doc = "MCAN1 priority."]
    #[inline(always)]
    pub const fn set_pri_mcan1(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
    }
    #[doc = "MCAN2 priority."]
    #[must_use]
    #[inline(always)]
    pub const fn pri_mcan2(&self) -> u8 {
        let val = (self.0 >> 22usize) & 0x03;
        val as u8
    }
    #[doc = "MCAN2 priority."]
    #[inline(always)]
    pub const fn set_pri_mcan2(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 22usize)) | (((val as u32) & 0x03) << 22usize);
    }
    #[doc = "SHA priority."]
    #[must_use]
    #[inline(always)]
    pub const fn pri_sha(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0x03;
        val as u8
    }
    #[doc = "SHA priority."]
    #[inline(always)]
    pub const fn set_pri_sha(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 24usize)) | (((val as u32) & 0x03) << 24usize);
    }
}
impl Default for Ahbmatprio {
    #[inline(always)]
    fn default() -> Ahbmatprio {
        Ahbmatprio(0)
    }
}
impl core::fmt::Debug for Ahbmatprio {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ahbmatprio")
            .field("pri_icode", &self.pri_icode())
            .field("pri_dcode", &self.pri_dcode())
            .field("pri_sys", &self.pri_sys())
            .field("pri_dma", &self.pri_dma())
            .field("pri_eth", &self.pri_eth())
            .field("pri_lcd", &self.pri_lcd())
            .field("pri_usb0", &self.pri_usb0())
            .field("pri_usb1", &self.pri_usb1())
            .field("pri_sdio", &self.pri_sdio())
            .field("pri_mcan1", &self.pri_mcan1())
            .field("pri_mcan2", &self.pri_mcan2())
            .field("pri_sha", &self.pri_sha())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ahbmatprio {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ahbmatprio {{ pri_icode: {=u8:?}, pri_dcode: {=u8:?}, pri_sys: {=u8:?}, pri_dma: {=u8:?}, pri_eth: {=u8:?}, pri_lcd: {=u8:?}, pri_usb0: {=u8:?}, pri_usb1: {=u8:?}, pri_sdio: {=u8:?}, pri_mcan1: {=u8:?}, pri_mcan2: {=u8:?}, pri_sha: {=u8:?} }}" , self . pri_icode () , self . pri_dcode () , self . pri_sys () , self . pri_dma () , self . pri_eth () , self . pri_lcd () , self . pri_usb0 () , self . pri_usb1 () , self . pri_sdio () , self . pri_mcan1 () , self . pri_mcan2 () , self . pri_sha ())
    }
}
#[doc = "ARM Trace clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Armtraceclkdiv(pub u32);
impl Armtraceclkdiv {
    #[doc = "Clock divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Armtraceclkdiv {
    #[inline(always)]
    fn default() -> Armtraceclkdiv {
        Armtraceclkdiv(0)
    }
}
impl core::fmt::Debug for Armtraceclkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Armtraceclkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Armtraceclkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Armtraceclkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}" , self . div () , self . reset () , self . halt () , self . reqflag ())
    }
}
#[doc = "Asynchronous APB Control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Asyncapbctrl(pub u32);
impl Asyncapbctrl {
    #[doc = "Enables the asynchronous APB bridge and subsystem."]
    #[must_use]
    #[inline(always)]
    pub const fn enable(&self) -> super::vals::Enable {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::Enable::from_bits(val as u8)
    }
    #[doc = "Enables the asynchronous APB bridge and subsystem."]
    #[inline(always)]
    pub const fn set_enable(&mut self, val: super::vals::Enable) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
}
impl Default for Asyncapbctrl {
    #[inline(always)]
    fn default() -> Asyncapbctrl {
        Asyncapbctrl(0)
    }
}
impl core::fmt::Debug for Asyncapbctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Asyncapbctrl")
            .field("enable", &self.enable())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Asyncapbctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Asyncapbctrl {{ enable: {:?} }}", self.enable())
    }
}
#[doc = "Audio PLL clock source select."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Audpllclksel(pub u32);
impl Audpllclksel {
    #[doc = "Audio PLL clock source selection."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::AudpllclkselSel {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::AudpllclkselSel::from_bits(val as u8)
    }
    #[doc = "Audio PLL clock source selection."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::AudpllclkselSel) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
}
impl Default for Audpllclksel {
    #[inline(always)]
    fn default() -> Audpllclksel {
        Audpllclksel(0)
    }
}
impl core::fmt::Debug for Audpllclksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Audpllclksel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Audpllclksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Audpllclksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "Audio PLL control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Audpllctrl(pub u32);
impl Audpllctrl {
    #[doc = "Bandwidth select R value."]
    #[must_use]
    #[inline(always)]
    pub const fn selr(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Bandwidth select R value."]
    #[inline(always)]
    pub const fn set_selr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Bandwidth select I value."]
    #[must_use]
    #[inline(always)]
    pub const fn seli(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x3f;
        val as u8
    }
    #[doc = "Bandwidth select I value."]
    #[inline(always)]
    pub const fn set_seli(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 4usize)) | (((val as u32) & 0x3f) << 4usize);
    }
    #[doc = "."]
    #[must_use]
    #[inline(always)]
    pub const fn selp(&self) -> u8 {
        let val = (self.0 >> 10usize) & 0x1f;
        val as u8
    }
    #[doc = "."]
    #[inline(always)]
    pub const fn set_selp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 10usize)) | (((val as u32) & 0x1f) << 10usize);
    }
    #[doc = "PLL bypass control."]
    #[must_use]
    #[inline(always)]
    pub const fn bypass(&self) -> super::vals::AudpllctrlBypass {
        let val = (self.0 >> 15usize) & 0x01;
        super::vals::AudpllctrlBypass::from_bits(val as u8)
    }
    #[doc = "PLL bypass control."]
    #[inline(always)]
    pub const fn set_bypass(&mut self, val: super::vals::AudpllctrlBypass) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val.to_bits() as u32) & 0x01) << 15usize);
    }
    #[doc = "Disable upper frequency limiter."]
    #[must_use]
    #[inline(always)]
    pub const fn uplimoff(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Disable upper frequency limiter."]
    #[inline(always)]
    pub const fn set_uplimoff(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "PLL direct input enable."]
    #[must_use]
    #[inline(always)]
    pub const fn directi(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "PLL direct input enable."]
    #[inline(always)]
    pub const fn set_directi(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "PLL direct output enable."]
    #[must_use]
    #[inline(always)]
    pub const fn directo(&self) -> super::vals::AudpllctrlDirecto {
        let val = (self.0 >> 20usize) & 0x01;
        super::vals::AudpllctrlDirecto::from_bits(val as u8)
    }
    #[doc = "PLL direct output enable."]
    #[inline(always)]
    pub const fn set_directo(&mut self, val: super::vals::AudpllctrlDirecto) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val.to_bits() as u32) & 0x01) << 20usize);
    }
}
impl Default for Audpllctrl {
    #[inline(always)]
    fn default() -> Audpllctrl {
        Audpllctrl(0)
    }
}
impl core::fmt::Debug for Audpllctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Audpllctrl")
            .field("selr", &self.selr())
            .field("seli", &self.seli())
            .field("selp", &self.selp())
            .field("bypass", &self.bypass())
            .field("uplimoff", &self.uplimoff())
            .field("directi", &self.directi())
            .field("directo", &self.directo())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Audpllctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Audpllctrl {{ selr: {=u8:?}, seli: {=u8:?}, selp: {=u8:?}, bypass: {:?}, uplimoff: {=bool:?}, directi: {=bool:?}, directo: {:?} }}" , self . selr () , self . seli () , self . selp () , self . bypass () , self . uplimoff () , self . directi () , self . directo ())
    }
}
#[doc = "Audio PLL fractional divider control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Audpllfrac(pub u32);
impl Audpllfrac {
    #[doc = "PLL fractional divider control word."]
    #[must_use]
    #[inline(always)]
    pub const fn ctrl(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x003f_ffff;
        val as u32
    }
    #[doc = "PLL fractional divider control word."]
    #[inline(always)]
    pub const fn set_ctrl(&mut self, val: u32) {
        self.0 = (self.0 & !(0x003f_ffff << 0usize)) | (((val as u32) & 0x003f_ffff) << 0usize);
    }
    #[doc = "Writing 1 to REQ signal loads CTRL value into fractional wrapper modulator."]
    #[must_use]
    #[inline(always)]
    pub const fn req(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Writing 1 to REQ signal loads CTRL value into fractional wrapper modulator."]
    #[inline(always)]
    pub const fn set_req(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Select fractional divider."]
    #[must_use]
    #[inline(always)]
    pub const fn sel_ext(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "Select fractional divider."]
    #[inline(always)]
    pub const fn set_sel_ext(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
}
impl Default for Audpllfrac {
    #[inline(always)]
    fn default() -> Audpllfrac {
        Audpllfrac(0)
    }
}
impl core::fmt::Debug for Audpllfrac {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Audpllfrac")
            .field("ctrl", &self.ctrl())
            .field("req", &self.req())
            .field("sel_ext", &self.sel_ext())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Audpllfrac {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Audpllfrac {{ ctrl: {=u32:?}, req: {=bool:?}, sel_ext: {=bool:?} }}",
            self.ctrl(),
            self.req(),
            self.sel_ext()
        )
    }
}
#[doc = "Audio PLL M divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Audpllmdec(pub u32);
impl Audpllmdec {
    #[doc = "Decoded M-divider coefficient value."]
    #[must_use]
    #[inline(always)]
    pub const fn mdec(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x0001_ffff;
        val as u32
    }
    #[doc = "Decoded M-divider coefficient value."]
    #[inline(always)]
    pub const fn set_mdec(&mut self, val: u32) {
        self.0 = (self.0 & !(0x0001_ffff << 0usize)) | (((val as u32) & 0x0001_ffff) << 0usize);
    }
    #[doc = "MDEC reload request."]
    #[must_use]
    #[inline(always)]
    pub const fn mreq(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "MDEC reload request."]
    #[inline(always)]
    pub const fn set_mreq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
}
impl Default for Audpllmdec {
    #[inline(always)]
    fn default() -> Audpllmdec {
        Audpllmdec(0)
    }
}
impl core::fmt::Debug for Audpllmdec {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Audpllmdec")
            .field("mdec", &self.mdec())
            .field("mreq", &self.mreq())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Audpllmdec {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Audpllmdec {{ mdec: {=u32:?}, mreq: {=bool:?} }}",
            self.mdec(),
            self.mreq()
        )
    }
}
#[doc = "Audio PLL N divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Audpllndec(pub u32);
impl Audpllndec {
    #[doc = "Decoded N-divider coefficient value."]
    #[must_use]
    #[inline(always)]
    pub const fn ndec(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x03ff;
        val as u16
    }
    #[doc = "Decoded N-divider coefficient value."]
    #[inline(always)]
    pub const fn set_ndec(&mut self, val: u16) {
        self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
    }
    #[doc = "NDEC reload request."]
    #[must_use]
    #[inline(always)]
    pub const fn nreq(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "NDEC reload request."]
    #[inline(always)]
    pub const fn set_nreq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
}
impl Default for Audpllndec {
    #[inline(always)]
    fn default() -> Audpllndec {
        Audpllndec(0)
    }
}
impl core::fmt::Debug for Audpllndec {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Audpllndec")
            .field("ndec", &self.ndec())
            .field("nreq", &self.nreq())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Audpllndec {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Audpllndec {{ ndec: {=u16:?}, nreq: {=bool:?} }}",
            self.ndec(),
            self.nreq()
        )
    }
}
#[doc = "Audio PLL P divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Audpllpdec(pub u32);
impl Audpllpdec {
    #[doc = "Decoded P-divider coefficient value."]
    #[must_use]
    #[inline(always)]
    pub const fn pdec(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x7f;
        val as u8
    }
    #[doc = "Decoded P-divider coefficient value."]
    #[inline(always)]
    pub const fn set_pdec(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
    }
    #[doc = "PDEC reload request."]
    #[must_use]
    #[inline(always)]
    pub const fn preq(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "PDEC reload request."]
    #[inline(always)]
    pub const fn set_preq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Audpllpdec {
    #[inline(always)]
    fn default() -> Audpllpdec {
        Audpllpdec(0)
    }
}
impl core::fmt::Debug for Audpllpdec {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Audpllpdec")
            .field("pdec", &self.pdec())
            .field("preq", &self.preq())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Audpllpdec {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Audpllpdec {{ pdec: {=u8:?}, preq: {=bool:?} }}",
            self.pdec(),
            self.preq()
        )
    }
}
#[doc = "Audio PLL status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Audpllstat(pub u32);
impl Audpllstat {
    #[doc = "PLL lock indicator."]
    #[must_use]
    #[inline(always)]
    pub const fn lock(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "PLL lock indicator."]
    #[inline(always)]
    pub const fn set_lock(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
}
impl Default for Audpllstat {
    #[inline(always)]
    fn default() -> Audpllstat {
        Audpllstat(0)
    }
}
impl core::fmt::Debug for Audpllstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Audpllstat")
            .field("lock", &self.lock())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Audpllstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Audpllstat {{ lock: {=bool:?} }}", self.lock())
    }
}
#[doc = "Auto Clock-Gate Override Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Autocgor(pub u32);
impl Autocgor {
    #[doc = "When 1, automatic clock gating for RAMX and RAM0 are turned off."]
    #[must_use]
    #[inline(always)]
    pub const fn ram0x(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "When 1, automatic clock gating for RAMX and RAM0 are turned off."]
    #[inline(always)]
    pub const fn set_ram0x(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "When 1, automatic clock gating for RAM1 are turned off."]
    #[must_use]
    #[inline(always)]
    pub const fn ram1(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "When 1, automatic clock gating for RAM1 are turned off."]
    #[inline(always)]
    pub const fn set_ram1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "When 1, automatic clock gating for RAM1 are turned off."]
    #[must_use]
    #[inline(always)]
    pub const fn ram2(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "When 1, automatic clock gating for RAM1 are turned off."]
    #[inline(always)]
    pub const fn set_ram2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "When 1, automatic clock gating for RAM1 are turned off."]
    #[must_use]
    #[inline(always)]
    pub const fn ram3(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "When 1, automatic clock gating for RAM1 are turned off."]
    #[inline(always)]
    pub const fn set_ram3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
}
impl Default for Autocgor {
    #[inline(always)]
    fn default() -> Autocgor {
        Autocgor(0)
    }
}
impl core::fmt::Debug for Autocgor {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Autocgor")
            .field("ram0x", &self.ram0x())
            .field("ram1", &self.ram1())
            .field("ram2", &self.ram2())
            .field("ram3", &self.ram3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Autocgor {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Autocgor {{ ram0x: {=bool:?}, ram1: {=bool:?}, ram2: {=bool:?}, ram3: {=bool:?} }}",
            self.ram0x(),
            self.ram1(),
            self.ram2(),
            self.ram3()
        )
    }
}
#[doc = "Brown-Out Detect control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Bodctrl(pub u32);
impl Bodctrl {
    #[doc = "BOD reset level."]
    #[must_use]
    #[inline(always)]
    pub const fn bodrstlev(&self) -> super::vals::Bodrstlev {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Bodrstlev::from_bits(val as u8)
    }
    #[doc = "BOD reset level."]
    #[inline(always)]
    pub const fn set_bodrstlev(&mut self, val: super::vals::Bodrstlev) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "BOD reset enable."]
    #[must_use]
    #[inline(always)]
    pub const fn bodrstena(&self) -> super::vals::Bodrstena {
        let val = (self.0 >> 2usize) & 0x01;
        super::vals::Bodrstena::from_bits(val as u8)
    }
    #[doc = "BOD reset enable."]
    #[inline(always)]
    pub const fn set_bodrstena(&mut self, val: super::vals::Bodrstena) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
    }
    #[doc = "BOD interrupt level."]
    #[must_use]
    #[inline(always)]
    pub const fn bodintlev(&self) -> super::vals::Bodintlev {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Bodintlev::from_bits(val as u8)
    }
    #[doc = "BOD interrupt level."]
    #[inline(always)]
    pub const fn set_bodintlev(&mut self, val: super::vals::Bodintlev) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "BOD interrupt enable."]
    #[must_use]
    #[inline(always)]
    pub const fn bodintena(&self) -> super::vals::Bodintena {
        let val = (self.0 >> 5usize) & 0x01;
        super::vals::Bodintena::from_bits(val as u8)
    }
    #[doc = "BOD interrupt enable."]
    #[inline(always)]
    pub const fn set_bodintena(&mut self, val: super::vals::Bodintena) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val.to_bits() as u32) & 0x01) << 5usize);
    }
    #[doc = "BOD reset status. When 1, a BOD reset has occurred. Cleared by writing 1 to this bit."]
    #[must_use]
    #[inline(always)]
    pub const fn bodrststat(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "BOD reset status. When 1, a BOD reset has occurred. Cleared by writing 1 to this bit."]
    #[inline(always)]
    pub const fn set_bodrststat(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "BOD interrupt status. When 1, a BOD interrupt has occurred. Cleared by writing 1 to this bit."]
    #[must_use]
    #[inline(always)]
    pub const fn bodintstat(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "BOD interrupt status. When 1, a BOD interrupt has occurred. Cleared by writing 1 to this bit."]
    #[inline(always)]
    pub const fn set_bodintstat(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Bodctrl {
    #[inline(always)]
    fn default() -> Bodctrl {
        Bodctrl(0)
    }
}
impl core::fmt::Debug for Bodctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Bodctrl")
            .field("bodrstlev", &self.bodrstlev())
            .field("bodrstena", &self.bodrstena())
            .field("bodintlev", &self.bodintlev())
            .field("bodintena", &self.bodintena())
            .field("bodrststat", &self.bodrststat())
            .field("bodintstat", &self.bodintstat())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Bodctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Bodctrl {{ bodrstlev: {:?}, bodrstena: {:?}, bodintlev: {:?}, bodintena: {:?}, bodrststat: {=bool:?}, bodintstat: {=bool:?} }}" , self . bodrstlev () , self . bodrstena () , self . bodintlev () , self . bodintena () , self . bodrststat () , self . bodintstat ())
    }
}
#[doc = "MCAN0 clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Can0clkdiv(pub u32);
impl Can0clkdiv {
    #[doc = "Clock divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Can0clkdiv {
    #[inline(always)]
    fn default() -> Can0clkdiv {
        Can0clkdiv(0)
    }
}
impl core::fmt::Debug for Can0clkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Can0clkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Can0clkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Can0clkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reset(),
            self.halt(),
            self.reqflag()
        )
    }
}
#[doc = "MCAN1 clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Can1clkdiv(pub u32);
impl Can1clkdiv {
    #[doc = "Clock divider value. 0: Divide by 1 up to 255: Divide by 256."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value. 0: Divide by 1 up to 255: Divide by 256."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter. Can be used to make sure a new divider value is used right away rather than completing the previous count."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter. Can be used to make sure a new divider value is used right away rather than completing the previous count."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Can1clkdiv {
    #[inline(always)]
    fn default() -> Can1clkdiv {
        Can1clkdiv(0)
    }
}
impl core::fmt::Debug for Can1clkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Can1clkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Can1clkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Can1clkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reset(),
            self.halt(),
            self.reqflag()
        )
    }
}
#[doc = "CLKOUT clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clkoutdiv(pub u32);
impl Clkoutdiv {
    #[doc = "Clock divider value. 0: Divide by 1 up to 255: Divide by 256."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value. 0: Divide by 1 up to 255: Divide by 256."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter. Can be used to make sure a new divider value is used right away rather than completing the previous count."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter. Can be used to make sure a new divider value is used right away rather than completing the previous count."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter. The intent is to allow the divider clock source to be changed without the risk of a glitch at the output."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter. The intent is to allow the divider clock source to be changed without the risk of a glitch at the output."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Clkoutdiv {
    #[inline(always)]
    fn default() -> Clkoutdiv {
        Clkoutdiv(0)
    }
}
impl core::fmt::Debug for Clkoutdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clkoutdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clkoutdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Clkoutdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reset(),
            self.halt(),
            self.reqflag()
        )
    }
}
#[doc = "CLKOUT clock source select A."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clkoutsela(pub u32);
impl Clkoutsela {
    #[doc = "CLKOUT clock source selection."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::ClkoutselaSel {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::ClkoutselaSel::from_bits(val as u8)
    }
    #[doc = "CLKOUT clock source selection."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::ClkoutselaSel) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
}
impl Default for Clkoutsela {
    #[inline(always)]
    fn default() -> Clkoutsela {
        Clkoutsela(0)
    }
}
impl core::fmt::Debug for Clkoutsela {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clkoutsela")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clkoutsela {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clkoutsela {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "DMIC clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dmicclkdiv(pub u32);
impl Dmicclkdiv {
    #[doc = "Clock divider value. 0: Divide by 1 up to 255: Divide by 256."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value. 0: Divide by 1 up to 255: Divide by 256."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter. Can be used to make sure a new divider value is used right away rather than completing the previous count."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter. Can be used to make sure a new divider value is used right away rather than completing the previous count."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter. The intent is to allow the divider clock source to be changed without the risk of a glitch at the output."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter. The intent is to allow the divider clock source to be changed without the risk of a glitch at the output."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Dmicclkdiv {
    #[inline(always)]
    fn default() -> Dmicclkdiv {
        Dmicclkdiv(0)
    }
}
impl core::fmt::Debug for Dmicclkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dmicclkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dmicclkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Dmicclkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reset(),
            self.halt(),
            self.reqflag()
        )
    }
}
#[doc = "Digital microphone (DMIC) subsystem clock select."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dmicclksel(pub u32);
impl Dmicclksel {
    #[doc = "DMIC (audio subsystem) clock source select."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::DmicclkselSel {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::DmicclkselSel::from_bits(val as u8)
    }
    #[doc = "DMIC (audio subsystem) clock source select."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::DmicclkselSel) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
}
impl Default for Dmicclksel {
    #[inline(always)]
    fn default() -> Dmicclksel {
        Dmicclksel(0)
    }
}
impl core::fmt::Debug for Dmicclksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dmicclksel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dmicclksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dmicclksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "EMC clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Emcclkdiv(pub u32);
impl Emcclkdiv {
    #[doc = "Clock divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Emcclkdiv {
    #[inline(always)]
    fn default() -> Emcclkdiv {
        Emcclkdiv(0)
    }
}
impl core::fmt::Debug for Emcclkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Emcclkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Emcclkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Emcclkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reset(),
            self.halt(),
            self.reqflag()
        )
    }
}
#[doc = "EMC delay chain calibration control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Emcdlycal(pub u32);
impl Emcdlycal {
    #[doc = "Returns the count of the approximately 50 MHz ring oscillator that occur during 32 clocks of the FRO 12 MHz."]
    #[must_use]
    #[inline(always)]
    pub const fn calvalue(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Returns the count of the approximately 50 MHz ring oscillator that occur during 32 clocks of the FRO 12 MHz."]
    #[inline(always)]
    pub const fn set_calvalue(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Start control bit for the EMC calibration counter."]
    #[must_use]
    #[inline(always)]
    pub const fn start(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Start control bit for the EMC calibration counter."]
    #[inline(always)]
    pub const fn set_start(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Measurement completion flag."]
    #[must_use]
    #[inline(always)]
    pub const fn done(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Measurement completion flag."]
    #[inline(always)]
    pub const fn set_done(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
}
impl Default for Emcdlycal {
    #[inline(always)]
    fn default() -> Emcdlycal {
        Emcdlycal(0)
    }
}
impl core::fmt::Debug for Emcdlycal {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Emcdlycal")
            .field("calvalue", &self.calvalue())
            .field("start", &self.start())
            .field("done", &self.done())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Emcdlycal {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Emcdlycal {{ calvalue: {=u8:?}, start: {=bool:?}, done: {=bool:?} }}",
            self.calvalue(),
            self.start(),
            self.done()
        )
    }
}
#[doc = "EMC clock delay control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Emcdlyctrl(pub u32);
impl Emcdlyctrl {
    #[doc = "Programmable delay value for EMC outputs in command delayed mode."]
    #[must_use]
    #[inline(always)]
    pub const fn cmd_delay(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Programmable delay value for EMC outputs in command delayed mode."]
    #[inline(always)]
    pub const fn set_cmd_delay(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
    #[doc = "Programmable delay value for the feedback clock that controls input data sampling."]
    #[must_use]
    #[inline(always)]
    pub const fn fbclk_delay(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x1f;
        val as u8
    }
    #[doc = "Programmable delay value for the feedback clock that controls input data sampling."]
    #[inline(always)]
    pub const fn set_fbclk_delay(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 8usize)) | (((val as u32) & 0x1f) << 8usize);
    }
}
impl Default for Emcdlyctrl {
    #[inline(always)]
    fn default() -> Emcdlyctrl {
        Emcdlyctrl(0)
    }
}
impl core::fmt::Debug for Emcdlyctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Emcdlyctrl")
            .field("cmd_delay", &self.cmd_delay())
            .field("fbclk_delay", &self.fbclk_delay())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Emcdlyctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Emcdlyctrl {{ cmd_delay: {=u8:?}, fbclk_delay: {=u8:?} }}",
            self.cmd_delay(),
            self.fbclk_delay()
        )
    }
}
#[doc = "EMC system control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Emcsysctrl(pub u32);
impl Emcsysctrl {
    #[doc = "EMC Shift Control."]
    #[must_use]
    #[inline(always)]
    pub const fn emcsc(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "EMC Shift Control."]
    #[inline(always)]
    pub const fn set_emcsc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "EMC Reset Disable."]
    #[must_use]
    #[inline(always)]
    pub const fn emcrd(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "EMC Reset Disable."]
    #[inline(always)]
    pub const fn set_emcrd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "External Memory Controller burst control."]
    #[must_use]
    #[inline(always)]
    pub const fn emcbc(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "External Memory Controller burst control."]
    #[inline(always)]
    pub const fn set_emcbc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "External Memory Controller clock select."]
    #[must_use]
    #[inline(always)]
    pub const fn emcfbclkinsel(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "External Memory Controller clock select."]
    #[inline(always)]
    pub const fn set_emcfbclkinsel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
}
impl Default for Emcsysctrl {
    #[inline(always)]
    fn default() -> Emcsysctrl {
        Emcsysctrl(0)
    }
}
impl core::fmt::Debug for Emcsysctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Emcsysctrl")
            .field("emcsc", &self.emcsc())
            .field("emcrd", &self.emcrd())
            .field("emcbc", &self.emcbc())
            .field("emcfbclkinsel", &self.emcfbclkinsel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Emcsysctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Emcsysctrl {{ emcsc: {=bool:?}, emcrd: {=bool:?}, emcbc: {=bool:?}, emcfbclkinsel: {=bool:?} }}" , self . emcsc () , self . emcrd () , self . emcbc () , self . emcfbclkinsel ())
    }
}
#[doc = "Ethernet PHY Selection."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ethphysel(pub u32);
impl Ethphysel {
    #[doc = "PHY interface select."]
    #[must_use]
    #[inline(always)]
    pub const fn phy_sel(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "PHY interface select."]
    #[inline(always)]
    pub const fn set_phy_sel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Ethphysel {
    #[inline(always)]
    fn default() -> Ethphysel {
        Ethphysel(0)
    }
}
impl core::fmt::Debug for Ethphysel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ethphysel")
            .field("phy_sel", &self.phy_sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ethphysel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ethphysel {{ phy_sel: {=bool:?} }}", self.phy_sel())
    }
}
#[doc = "Ethernet SBD flow control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ethsbdctrl(pub u32);
impl Ethsbdctrl {
    #[doc = "Sideband Flow Control."]
    #[must_use]
    #[inline(always)]
    pub const fn sbd_ctrl(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x03;
        val as u8
    }
    #[doc = "Sideband Flow Control."]
    #[inline(always)]
    pub const fn set_sbd_ctrl(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
    }
}
impl Default for Ethsbdctrl {
    #[inline(always)]
    fn default() -> Ethsbdctrl {
        Ethsbdctrl(0)
    }
}
impl core::fmt::Debug for Ethsbdctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ethsbdctrl")
            .field("sbd_ctrl", &self.sbd_ctrl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ethsbdctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ethsbdctrl {{ sbd_ctrl: {=u8:?} }}", self.sbd_ctrl())
    }
}
#[doc = "Flexcomm 0 clock source select."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fclksel(pub u32);
impl Fclksel {
    #[doc = "Flexcomm clock source selection. One per Flexcomm."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::FclkselSel {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FclkselSel::from_bits(val as u8)
    }
    #[doc = "Flexcomm clock source selection. One per Flexcomm."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::FclkselSel) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
}
impl Default for Fclksel {
    #[inline(always)]
    fn default() -> Fclksel {
        Fclksel(0)
    }
}
impl core::fmt::Debug for Fclksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fclksel").field("sel", &self.sel()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fclksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Fclksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "Flash wait states configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Flashcfg(pub u32);
impl Flashcfg {
    #[doc = "Instruction fetch configuration. This field determines how flash accelerator buffers are used for instruction fetches."]
    #[must_use]
    #[inline(always)]
    pub const fn fetchcfg(&self) -> super::vals::Fetchcfg {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Fetchcfg::from_bits(val as u8)
    }
    #[doc = "Instruction fetch configuration. This field determines how flash accelerator buffers are used for instruction fetches."]
    #[inline(always)]
    pub const fn set_fetchcfg(&mut self, val: super::vals::Fetchcfg) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "Data read configuration. This field determines how flash accelerator buffers are used for data accesses."]
    #[must_use]
    #[inline(always)]
    pub const fn datacfg(&self) -> super::vals::Datacfg {
        let val = (self.0 >> 2usize) & 0x03;
        super::vals::Datacfg::from_bits(val as u8)
    }
    #[doc = "Data read configuration. This field determines how flash accelerator buffers are used for data accesses."]
    #[inline(always)]
    pub const fn set_datacfg(&mut self, val: super::vals::Datacfg) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
    }
    #[doc = "Acceleration enable."]
    #[must_use]
    #[inline(always)]
    pub const fn accel(&self) -> super::vals::Accel {
        let val = (self.0 >> 4usize) & 0x01;
        super::vals::Accel::from_bits(val as u8)
    }
    #[doc = "Acceleration enable."]
    #[inline(always)]
    pub const fn set_accel(&mut self, val: super::vals::Accel) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val.to_bits() as u32) & 0x01) << 4usize);
    }
    #[doc = "Prefetch enable."]
    #[must_use]
    #[inline(always)]
    pub const fn prefen(&self) -> super::vals::Prefen {
        let val = (self.0 >> 5usize) & 0x01;
        super::vals::Prefen::from_bits(val as u8)
    }
    #[doc = "Prefetch enable."]
    #[inline(always)]
    pub const fn set_prefen(&mut self, val: super::vals::Prefen) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val.to_bits() as u32) & 0x01) << 5usize);
    }
    #[doc = "Prefetch override. This bit only applies when PREFEN = 1 and a buffered instruction is completing for which the next flash line is not already buffered or being prefetched."]
    #[must_use]
    #[inline(always)]
    pub const fn prefovr(&self) -> super::vals::Prefovr {
        let val = (self.0 >> 6usize) & 0x01;
        super::vals::Prefovr::from_bits(val as u8)
    }
    #[doc = "Prefetch override. This bit only applies when PREFEN = 1 and a buffered instruction is completing for which the next flash line is not already buffered or being prefetched."]
    #[inline(always)]
    pub const fn set_prefovr(&mut self, val: super::vals::Prefovr) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val.to_bits() as u32) & 0x01) << 6usize);
    }
    #[doc = "Flash memory access time. The number of system clocks used for flash accesses is equal to FLASHTIM +1."]
    #[must_use]
    #[inline(always)]
    pub const fn flashtim(&self) -> super::vals::Flashtim {
        let val = (self.0 >> 12usize) & 0x0f;
        super::vals::Flashtim::from_bits(val as u8)
    }
    #[doc = "Flash memory access time. The number of system clocks used for flash accesses is equal to FLASHTIM +1."]
    #[inline(always)]
    pub const fn set_flashtim(&mut self, val: super::vals::Flashtim) {
        self.0 = (self.0 & !(0x0f << 12usize)) | (((val.to_bits() as u32) & 0x0f) << 12usize);
    }
}
impl Default for Flashcfg {
    #[inline(always)]
    fn default() -> Flashcfg {
        Flashcfg(0)
    }
}
impl core::fmt::Debug for Flashcfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Flashcfg")
            .field("fetchcfg", &self.fetchcfg())
            .field("datacfg", &self.datacfg())
            .field("accel", &self.accel())
            .field("prefen", &self.prefen())
            .field("prefovr", &self.prefovr())
            .field("flashtim", &self.flashtim())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Flashcfg {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Flashcfg {{ fetchcfg: {:?}, datacfg: {:?}, accel: {:?}, prefen: {:?}, prefovr: {:?}, flashtim: {:?} }}" , self . fetchcfg () , self . datacfg () , self . accel () , self . prefen () , self . prefovr () , self . flashtim ())
    }
}
#[doc = "Frequency measure register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Freqmectrl(pub u32);
impl Freqmectrl {
    #[doc = "Stores the capture result which is used to calculate the frequency of the target clock. This field is read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn capval(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x3fff;
        val as u16
    }
    #[doc = "Stores the capture result which is used to calculate the frequency of the target clock. This field is read-only."]
    #[inline(always)]
    pub const fn set_capval(&mut self, val: u16) {
        self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
    }
    #[doc = "Set this bit to one to initiate a frequency measurement cycle. Hardware clears this bit when the measurement cycle has completed and there is valid capture data in the CAPVAL field (bits 13:0)."]
    #[must_use]
    #[inline(always)]
    pub const fn prog(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Set this bit to one to initiate a frequency measurement cycle. Hardware clears this bit when the measurement cycle has completed and there is valid capture data in the CAPVAL field (bits 13:0)."]
    #[inline(always)]
    pub const fn set_prog(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Freqmectrl {
    #[inline(always)]
    fn default() -> Freqmectrl {
        Freqmectrl(0)
    }
}
impl core::fmt::Debug for Freqmectrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Freqmectrl")
            .field("capval", &self.capval())
            .field("prog", &self.prog())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Freqmectrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Freqmectrl {{ capval: {=u16:?}, prog: {=bool:?} }}",
            self.capval(),
            self.prog()
        )
    }
}
#[doc = "Fractional Rate Generator clock source select."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Frgclksel(pub u32);
impl Frgclksel {
    #[doc = "Fractional Rate Generator clock source select."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::FrgclkselSel {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FrgclkselSel::from_bits(val as u8)
    }
    #[doc = "Fractional Rate Generator clock source select."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::FrgclkselSel) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
}
impl Default for Frgclksel {
    #[inline(always)]
    fn default() -> Frgclksel {
        Frgclksel(0)
    }
}
impl core::fmt::Debug for Frgclksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Frgclksel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Frgclksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Frgclksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "Fractional rate divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Frgctrl(pub u32);
impl Frgctrl {
    #[doc = "Denominator of the fractional divider. DIV is equal to the programmed value +1. Always set to 0xFF to use with the fractional baud rate generator."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Denominator of the fractional divider. DIV is equal to the programmed value +1. Always set to 0xFF to use with the fractional baud rate generator."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Numerator of the fractional divider. MULT is equal to the programmed value."]
    #[must_use]
    #[inline(always)]
    pub const fn mult(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0xff;
        val as u8
    }
    #[doc = "Numerator of the fractional divider. MULT is equal to the programmed value."]
    #[inline(always)]
    pub const fn set_mult(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
    }
}
impl Default for Frgctrl {
    #[inline(always)]
    fn default() -> Frgctrl {
        Frgctrl(0)
    }
}
impl core::fmt::Debug for Frgctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Frgctrl")
            .field("div", &self.div())
            .field("mult", &self.mult())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Frgctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Frgctrl {{ div: {=u8:?}, mult: {=u8:?} }}",
            self.div(),
            self.mult()
        )
    }
}
#[doc = "FRO oscillator control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Froctrl(pub u32);
impl Froctrl {
    #[doc = "This value is factory trimmed to account for bias and temperature compensation."]
    #[must_use]
    #[inline(always)]
    pub const fn trim(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x3fff;
        val as u16
    }
    #[doc = "This value is factory trimmed to account for bias and temperature compensation."]
    #[inline(always)]
    pub const fn set_trim(&mut self, val: u16) {
        self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
    }
    #[doc = "Select the FRO HF output frequency."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Select the FRO HF output frequency."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Frequency trim."]
    #[must_use]
    #[inline(always)]
    pub const fn freqtrim(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0xff;
        val as u8
    }
    #[doc = "Frequency trim."]
    #[inline(always)]
    pub const fn set_freqtrim(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
    }
    #[doc = "USB clock adjust mode."]
    #[must_use]
    #[inline(always)]
    pub const fn usbclkadj(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "USB clock adjust mode."]
    #[inline(always)]
    pub const fn set_usbclkadj(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "USB Mode value Change flag."]
    #[must_use]
    #[inline(always)]
    pub const fn usbmodchg(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "USB Mode value Change flag."]
    #[inline(always)]
    pub const fn set_usbmodchg(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "High speed clock enable."]
    #[must_use]
    #[inline(always)]
    pub const fn hspdclk(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "High speed clock enable."]
    #[inline(always)]
    pub const fn set_hspdclk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Write Trim value."]
    #[must_use]
    #[inline(always)]
    pub const fn wrtrim(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Write Trim value."]
    #[inline(always)]
    pub const fn set_wrtrim(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Froctrl {
    #[inline(always)]
    fn default() -> Froctrl {
        Froctrl(0)
    }
}
impl core::fmt::Debug for Froctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Froctrl")
            .field("trim", &self.trim())
            .field("sel", &self.sel())
            .field("freqtrim", &self.freqtrim())
            .field("usbclkadj", &self.usbclkadj())
            .field("usbmodchg", &self.usbmodchg())
            .field("hspdclk", &self.hspdclk())
            .field("wrtrim", &self.wrtrim())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Froctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Froctrl {{ trim: {=u16:?}, sel: {=bool:?}, freqtrim: {=u8:?}, usbclkadj: {=bool:?}, usbmodchg: {=bool:?}, hspdclk: {=bool:?}, wrtrim: {=bool:?} }}" , self . trim () , self . sel () , self . freqtrim () , self . usbclkadj () , self . usbmodchg () , self . hspdclk () , self . wrtrim ())
    }
}
#[doc = "FROHF clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Frohfclkdiv(pub u32);
impl Frohfclkdiv {
    #[doc = "Clock divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Frohfclkdiv {
    #[inline(always)]
    fn default() -> Frohfclkdiv {
        Frohfclkdiv(0)
    }
}
impl core::fmt::Debug for Frohfclkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Frohfclkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Frohfclkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Frohfclkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reset(),
            self.halt(),
            self.reqflag()
        )
    }
}
#[doc = "Configures special cases of hardware wake-up."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hwwake(pub u32);
impl Hwwake {
    #[doc = "Force peripheral clocking to stay on during Deep Sleep and Power-down modes. When 1, clocking to peripherals is prevented from being shut down when the CPU enters Deep Sleep and Power-down modes. This is intended to allow a coprocessor to continue operating while the main CPU(s) are shut down."]
    #[must_use]
    #[inline(always)]
    pub const fn forcewake(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Force peripheral clocking to stay on during Deep Sleep and Power-down modes. When 1, clocking to peripherals is prevented from being shut down when the CPU enters Deep Sleep and Power-down modes. This is intended to allow a coprocessor to continue operating while the main CPU(s) are shut down."]
    #[inline(always)]
    pub const fn set_forcewake(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Wake for Flexcomms. When 1, any Flexcomm FIFO reaching the level specified by its own TXLVL will cause peripheral clocking to wake up temporarily while the related status is asserted."]
    #[must_use]
    #[inline(always)]
    pub const fn fcwake(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Wake for Flexcomms. When 1, any Flexcomm FIFO reaching the level specified by its own TXLVL will cause peripheral clocking to wake up temporarily while the related status is asserted."]
    #[inline(always)]
    pub const fn set_fcwake(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Wake for Digital Microphone. When 1, the digital microphone input FIFO reaching the level specified by TRIGLVL of either channel will cause peripheral clocking to wake up temporarily while the related status is asserted."]
    #[must_use]
    #[inline(always)]
    pub const fn wakedmic(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Wake for Digital Microphone. When 1, the digital microphone input FIFO reaching the level specified by TRIGLVL of either channel will cause peripheral clocking to wake up temporarily while the related status is asserted."]
    #[inline(always)]
    pub const fn set_wakedmic(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Wake for DMA. When 1, DMA being busy will cause peripheral clocking to remain running until DMA completes. This is generally used in conjunction with bit 1 and/or 2 in order to prevent peripheral clocking from being shut down as soon as the cause of wake-up is cleared, but before DMA has completed its related activity."]
    #[must_use]
    #[inline(always)]
    pub const fn wakedma(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Wake for DMA. When 1, DMA being busy will cause peripheral clocking to remain running until DMA completes. This is generally used in conjunction with bit 1 and/or 2 in order to prevent peripheral clocking from being shut down as soon as the cause of wake-up is cleared, but before DMA has completed its related activity."]
    #[inline(always)]
    pub const fn set_wakedma(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
}
impl Default for Hwwake {
    #[inline(always)]
    fn default() -> Hwwake {
        Hwwake(0)
    }
}
impl core::fmt::Debug for Hwwake {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Hwwake")
            .field("forcewake", &self.forcewake())
            .field("fcwake", &self.fcwake())
            .field("wakedmic", &self.wakedmic())
            .field("wakedma", &self.wakedma())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Hwwake {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Hwwake {{ forcewake: {=bool:?}, fcwake: {=bool:?}, wakedmic: {=bool:?}, wakedma: {=bool:?} }}" , self . forcewake () , self . fcwake () , self . wakedmic () , self . wakedma ())
    }
}
#[doc = "LCD clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lcdclkdiv(pub u32);
impl Lcdclkdiv {
    #[doc = "Clock divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Lcdclkdiv {
    #[inline(always)]
    fn default() -> Lcdclkdiv {
        Lcdclkdiv(0)
    }
}
impl core::fmt::Debug for Lcdclkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Lcdclkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Lcdclkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Lcdclkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reset(),
            self.halt(),
            self.reqflag()
        )
    }
}
#[doc = "LCD clock source select."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lcdclksel(pub u32);
impl Lcdclksel {
    #[doc = "LCD clock source select."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::LcdclkselSel {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::LcdclkselSel::from_bits(val as u8)
    }
    #[doc = "LCD clock source select."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::LcdclkselSel) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
}
impl Default for Lcdclksel {
    #[inline(always)]
    fn default() -> Lcdclksel {
        Lcdclksel(0)
    }
}
impl core::fmt::Debug for Lcdclksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Lcdclksel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Lcdclksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Lcdclksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "Main clock source select A."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mainclksela(pub u32);
impl Mainclksela {
    #[doc = "Clock source for main clock source selector A."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::MainclkselaSel {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::MainclkselaSel::from_bits(val as u8)
    }
    #[doc = "Clock source for main clock source selector A."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::MainclkselaSel) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
}
impl Default for Mainclksela {
    #[inline(always)]
    fn default() -> Mainclksela {
        Mainclksela(0)
    }
}
impl core::fmt::Debug for Mainclksela {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mainclksela")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mainclksela {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Mainclksela {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "Main clock source select B."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mainclkselb(pub u32);
impl Mainclkselb {
    #[doc = "Clock source for main clock source selector B. Selects the clock source for the main clock."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::MainclkselbSel {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::MainclkselbSel::from_bits(val as u8)
    }
    #[doc = "Clock source for main clock source selector B. Selects the clock source for the main clock."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::MainclkselbSel) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
}
impl Default for Mainclkselb {
    #[inline(always)]
    fn default() -> Mainclkselb {
        Mainclkselb(0)
    }
}
impl core::fmt::Debug for Mainclkselb {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mainclkselb")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mainclkselb {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Mainclkselb {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "MCLK clock source select."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mclkclksel(pub u32);
impl Mclkclksel {
    #[doc = "MCLK source select. This may be used by Flexcomms that support I2S, and/or by the digital microphone subsystem."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::MclkclkselSel {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::MclkclkselSel::from_bits(val as u8)
    }
    #[doc = "MCLK source select. This may be used by Flexcomms that support I2S, and/or by the digital microphone subsystem."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::MclkclkselSel) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
}
impl Default for Mclkclksel {
    #[inline(always)]
    fn default() -> Mclkclksel {
        Mclkclksel(0)
    }
}
impl core::fmt::Debug for Mclkclksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mclkclksel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mclkclksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Mclkclksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "I2S MCLK clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mclkdiv(pub u32);
impl Mclkdiv {
    #[doc = "Clock divider value. 0: Divide by 1 up to 255: Divide by 256."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value. 0: Divide by 1 up to 255: Divide by 256."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Mclkdiv {
    #[inline(always)]
    fn default() -> Mclkdiv {
        Mclkdiv(0)
    }
}
impl core::fmt::Debug for Mclkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mclkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mclkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Mclkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reset(),
            self.halt(),
            self.reqflag()
        )
    }
}
#[doc = "MCLK input/output control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mclkio(pub u32);
impl Mclkio {
    #[doc = "MCLK direction control."]
    #[must_use]
    #[inline(always)]
    pub const fn dir(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "MCLK direction control."]
    #[inline(always)]
    pub const fn set_dir(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
}
impl Default for Mclkio {
    #[inline(always)]
    fn default() -> Mclkio {
        Mclkio(0)
    }
}
impl core::fmt::Debug for Mclkio {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mclkio").field("dir", &self.dir()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mclkio {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Mclkio {{ dir: {=bool:?} }}", self.dir())
    }
}
#[doc = "NMI Source Select."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Nmisrc(pub u32);
impl Nmisrc {
    #[doc = "The IRQ number of the interrupt that acts as the Non-Maskable Interrupt (NMI) for the Cortex-M4, if enabled by NMIENM4."]
    #[must_use]
    #[inline(always)]
    pub const fn irqm4(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x3f;
        val as u8
    }
    #[doc = "The IRQ number of the interrupt that acts as the Non-Maskable Interrupt (NMI) for the Cortex-M4, if enabled by NMIENM4."]
    #[inline(always)]
    pub const fn set_irqm4(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
    }
    #[doc = "Write a 1 to this bit to enable the Non-Maskable Interrupt (NMI) source selected by IRQM4."]
    #[must_use]
    #[inline(always)]
    pub const fn nmienm4(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Write a 1 to this bit to enable the Non-Maskable Interrupt (NMI) source selected by IRQM4."]
    #[inline(always)]
    pub const fn set_nmienm4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Nmisrc {
    #[inline(always)]
    fn default() -> Nmisrc {
        Nmisrc(0)
    }
}
impl core::fmt::Debug for Nmisrc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Nmisrc")
            .field("irqm4", &self.irqm4())
            .field("nmienm4", &self.nmienm4())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Nmisrc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Nmisrc {{ irqm4: {=u8:?}, nmienm4: {=bool:?} }}",
            self.irqm4(),
            self.nmienm4()
        )
    }
}
#[doc = "Power configuration register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pdruncfg0(pub u32);
impl Pdruncfg0 {
    #[doc = "FRO oscillator."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_fro(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "FRO oscillator."]
    #[inline(always)]
    pub const fn set_pden_fro(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Temp sensor."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_ts(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Temp sensor."]
    #[inline(always)]
    pub const fn set_pden_ts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Brown-out Detect reset."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_bod_rst(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Brown-out Detect reset."]
    #[inline(always)]
    pub const fn set_pden_bod_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Brown-out Detect interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_bod_intr(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Brown-out Detect interrupt."]
    #[inline(always)]
    pub const fn set_pden_bod_intr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Analog supply for System Oscillator (also enable/disable bit 3 in PDRUNCFG1 register), Temperature Sensor (also, enable/disable bit 6), ADC (also, enable/disable bits 10, 19, and 23)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd2_ana(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Analog supply for System Oscillator (also enable/disable bit 3 in PDRUNCFG1 register), Temperature Sensor (also, enable/disable bit 6), ADC (also, enable/disable bits 10, 19, and 23)."]
    #[inline(always)]
    pub const fn set_pden_vd2_ana(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "ADC power."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_adc0(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "ADC power."]
    #[inline(always)]
    pub const fn set_pden_adc0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "PDEN_SRAMX controls SRAMX (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sramx(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "PDEN_SRAMX controls SRAMX (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_sramx(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "PDEN_SRAM0 controls SRAM0 (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sram0(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "PDEN_SRAM0 controls SRAM0 (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_sram0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "PDEN_SRAM1_2_3 controls SRAM1, SRAM2, and SRAM3 (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sram1_2_3(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "PDEN_SRAM1_2_3 controls SRAM1, SRAM2, and SRAM3 (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_sram1_2_3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "PDEN_USB_SRAM controls USB_RAM (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_usb_ram(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "PDEN_USB_SRAM controls USB_RAM (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_usb_ram(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "ROM (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_rom(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "ROM (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_rom(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Vdda to the ADC, must be enabled for the ADC to work (also enable/disable bit 9, 10, and 23)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vdda(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Vdda to the ADC, must be enabled for the ADC to work (also enable/disable bit 9, 10, and 23)."]
    #[inline(always)]
    pub const fn set_pden_vdda(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Watchdog oscillator."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_wdt_osc(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Watchdog oscillator."]
    #[inline(always)]
    pub const fn set_pden_wdt_osc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "USB0 PHY power (also enable/disable bit 28)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_usb0_phy(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "USB0 PHY power (also enable/disable bit 28)."]
    #[inline(always)]
    pub const fn set_pden_usb0_phy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "System PLL (PLL0) power (also enable/disable bit 26)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sys_pll(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "System PLL (PLL0) power (also enable/disable bit 26)."]
    #[inline(always)]
    pub const fn set_pden_sys_pll(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "VREFP to the ADC must be enabled for the ADC to work (also enable/disable bit 9, 10, and 19)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vrefp(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "VREFP to the ADC must be enabled for the ADC to work (also enable/disable bit 9, 10, and 19)."]
    #[inline(always)]
    pub const fn set_pden_vrefp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "Power control for all PLLs."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd3(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Power control for all PLLs."]
    #[inline(always)]
    pub const fn set_pden_vd3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Power control for all SRAMs and ROM."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd4(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Power control for all SRAMs and ROM."]
    #[inline(always)]
    pub const fn set_pden_vd4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "Power control both USB0 PHY and USB1 PHY."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd5(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Power control both USB0 PHY and USB1 PHY."]
    #[inline(always)]
    pub const fn set_pden_vd5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Power control for EEPROM."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd6(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Power control for EEPROM."]
    #[inline(always)]
    pub const fn set_pden_vd6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
}
impl Default for Pdruncfg0 {
    #[inline(always)]
    fn default() -> Pdruncfg0 {
        Pdruncfg0(0)
    }
}
impl core::fmt::Debug for Pdruncfg0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pdruncfg0")
            .field("pden_fro", &self.pden_fro())
            .field("pden_ts", &self.pden_ts())
            .field("pden_bod_rst", &self.pden_bod_rst())
            .field("pden_bod_intr", &self.pden_bod_intr())
            .field("pden_vd2_ana", &self.pden_vd2_ana())
            .field("pden_adc0", &self.pden_adc0())
            .field("pden_sramx", &self.pden_sramx())
            .field("pden_sram0", &self.pden_sram0())
            .field("pden_sram1_2_3", &self.pden_sram1_2_3())
            .field("pden_usb_ram", &self.pden_usb_ram())
            .field("pden_rom", &self.pden_rom())
            .field("pden_vdda", &self.pden_vdda())
            .field("pden_wdt_osc", &self.pden_wdt_osc())
            .field("pden_usb0_phy", &self.pden_usb0_phy())
            .field("pden_sys_pll", &self.pden_sys_pll())
            .field("pden_vrefp", &self.pden_vrefp())
            .field("pden_vd3", &self.pden_vd3())
            .field("pden_vd4", &self.pden_vd4())
            .field("pden_vd5", &self.pden_vd5())
            .field("pden_vd6", &self.pden_vd6())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pdruncfg0 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pdruncfg0 {{ pden_fro: {=bool:?}, pden_ts: {=bool:?}, pden_bod_rst: {=bool:?}, pden_bod_intr: {=bool:?}, pden_vd2_ana: {=bool:?}, pden_adc0: {=bool:?}, pden_sramx: {=bool:?}, pden_sram0: {=bool:?}, pden_sram1_2_3: {=bool:?}, pden_usb_ram: {=bool:?}, pden_rom: {=bool:?}, pden_vdda: {=bool:?}, pden_wdt_osc: {=bool:?}, pden_usb0_phy: {=bool:?}, pden_sys_pll: {=bool:?}, pden_vrefp: {=bool:?}, pden_vd3: {=bool:?}, pden_vd4: {=bool:?}, pden_vd5: {=bool:?}, pden_vd6: {=bool:?} }}" , self . pden_fro () , self . pden_ts () , self . pden_bod_rst () , self . pden_bod_intr () , self . pden_vd2_ana () , self . pden_adc0 () , self . pden_sramx () , self . pden_sram0 () , self . pden_sram1_2_3 () , self . pden_usb_ram () , self . pden_rom () , self . pden_vdda () , self . pden_wdt_osc () , self . pden_usb0_phy () , self . pden_sys_pll () , self . pden_vrefp () , self . pden_vd3 () , self . pden_vd4 () , self . pden_vd5 () , self . pden_vd6 ())
    }
}
#[doc = "Power configuration register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pdruncfg1(pub u32);
impl Pdruncfg1 {
    #[doc = "USB1 high speed PHY (also, enable/disable bit 28 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_usb1_phy(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "USB1 high speed PHY (also, enable/disable bit 28 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_usb1_phy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "USB PLL (PLL1) power (also, enable/disable bit 26 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_usb1_pll(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "USB PLL (PLL1) power (also, enable/disable bit 26 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_usb1_pll(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Audio PLL (PLL2) power and fractional divider (also, enable/disable bit 26 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_aud_pll(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Audio PLL (PLL2) power and fractional divider (also, enable/disable bit 26 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_aud_pll(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "System Oscillator Power (also, enable/disable bit 9 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sysosc(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "System Oscillator Power (also, enable/disable bit 9 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_sysosc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "EEPROM power (also, enable/disable bit 29 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_eeprom(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "EEPROM power (also, enable/disable bit 29 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_eeprom(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Random Number Generator Power."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_rng(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Random Number Generator Power."]
    #[inline(always)]
    pub const fn set_pden_rng(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Pdruncfg1 {
    #[inline(always)]
    fn default() -> Pdruncfg1 {
        Pdruncfg1(0)
    }
}
impl core::fmt::Debug for Pdruncfg1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pdruncfg1")
            .field("pden_usb1_phy", &self.pden_usb1_phy())
            .field("pden_usb1_pll", &self.pden_usb1_pll())
            .field("pden_aud_pll", &self.pden_aud_pll())
            .field("pden_sysosc", &self.pden_sysosc())
            .field("pden_eeprom", &self.pden_eeprom())
            .field("pden_rng", &self.pden_rng())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pdruncfg1 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pdruncfg1 {{ pden_usb1_phy: {=bool:?}, pden_usb1_pll: {=bool:?}, pden_aud_pll: {=bool:?}, pden_sysosc: {=bool:?}, pden_eeprom: {=bool:?}, pden_rng: {=bool:?} }}" , self . pden_usb1_phy () , self . pden_usb1_pll () , self . pden_aud_pll () , self . pden_sysosc () , self . pden_eeprom () , self . pden_rng ())
    }
}
#[doc = "Power configuration clear register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pdruncfgclr0(pub u32);
impl Pdruncfgclr0 {
    #[doc = "FRO oscillator."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_fro(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "FRO oscillator."]
    #[inline(always)]
    pub const fn set_pden_fro(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Temp sensor."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_ts(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Temp sensor."]
    #[inline(always)]
    pub const fn set_pden_ts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Brown-out Detect reset."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_bod_rst(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Brown-out Detect reset."]
    #[inline(always)]
    pub const fn set_pden_bod_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Brown-out Detect interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_bod_intr(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Brown-out Detect interrupt."]
    #[inline(always)]
    pub const fn set_pden_bod_intr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Analog supply for System Oscillator (also enable/disable bit 3 in PDRUNCFG1 register), Temperature Sensor (also, enable/disable bit 6), ADC (also, enable/disable bits 10, 19, and 23)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd2_ana(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Analog supply for System Oscillator (also enable/disable bit 3 in PDRUNCFG1 register), Temperature Sensor (also, enable/disable bit 6), ADC (also, enable/disable bits 10, 19, and 23)."]
    #[inline(always)]
    pub const fn set_pden_vd2_ana(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "ADC power."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_adc0(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "ADC power."]
    #[inline(always)]
    pub const fn set_pden_adc0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "PDEN_SRAMX controls SRAMX (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sramx(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "PDEN_SRAMX controls SRAMX (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_sramx(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "PDEN_SRAM0 controls SRAM0 (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sram0(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "PDEN_SRAM0 controls SRAM0 (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_sram0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "PDEN_SRAM1_2_3 controls SRAM1, SRAM2, and SRAM3 (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sram1_2_3(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "PDEN_SRAM1_2_3 controls SRAM1, SRAM2, and SRAM3 (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_sram1_2_3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "PDEN_USB_SRAM controls USB_RAM (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_usb_ram(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "PDEN_USB_SRAM controls USB_RAM (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_usb_ram(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "ROM (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_rom(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "ROM (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_rom(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Vdda to the ADC, must be enabled for the ADC to work (also enable/disable bit 9, 10, and 23)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vdda(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Vdda to the ADC, must be enabled for the ADC to work (also enable/disable bit 9, 10, and 23)."]
    #[inline(always)]
    pub const fn set_pden_vdda(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Watchdog oscillator."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_wdt_osc(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Watchdog oscillator."]
    #[inline(always)]
    pub const fn set_pden_wdt_osc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "USB0 PHY power (also enable/disable bit 28)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_usb0_phy(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "USB0 PHY power (also enable/disable bit 28)."]
    #[inline(always)]
    pub const fn set_pden_usb0_phy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "System PLL (PLL0) power (also enable/disable bit 26)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sys_pll(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "System PLL (PLL0) power (also enable/disable bit 26)."]
    #[inline(always)]
    pub const fn set_pden_sys_pll(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "VREFP to the ADC must be enabled for the ADC to work (also enable/disable bit 9, 10, and 19)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vrefp(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "VREFP to the ADC must be enabled for the ADC to work (also enable/disable bit 9, 10, and 19)."]
    #[inline(always)]
    pub const fn set_pden_vrefp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "Power control for all PLLs."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd3(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Power control for all PLLs."]
    #[inline(always)]
    pub const fn set_pden_vd3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Power control for all SRAMs and ROM."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd4(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Power control for all SRAMs and ROM."]
    #[inline(always)]
    pub const fn set_pden_vd4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "Power control both USB0 PHY and USB1 PHY."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd5(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Power control both USB0 PHY and USB1 PHY."]
    #[inline(always)]
    pub const fn set_pden_vd5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Power control for EEPROM."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd6(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Power control for EEPROM."]
    #[inline(always)]
    pub const fn set_pden_vd6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
}
impl Default for Pdruncfgclr0 {
    #[inline(always)]
    fn default() -> Pdruncfgclr0 {
        Pdruncfgclr0(0)
    }
}
impl core::fmt::Debug for Pdruncfgclr0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pdruncfgclr0")
            .field("pden_fro", &self.pden_fro())
            .field("pden_ts", &self.pden_ts())
            .field("pden_bod_rst", &self.pden_bod_rst())
            .field("pden_bod_intr", &self.pden_bod_intr())
            .field("pden_vd2_ana", &self.pden_vd2_ana())
            .field("pden_adc0", &self.pden_adc0())
            .field("pden_sramx", &self.pden_sramx())
            .field("pden_sram0", &self.pden_sram0())
            .field("pden_sram1_2_3", &self.pden_sram1_2_3())
            .field("pden_usb_ram", &self.pden_usb_ram())
            .field("pden_rom", &self.pden_rom())
            .field("pden_vdda", &self.pden_vdda())
            .field("pden_wdt_osc", &self.pden_wdt_osc())
            .field("pden_usb0_phy", &self.pden_usb0_phy())
            .field("pden_sys_pll", &self.pden_sys_pll())
            .field("pden_vrefp", &self.pden_vrefp())
            .field("pden_vd3", &self.pden_vd3())
            .field("pden_vd4", &self.pden_vd4())
            .field("pden_vd5", &self.pden_vd5())
            .field("pden_vd6", &self.pden_vd6())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pdruncfgclr0 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pdruncfgclr0 {{ pden_fro: {=bool:?}, pden_ts: {=bool:?}, pden_bod_rst: {=bool:?}, pden_bod_intr: {=bool:?}, pden_vd2_ana: {=bool:?}, pden_adc0: {=bool:?}, pden_sramx: {=bool:?}, pden_sram0: {=bool:?}, pden_sram1_2_3: {=bool:?}, pden_usb_ram: {=bool:?}, pden_rom: {=bool:?}, pden_vdda: {=bool:?}, pden_wdt_osc: {=bool:?}, pden_usb0_phy: {=bool:?}, pden_sys_pll: {=bool:?}, pden_vrefp: {=bool:?}, pden_vd3: {=bool:?}, pden_vd4: {=bool:?}, pden_vd5: {=bool:?}, pden_vd6: {=bool:?} }}" , self . pden_fro () , self . pden_ts () , self . pden_bod_rst () , self . pden_bod_intr () , self . pden_vd2_ana () , self . pden_adc0 () , self . pden_sramx () , self . pden_sram0 () , self . pden_sram1_2_3 () , self . pden_usb_ram () , self . pden_rom () , self . pden_vdda () , self . pden_wdt_osc () , self . pden_usb0_phy () , self . pden_sys_pll () , self . pden_vrefp () , self . pden_vd3 () , self . pden_vd4 () , self . pden_vd5 () , self . pden_vd6 ())
    }
}
#[doc = "Power configuration clear register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pdruncfgclr1(pub u32);
impl Pdruncfgclr1 {
    #[doc = "USB1 high speed PHY (also, enable/disable bit 28 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_usb1_phy(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "USB1 high speed PHY (also, enable/disable bit 28 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_usb1_phy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "USB PLL (PLL1) power (also, enable/disable bit 26 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_usb1_pll(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "USB PLL (PLL1) power (also, enable/disable bit 26 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_usb1_pll(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Audio PLL (PLL2) power and fractional divider (also, enable/disable bit 26 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_aud_pll(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Audio PLL (PLL2) power and fractional divider (also, enable/disable bit 26 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_aud_pll(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "System Oscillator Power (also, enable/disable bit 9 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sysosc(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "System Oscillator Power (also, enable/disable bit 9 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_sysosc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "EEPROM power (also, enable/disable bit 29 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_eeprom(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "EEPROM power (also, enable/disable bit 29 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_eeprom(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Random Number Generator Power."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_rng(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Random Number Generator Power."]
    #[inline(always)]
    pub const fn set_pden_rng(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Pdruncfgclr1 {
    #[inline(always)]
    fn default() -> Pdruncfgclr1 {
        Pdruncfgclr1(0)
    }
}
impl core::fmt::Debug for Pdruncfgclr1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pdruncfgclr1")
            .field("pden_usb1_phy", &self.pden_usb1_phy())
            .field("pden_usb1_pll", &self.pden_usb1_pll())
            .field("pden_aud_pll", &self.pden_aud_pll())
            .field("pden_sysosc", &self.pden_sysosc())
            .field("pden_eeprom", &self.pden_eeprom())
            .field("pden_rng", &self.pden_rng())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pdruncfgclr1 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pdruncfgclr1 {{ pden_usb1_phy: {=bool:?}, pden_usb1_pll: {=bool:?}, pden_aud_pll: {=bool:?}, pden_sysosc: {=bool:?}, pden_eeprom: {=bool:?}, pden_rng: {=bool:?} }}" , self . pden_usb1_phy () , self . pden_usb1_pll () , self . pden_aud_pll () , self . pden_sysosc () , self . pden_eeprom () , self . pden_rng ())
    }
}
#[doc = "Power configuration set register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pdruncfgset0(pub u32);
impl Pdruncfgset0 {
    #[doc = "FRO oscillator."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_fro(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "FRO oscillator."]
    #[inline(always)]
    pub const fn set_pden_fro(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Temp sensor."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_ts(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Temp sensor."]
    #[inline(always)]
    pub const fn set_pden_ts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Brown-out Detect reset."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_bod_rst(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Brown-out Detect reset."]
    #[inline(always)]
    pub const fn set_pden_bod_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Brown-out Detect interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_bod_intr(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Brown-out Detect interrupt."]
    #[inline(always)]
    pub const fn set_pden_bod_intr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Analog supply for System Oscillator (also enable/disable bit 3 in PDRUNCFG1 register), Temperature Sensor (also, enable/disable bit 6), ADC (also, enable/disable bits 10, 19, and 23)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd2_ana(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Analog supply for System Oscillator (also enable/disable bit 3 in PDRUNCFG1 register), Temperature Sensor (also, enable/disable bit 6), ADC (also, enable/disable bits 10, 19, and 23)."]
    #[inline(always)]
    pub const fn set_pden_vd2_ana(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "ADC power."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_adc0(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "ADC power."]
    #[inline(always)]
    pub const fn set_pden_adc0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "PDEN_SRAMX controls SRAMX (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sramx(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "PDEN_SRAMX controls SRAMX (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_sramx(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "PDEN_SRAM0 controls SRAM0 (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sram0(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "PDEN_SRAM0 controls SRAM0 (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_sram0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "PDEN_SRAM1_2_3 controls SRAM1, SRAM2, and SRAM3 (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sram1_2_3(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "PDEN_SRAM1_2_3 controls SRAM1, SRAM2, and SRAM3 (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_sram1_2_3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "PDEN_USB_SRAM controls USB_RAM (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_usb_ram(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "PDEN_USB_SRAM controls USB_RAM (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_usb_ram(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "ROM (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_rom(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "ROM (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_rom(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Vdda to the ADC, must be enabled for the ADC to work (also enable/disable bit 9, 10, and 23)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vdda(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Vdda to the ADC, must be enabled for the ADC to work (also enable/disable bit 9, 10, and 23)."]
    #[inline(always)]
    pub const fn set_pden_vdda(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Watchdog oscillator."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_wdt_osc(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Watchdog oscillator."]
    #[inline(always)]
    pub const fn set_pden_wdt_osc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "USB0 PHY power (also enable/disable bit 28)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_usb0_phy(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "USB0 PHY power (also enable/disable bit 28)."]
    #[inline(always)]
    pub const fn set_pden_usb0_phy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "System PLL (PLL0) power (also enable/disable bit 26)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sys_pll(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "System PLL (PLL0) power (also enable/disable bit 26)."]
    #[inline(always)]
    pub const fn set_pden_sys_pll(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "VREFP to the ADC must be enabled for the ADC to work (also enable/disable bit 9, 10, and 19)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vrefp(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "VREFP to the ADC must be enabled for the ADC to work (also enable/disable bit 9, 10, and 19)."]
    #[inline(always)]
    pub const fn set_pden_vrefp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "Power control for all PLLs."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd3(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Power control for all PLLs."]
    #[inline(always)]
    pub const fn set_pden_vd3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Power control for all SRAMs and ROM."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd4(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Power control for all SRAMs and ROM."]
    #[inline(always)]
    pub const fn set_pden_vd4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "Power control both USB0 PHY and USB1 PHY."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd5(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Power control both USB0 PHY and USB1 PHY."]
    #[inline(always)]
    pub const fn set_pden_vd5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Power control for EEPROM."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd6(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Power control for EEPROM."]
    #[inline(always)]
    pub const fn set_pden_vd6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
}
impl Default for Pdruncfgset0 {
    #[inline(always)]
    fn default() -> Pdruncfgset0 {
        Pdruncfgset0(0)
    }
}
impl core::fmt::Debug for Pdruncfgset0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pdruncfgset0")
            .field("pden_fro", &self.pden_fro())
            .field("pden_ts", &self.pden_ts())
            .field("pden_bod_rst", &self.pden_bod_rst())
            .field("pden_bod_intr", &self.pden_bod_intr())
            .field("pden_vd2_ana", &self.pden_vd2_ana())
            .field("pden_adc0", &self.pden_adc0())
            .field("pden_sramx", &self.pden_sramx())
            .field("pden_sram0", &self.pden_sram0())
            .field("pden_sram1_2_3", &self.pden_sram1_2_3())
            .field("pden_usb_ram", &self.pden_usb_ram())
            .field("pden_rom", &self.pden_rom())
            .field("pden_vdda", &self.pden_vdda())
            .field("pden_wdt_osc", &self.pden_wdt_osc())
            .field("pden_usb0_phy", &self.pden_usb0_phy())
            .field("pden_sys_pll", &self.pden_sys_pll())
            .field("pden_vrefp", &self.pden_vrefp())
            .field("pden_vd3", &self.pden_vd3())
            .field("pden_vd4", &self.pden_vd4())
            .field("pden_vd5", &self.pden_vd5())
            .field("pden_vd6", &self.pden_vd6())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pdruncfgset0 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pdruncfgset0 {{ pden_fro: {=bool:?}, pden_ts: {=bool:?}, pden_bod_rst: {=bool:?}, pden_bod_intr: {=bool:?}, pden_vd2_ana: {=bool:?}, pden_adc0: {=bool:?}, pden_sramx: {=bool:?}, pden_sram0: {=bool:?}, pden_sram1_2_3: {=bool:?}, pden_usb_ram: {=bool:?}, pden_rom: {=bool:?}, pden_vdda: {=bool:?}, pden_wdt_osc: {=bool:?}, pden_usb0_phy: {=bool:?}, pden_sys_pll: {=bool:?}, pden_vrefp: {=bool:?}, pden_vd3: {=bool:?}, pden_vd4: {=bool:?}, pden_vd5: {=bool:?}, pden_vd6: {=bool:?} }}" , self . pden_fro () , self . pden_ts () , self . pden_bod_rst () , self . pden_bod_intr () , self . pden_vd2_ana () , self . pden_adc0 () , self . pden_sramx () , self . pden_sram0 () , self . pden_sram1_2_3 () , self . pden_usb_ram () , self . pden_rom () , self . pden_vdda () , self . pden_wdt_osc () , self . pden_usb0_phy () , self . pden_sys_pll () , self . pden_vrefp () , self . pden_vd3 () , self . pden_vd4 () , self . pden_vd5 () , self . pden_vd6 ())
    }
}
#[doc = "Power configuration set register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pdruncfgset1(pub u32);
impl Pdruncfgset1 {
    #[doc = "USB1 high speed PHY (also, enable/disable bit 28 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_usb1_phy(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "USB1 high speed PHY (also, enable/disable bit 28 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_usb1_phy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "USB PLL (PLL1) power (also, enable/disable bit 26 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_usb1_pll(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "USB PLL (PLL1) power (also, enable/disable bit 26 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_usb1_pll(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Audio PLL (PLL2) power and fractional divider (also, enable/disable bit 26 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_aud_pll(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Audio PLL (PLL2) power and fractional divider (also, enable/disable bit 26 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_aud_pll(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "System Oscillator Power (also, enable/disable bit 9 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sysosc(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "System Oscillator Power (also, enable/disable bit 9 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_sysosc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "EEPROM power (also, enable/disable bit 29 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_eeprom(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "EEPROM power (also, enable/disable bit 29 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_eeprom(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Random Number Generator Power."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_rng(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Random Number Generator Power."]
    #[inline(always)]
    pub const fn set_pden_rng(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Pdruncfgset1 {
    #[inline(always)]
    fn default() -> Pdruncfgset1 {
        Pdruncfgset1(0)
    }
}
impl core::fmt::Debug for Pdruncfgset1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pdruncfgset1")
            .field("pden_usb1_phy", &self.pden_usb1_phy())
            .field("pden_usb1_pll", &self.pden_usb1_pll())
            .field("pden_aud_pll", &self.pden_aud_pll())
            .field("pden_sysosc", &self.pden_sysosc())
            .field("pden_eeprom", &self.pden_eeprom())
            .field("pden_rng", &self.pden_rng())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pdruncfgset1 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pdruncfgset1 {{ pden_usb1_phy: {=bool:?}, pden_usb1_pll: {=bool:?}, pden_aud_pll: {=bool:?}, pden_sysosc: {=bool:?}, pden_eeprom: {=bool:?}, pden_rng: {=bool:?} }}" , self . pden_usb1_phy () , self . pden_usb1_pll () , self . pden_aud_pll () , self . pden_sysosc () , self . pden_eeprom () , self . pden_rng ())
    }
}
#[doc = "Sleep configuration register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pdsleepcfg0(pub u32);
impl Pdsleepcfg0 {
    #[doc = "FRO oscillator."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_fro(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "FRO oscillator."]
    #[inline(always)]
    pub const fn set_pden_fro(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Temp sensor."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_ts(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Temp sensor."]
    #[inline(always)]
    pub const fn set_pden_ts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Brown-out Detect reset."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_bod_rst(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Brown-out Detect reset."]
    #[inline(always)]
    pub const fn set_pden_bod_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Brown-out Detect interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_bod_intr(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Brown-out Detect interrupt."]
    #[inline(always)]
    pub const fn set_pden_bod_intr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Analog supply for System Oscillator (also enable/disable bit 3 in PDRUNCFG1 register), Temperature Sensor (also, enable/disable bit 6), ADC (also, enable/disable bits 10, 19, and 23)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd2_ana(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Analog supply for System Oscillator (also enable/disable bit 3 in PDRUNCFG1 register), Temperature Sensor (also, enable/disable bit 6), ADC (also, enable/disable bits 10, 19, and 23)."]
    #[inline(always)]
    pub const fn set_pden_vd2_ana(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "ADC power."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_adc0(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "ADC power."]
    #[inline(always)]
    pub const fn set_pden_adc0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "PDEN_SRAMX controls SRAMX (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sramx(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "PDEN_SRAMX controls SRAMX (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_sramx(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "PDEN_SRAM0 controls SRAM0 (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sram0(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "PDEN_SRAM0 controls SRAM0 (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_sram0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "PDEN_SRAM1_2_3 controls SRAM1, SRAM2, and SRAM3 (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sram1_2_3(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "PDEN_SRAM1_2_3 controls SRAM1, SRAM2, and SRAM3 (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_sram1_2_3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "PDEN_USB_SRAM controls USB_RAM (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_usb_ram(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "PDEN_USB_SRAM controls USB_RAM (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_usb_ram(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "ROM (also enable/disable bit 27)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_rom(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "ROM (also enable/disable bit 27)."]
    #[inline(always)]
    pub const fn set_pden_rom(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Vdda to the ADC, must be enabled for the ADC to work (also enable/disable bit 9, 10, and 23)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vdda(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Vdda to the ADC, must be enabled for the ADC to work (also enable/disable bit 9, 10, and 23)."]
    #[inline(always)]
    pub const fn set_pden_vdda(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Watchdog oscillator."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_wdt_osc(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Watchdog oscillator."]
    #[inline(always)]
    pub const fn set_pden_wdt_osc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "USB0 PHY power (also enable/disable bit 28)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_usb0_phy(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "USB0 PHY power (also enable/disable bit 28)."]
    #[inline(always)]
    pub const fn set_pden_usb0_phy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "System PLL (PLL0) power (also enable/disable bit 26)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sys_pll(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "System PLL (PLL0) power (also enable/disable bit 26)."]
    #[inline(always)]
    pub const fn set_pden_sys_pll(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "VREFP to the ADC must be enabled for the ADC to work (also enable/disable bit 9, 10, and 19)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vrefp(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "VREFP to the ADC must be enabled for the ADC to work (also enable/disable bit 9, 10, and 19)."]
    #[inline(always)]
    pub const fn set_pden_vrefp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "Power control for all PLLs."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd3(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Power control for all PLLs."]
    #[inline(always)]
    pub const fn set_pden_vd3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Power control for all SRAMs and ROM."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd4(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Power control for all SRAMs and ROM."]
    #[inline(always)]
    pub const fn set_pden_vd4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "Power control both USB0 PHY and USB1 PHY."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd5(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Power control both USB0 PHY and USB1 PHY."]
    #[inline(always)]
    pub const fn set_pden_vd5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Power control for EEPROM."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_vd6(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Power control for EEPROM."]
    #[inline(always)]
    pub const fn set_pden_vd6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
}
impl Default for Pdsleepcfg0 {
    #[inline(always)]
    fn default() -> Pdsleepcfg0 {
        Pdsleepcfg0(0)
    }
}
impl core::fmt::Debug for Pdsleepcfg0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pdsleepcfg0")
            .field("pden_fro", &self.pden_fro())
            .field("pden_ts", &self.pden_ts())
            .field("pden_bod_rst", &self.pden_bod_rst())
            .field("pden_bod_intr", &self.pden_bod_intr())
            .field("pden_vd2_ana", &self.pden_vd2_ana())
            .field("pden_adc0", &self.pden_adc0())
            .field("pden_sramx", &self.pden_sramx())
            .field("pden_sram0", &self.pden_sram0())
            .field("pden_sram1_2_3", &self.pden_sram1_2_3())
            .field("pden_usb_ram", &self.pden_usb_ram())
            .field("pden_rom", &self.pden_rom())
            .field("pden_vdda", &self.pden_vdda())
            .field("pden_wdt_osc", &self.pden_wdt_osc())
            .field("pden_usb0_phy", &self.pden_usb0_phy())
            .field("pden_sys_pll", &self.pden_sys_pll())
            .field("pden_vrefp", &self.pden_vrefp())
            .field("pden_vd3", &self.pden_vd3())
            .field("pden_vd4", &self.pden_vd4())
            .field("pden_vd5", &self.pden_vd5())
            .field("pden_vd6", &self.pden_vd6())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pdsleepcfg0 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pdsleepcfg0 {{ pden_fro: {=bool:?}, pden_ts: {=bool:?}, pden_bod_rst: {=bool:?}, pden_bod_intr: {=bool:?}, pden_vd2_ana: {=bool:?}, pden_adc0: {=bool:?}, pden_sramx: {=bool:?}, pden_sram0: {=bool:?}, pden_sram1_2_3: {=bool:?}, pden_usb_ram: {=bool:?}, pden_rom: {=bool:?}, pden_vdda: {=bool:?}, pden_wdt_osc: {=bool:?}, pden_usb0_phy: {=bool:?}, pden_sys_pll: {=bool:?}, pden_vrefp: {=bool:?}, pden_vd3: {=bool:?}, pden_vd4: {=bool:?}, pden_vd5: {=bool:?}, pden_vd6: {=bool:?} }}" , self . pden_fro () , self . pden_ts () , self . pden_bod_rst () , self . pden_bod_intr () , self . pden_vd2_ana () , self . pden_adc0 () , self . pden_sramx () , self . pden_sram0 () , self . pden_sram1_2_3 () , self . pden_usb_ram () , self . pden_rom () , self . pden_vdda () , self . pden_wdt_osc () , self . pden_usb0_phy () , self . pden_sys_pll () , self . pden_vrefp () , self . pden_vd3 () , self . pden_vd4 () , self . pden_vd5 () , self . pden_vd6 ())
    }
}
#[doc = "Sleep configuration register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pdsleepcfg1(pub u32);
impl Pdsleepcfg1 {
    #[doc = "USB1 high speed PHY (also, enable/disable bit 28 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_usb1_phy(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "USB1 high speed PHY (also, enable/disable bit 28 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_usb1_phy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "USB PLL (PLL1) power (also, enable/disable bit 26 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_usb1_pll(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "USB PLL (PLL1) power (also, enable/disable bit 26 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_usb1_pll(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Audio PLL (PLL2) power and fractional divider (also, enable/disable bit 26 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_aud_pll(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Audio PLL (PLL2) power and fractional divider (also, enable/disable bit 26 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_aud_pll(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "System Oscillator Power (also, enable/disable bit 9 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_sysosc(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "System Oscillator Power (also, enable/disable bit 9 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_sysosc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "EEPROM power (also, enable/disable bit 29 in PDRUNCFG0 register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_eeprom(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "EEPROM power (also, enable/disable bit 29 in PDRUNCFG0 register)."]
    #[inline(always)]
    pub const fn set_pden_eeprom(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Random Number Generator Power."]
    #[must_use]
    #[inline(always)]
    pub const fn pden_rng(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Random Number Generator Power."]
    #[inline(always)]
    pub const fn set_pden_rng(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Pdsleepcfg1 {
    #[inline(always)]
    fn default() -> Pdsleepcfg1 {
        Pdsleepcfg1(0)
    }
}
impl core::fmt::Debug for Pdsleepcfg1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pdsleepcfg1")
            .field("pden_usb1_phy", &self.pden_usb1_phy())
            .field("pden_usb1_pll", &self.pden_usb1_pll())
            .field("pden_aud_pll", &self.pden_aud_pll())
            .field("pden_sysosc", &self.pden_sysosc())
            .field("pden_eeprom", &self.pden_eeprom())
            .field("pden_rng", &self.pden_rng())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pdsleepcfg1 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pdsleepcfg1 {{ pden_usb1_phy: {=bool:?}, pden_usb1_pll: {=bool:?}, pden_aud_pll: {=bool:?}, pden_sysosc: {=bool:?}, pden_eeprom: {=bool:?}, pden_rng: {=bool:?} }}" , self . pden_usb1_phy () , self . pden_usb1_pll () , self . pden_aud_pll () , self . pden_sysosc () , self . pden_eeprom () , self . pden_rng ())
    }
}
#[doc = "Peripheral reset control n."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Presetctrl0(pub u32);
impl Presetctrl0 {
    #[doc = "Flash controller reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn flash_rst(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Flash controller reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_flash_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Flash accelerator reset control. Note that the FMC must not be reset while executing from flash, and must be reconfigured after reset. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn fmc_rst(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Flash accelerator reset control. Note that the FMC must not be reset while executing from flash, and must be reconfigured after reset. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_fmc_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "EEPROM reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn eeprom_rst(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "EEPROM reset control."]
    #[inline(always)]
    pub const fn set_eeprom_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "SPIFI reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn spifi_rst(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "SPIFI reset control."]
    #[inline(always)]
    pub const fn set_spifi_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Input mux reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn mux_rst(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Input mux reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_mux_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "IOCON reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn iocon_rst(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "IOCON reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_iocon_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "GPIO0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn gpio0_rst(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "GPIO0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_gpio0_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "GPIO1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn gpio1_rst(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "GPIO1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_gpio1_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "GPIO2 reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn gpio2_rst(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "GPIO2 reset control."]
    #[inline(always)]
    pub const fn set_gpio2_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "GPIO3 reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn gpio3_rst(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "GPIO3 reset control."]
    #[inline(always)]
    pub const fn set_gpio3_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Pin interrupt (PINT) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn pint_rst(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Pin interrupt (PINT) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_pint_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Grouped interrupt (GINT) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn gint_rst(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Grouped interrupt (GINT) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_gint_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "DMA0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn dma0_rst(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "DMA0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_dma0_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "CRC generator reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn crc_rst(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "CRC generator reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_crc_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Watchdog timer reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn wwdt_rst(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Watchdog timer reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_wwdt_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "ADC0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn adc0_rst(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "ADC0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_adc0_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
}
impl Default for Presetctrl0 {
    #[inline(always)]
    fn default() -> Presetctrl0 {
        Presetctrl0(0)
    }
}
impl core::fmt::Debug for Presetctrl0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Presetctrl0")
            .field("flash_rst", &self.flash_rst())
            .field("fmc_rst", &self.fmc_rst())
            .field("eeprom_rst", &self.eeprom_rst())
            .field("spifi_rst", &self.spifi_rst())
            .field("mux_rst", &self.mux_rst())
            .field("iocon_rst", &self.iocon_rst())
            .field("gpio0_rst", &self.gpio0_rst())
            .field("gpio1_rst", &self.gpio1_rst())
            .field("gpio2_rst", &self.gpio2_rst())
            .field("gpio3_rst", &self.gpio3_rst())
            .field("pint_rst", &self.pint_rst())
            .field("gint_rst", &self.gint_rst())
            .field("dma0_rst", &self.dma0_rst())
            .field("crc_rst", &self.crc_rst())
            .field("wwdt_rst", &self.wwdt_rst())
            .field("adc0_rst", &self.adc0_rst())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Presetctrl0 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Presetctrl0 {{ flash_rst: {=bool:?}, fmc_rst: {=bool:?}, eeprom_rst: {=bool:?}, spifi_rst: {=bool:?}, mux_rst: {=bool:?}, iocon_rst: {=bool:?}, gpio0_rst: {=bool:?}, gpio1_rst: {=bool:?}, gpio2_rst: {=bool:?}, gpio3_rst: {=bool:?}, pint_rst: {=bool:?}, gint_rst: {=bool:?}, dma0_rst: {=bool:?}, crc_rst: {=bool:?}, wwdt_rst: {=bool:?}, adc0_rst: {=bool:?} }}" , self . flash_rst () , self . fmc_rst () , self . eeprom_rst () , self . spifi_rst () , self . mux_rst () , self . iocon_rst () , self . gpio0_rst () , self . gpio1_rst () , self . gpio2_rst () , self . gpio3_rst () , self . pint_rst () , self . gint_rst () , self . dma0_rst () , self . crc_rst () , self . wwdt_rst () , self . adc0_rst ())
    }
}
#[doc = "Peripheral reset control n."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Presetctrl1(pub u32);
impl Presetctrl1 {
    #[doc = "Multi-rate timer (MRT) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn mrt_rst(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Multi-rate timer (MRT) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_mrt_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "State configurable timer 0 (SCT0) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn sct0_rst(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "State configurable timer 0 (SCT0) reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_sct0_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "0 = Clear reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn mcan0_rst(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "0 = Clear reset to this function."]
    #[inline(always)]
    pub const fn set_mcan0_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "0 = Clear reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn mcan1_rst(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "0 = Clear reset to this function."]
    #[inline(always)]
    pub const fn set_mcan1_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Micro-tick Timer reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn utick_rst(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Micro-tick Timer reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_utick_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Flexcomm 0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn fc0_rst(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm 0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_fc0_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Flexcomm 1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn fc1_rst(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm 1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_fc1_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Flexcomm 2 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn fc2_rst(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm 2 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_fc2_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Flexcomm 3 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn fc3_rst(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm 3 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_fc3_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Flexcomm 4 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn fc4_rst(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm 4 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_fc4_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Flexcomm 5 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn fc5_rst(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm 5 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_fc5_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Flexcomm 6 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn fc6_rst(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm 6 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_fc6_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Flexcomm 7 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn fc7_rst(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm 7 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_fc7_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Digital microphone interface reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn dmic_rst(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Digital microphone interface reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_dmic_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "CTIMER2 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn ctimer2_rst(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "CTIMER2 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_ctimer2_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "USB0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn usb0d_rst(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "USB0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_usb0d_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "CTIMER0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn ctimer0_rst(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "CTIMER0 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_ctimer0_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "CTIMER1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn ctimer1_rst(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "CTIMER1 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_ctimer1_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
}
impl Default for Presetctrl1 {
    #[inline(always)]
    fn default() -> Presetctrl1 {
        Presetctrl1(0)
    }
}
impl core::fmt::Debug for Presetctrl1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Presetctrl1")
            .field("mrt_rst", &self.mrt_rst())
            .field("sct0_rst", &self.sct0_rst())
            .field("mcan0_rst", &self.mcan0_rst())
            .field("mcan1_rst", &self.mcan1_rst())
            .field("utick_rst", &self.utick_rst())
            .field("fc0_rst", &self.fc0_rst())
            .field("fc1_rst", &self.fc1_rst())
            .field("fc2_rst", &self.fc2_rst())
            .field("fc3_rst", &self.fc3_rst())
            .field("fc4_rst", &self.fc4_rst())
            .field("fc5_rst", &self.fc5_rst())
            .field("fc6_rst", &self.fc6_rst())
            .field("fc7_rst", &self.fc7_rst())
            .field("dmic_rst", &self.dmic_rst())
            .field("ctimer2_rst", &self.ctimer2_rst())
            .field("usb0d_rst", &self.usb0d_rst())
            .field("ctimer0_rst", &self.ctimer0_rst())
            .field("ctimer1_rst", &self.ctimer1_rst())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Presetctrl1 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Presetctrl1 {{ mrt_rst: {=bool:?}, sct0_rst: {=bool:?}, mcan0_rst: {=bool:?}, mcan1_rst: {=bool:?}, utick_rst: {=bool:?}, fc0_rst: {=bool:?}, fc1_rst: {=bool:?}, fc2_rst: {=bool:?}, fc3_rst: {=bool:?}, fc4_rst: {=bool:?}, fc5_rst: {=bool:?}, fc6_rst: {=bool:?}, fc7_rst: {=bool:?}, dmic_rst: {=bool:?}, ctimer2_rst: {=bool:?}, usb0d_rst: {=bool:?}, ctimer0_rst: {=bool:?}, ctimer1_rst: {=bool:?} }}" , self . mrt_rst () , self . sct0_rst () , self . mcan0_rst () , self . mcan1_rst () , self . utick_rst () , self . fc0_rst () , self . fc1_rst () , self . fc2_rst () , self . fc3_rst () , self . fc4_rst () , self . fc5_rst () , self . fc6_rst () , self . fc7_rst () , self . dmic_rst () , self . ctimer2_rst () , self . usb0d_rst () , self . ctimer0_rst () , self . ctimer1_rst ())
    }
}
#[doc = "Peripheral reset control n."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Presetctrl2(pub u32);
impl Presetctrl2 {
    #[doc = "LCD reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn lcd_rst(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "LCD reset control."]
    #[inline(always)]
    pub const fn set_lcd_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "SDIO reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn sdio_rst(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "SDIO reset control."]
    #[inline(always)]
    pub const fn set_sdio_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "USB1 Host reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn usb1h_rst(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "USB1 Host reset control."]
    #[inline(always)]
    pub const fn set_usb1h_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "USB1 Device reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn usb1d_rst(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "USB1 Device reset control."]
    #[inline(always)]
    pub const fn set_usb1d_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "USB1 RAM reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn usb1ram_rst(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "USB1 RAM reset control."]
    #[inline(always)]
    pub const fn set_usb1ram_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "EMC reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn emc_reset(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "EMC reset control."]
    #[inline(always)]
    pub const fn set_emc_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Ethernet reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn eth_rst(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Ethernet reset control."]
    #[inline(always)]
    pub const fn set_eth_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "GPIO4 reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn gpio4_rst(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "GPIO4 reset control."]
    #[inline(always)]
    pub const fn set_gpio4_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "GPIO5 reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn gpio5_rst(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "GPIO5 reset control."]
    #[inline(always)]
    pub const fn set_gpio5_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "AES reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn aes_rst(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "AES reset control."]
    #[inline(always)]
    pub const fn set_aes_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "OTP reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn otp_rst(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "OTP reset control."]
    #[inline(always)]
    pub const fn set_otp_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "RNG reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn rng_rst(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "RNG reset control."]
    #[inline(always)]
    pub const fn set_rng_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Flexcomm 8 reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn fc8_rst(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm 8 reset control."]
    #[inline(always)]
    pub const fn set_fc8_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Flexcomm 9 reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn fc9_rst(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm 9 reset control."]
    #[inline(always)]
    pub const fn set_fc9_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "USB0 HOST master reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn usb0hmr_rst(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "USB0 HOST master reset control."]
    #[inline(always)]
    pub const fn set_usb0hmr_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "USB0 HOST slave reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn usb0hsl_rst(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "USB0 HOST slave reset control."]
    #[inline(always)]
    pub const fn set_usb0hsl_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "SHA reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn sha_rst(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "SHA reset control."]
    #[inline(always)]
    pub const fn set_sha_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Smart card 0 reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn sc0_rst(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Smart card 0 reset control."]
    #[inline(always)]
    pub const fn set_sc0_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Smart card 1 reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn sc1_rst(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Smart card 1 reset control."]
    #[inline(always)]
    pub const fn set_sc1_rst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
}
impl Default for Presetctrl2 {
    #[inline(always)]
    fn default() -> Presetctrl2 {
        Presetctrl2(0)
    }
}
impl core::fmt::Debug for Presetctrl2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Presetctrl2")
            .field("lcd_rst", &self.lcd_rst())
            .field("sdio_rst", &self.sdio_rst())
            .field("usb1h_rst", &self.usb1h_rst())
            .field("usb1d_rst", &self.usb1d_rst())
            .field("usb1ram_rst", &self.usb1ram_rst())
            .field("emc_reset", &self.emc_reset())
            .field("eth_rst", &self.eth_rst())
            .field("gpio4_rst", &self.gpio4_rst())
            .field("gpio5_rst", &self.gpio5_rst())
            .field("aes_rst", &self.aes_rst())
            .field("otp_rst", &self.otp_rst())
            .field("rng_rst", &self.rng_rst())
            .field("fc8_rst", &self.fc8_rst())
            .field("fc9_rst", &self.fc9_rst())
            .field("usb0hmr_rst", &self.usb0hmr_rst())
            .field("usb0hsl_rst", &self.usb0hsl_rst())
            .field("sha_rst", &self.sha_rst())
            .field("sc0_rst", &self.sc0_rst())
            .field("sc1_rst", &self.sc1_rst())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Presetctrl2 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Presetctrl2 {{ lcd_rst: {=bool:?}, sdio_rst: {=bool:?}, usb1h_rst: {=bool:?}, usb1d_rst: {=bool:?}, usb1ram_rst: {=bool:?}, emc_reset: {=bool:?}, eth_rst: {=bool:?}, gpio4_rst: {=bool:?}, gpio5_rst: {=bool:?}, aes_rst: {=bool:?}, otp_rst: {=bool:?}, rng_rst: {=bool:?}, fc8_rst: {=bool:?}, fc9_rst: {=bool:?}, usb0hmr_rst: {=bool:?}, usb0hsl_rst: {=bool:?}, sha_rst: {=bool:?}, sc0_rst: {=bool:?}, sc1_rst: {=bool:?} }}" , self . lcd_rst () , self . sdio_rst () , self . usb1h_rst () , self . usb1d_rst () , self . usb1ram_rst () , self . emc_reset () , self . eth_rst () , self . gpio4_rst () , self . gpio5_rst () , self . aes_rst () , self . otp_rst () , self . rng_rst () , self . fc8_rst () , self . fc9_rst () , self . usb0hmr_rst () , self . usb0hsl_rst () , self . sha_rst () , self . sc0_rst () , self . sc1_rst ())
    }
}
#[doc = "RTC oscillator 32 kHz output control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rtcoscctrl(pub u32);
impl Rtcoscctrl {
    #[doc = "RTC 32 kHz clock enable."]
    #[must_use]
    #[inline(always)]
    pub const fn en(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "RTC 32 kHz clock enable."]
    #[inline(always)]
    pub const fn set_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
}
impl Default for Rtcoscctrl {
    #[inline(always)]
    fn default() -> Rtcoscctrl {
        Rtcoscctrl(0)
    }
}
impl core::fmt::Debug for Rtcoscctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rtcoscctrl")
            .field("en", &self.en())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rtcoscctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Rtcoscctrl {{ en: {=bool:?} }}", self.en())
    }
}
#[doc = "Smartcard0 clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sc0clkdiv(pub u32);
impl Sc0clkdiv {
    #[doc = "Clock divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Sc0clkdiv {
    #[inline(always)]
    fn default() -> Sc0clkdiv {
        Sc0clkdiv(0)
    }
}
impl core::fmt::Debug for Sc0clkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sc0clkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sc0clkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sc0clkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reset(),
            self.halt(),
            self.reqflag()
        )
    }
}
#[doc = "Smartcard1 clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sc1clkdiv(pub u32);
impl Sc1clkdiv {
    #[doc = "Clock divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Sc1clkdiv {
    #[inline(always)]
    fn default() -> Sc1clkdiv {
        Sc1clkdiv(0)
    }
}
impl core::fmt::Debug for Sc1clkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sc1clkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sc1clkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sc1clkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reset(),
            self.halt(),
            self.reqflag()
        )
    }
}
#[doc = "SCT/PWM clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sctclkdiv(pub u32);
impl Sctclkdiv {
    #[doc = "Clock divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Sctclkdiv {
    #[inline(always)]
    fn default() -> Sctclkdiv {
        Sctclkdiv(0)
    }
}
impl core::fmt::Debug for Sctclkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sctclkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sctclkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sctclkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reset(),
            self.halt(),
            self.reqflag()
        )
    }
}
#[doc = "SCTimer/PWM clock source select."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sctclksel(pub u32);
impl Sctclksel {
    #[doc = "SCT clock source select."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::SctclkselSel {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::SctclkselSel::from_bits(val as u8)
    }
    #[doc = "SCT clock source select."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::SctclkselSel) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
}
impl Default for Sctclksel {
    #[inline(always)]
    fn default() -> Sctclksel {
        Sctclksel(0)
    }
}
impl core::fmt::Debug for Sctclksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sctclksel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sctclksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Sctclksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "SDIO CCLKIN phase and delay control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sdioclkctrl(pub u32);
impl Sdioclkctrl {
    #[doc = "Programmable delay value by which cclk_in_drv is phase-shifted with regard to cclk_in."]
    #[must_use]
    #[inline(always)]
    pub const fn cclk_drv_phase(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x03;
        val as u8
    }
    #[doc = "Programmable delay value by which cclk_in_drv is phase-shifted with regard to cclk_in."]
    #[inline(always)]
    pub const fn set_cclk_drv_phase(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
    }
    #[doc = "Programmable delay value by which cclk_in_sample is delayed with regard to cclk_in."]
    #[must_use]
    #[inline(always)]
    pub const fn cclk_sample_phase(&self) -> u8 {
        let val = (self.0 >> 2usize) & 0x03;
        val as u8
    }
    #[doc = "Programmable delay value by which cclk_in_sample is delayed with regard to cclk_in."]
    #[inline(always)]
    pub const fn set_cclk_sample_phase(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val as u32) & 0x03) << 2usize);
    }
    #[doc = "sdio_clk by 2, before feeding into ccl_in, cclk_in_sample, and cclk_in_drv."]
    #[must_use]
    #[inline(always)]
    pub const fn phase_active(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "sdio_clk by 2, before feeding into ccl_in, cclk_in_sample, and cclk_in_drv."]
    #[inline(always)]
    pub const fn set_phase_active(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Programmable delay value by which cclk_in_drv is delayed with regard to cclk_in."]
    #[must_use]
    #[inline(always)]
    pub const fn cclk_drv_delay(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x1f;
        val as u8
    }
    #[doc = "Programmable delay value by which cclk_in_drv is delayed with regard to cclk_in."]
    #[inline(always)]
    pub const fn set_cclk_drv_delay(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 16usize)) | (((val as u32) & 0x1f) << 16usize);
    }
    #[doc = "Enables drive delay, as controlled by the CCLK_DRV_DELAY field."]
    #[must_use]
    #[inline(always)]
    pub const fn cclk_drv_delay_active(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "Enables drive delay, as controlled by the CCLK_DRV_DELAY field."]
    #[inline(always)]
    pub const fn set_cclk_drv_delay_active(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "Programmable delay value by which cclk_in_sample is delayed with regard to cclk_in."]
    #[must_use]
    #[inline(always)]
    pub const fn cclk_sample_delay(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0x1f;
        val as u8
    }
    #[doc = "Programmable delay value by which cclk_in_sample is delayed with regard to cclk_in."]
    #[inline(always)]
    pub const fn set_cclk_sample_delay(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 24usize)) | (((val as u32) & 0x1f) << 24usize);
    }
    #[doc = "Enables sample delay, as controlled by the CCLK_SAMPLE_DELAY field."]
    #[must_use]
    #[inline(always)]
    pub const fn cclk_sample_delay_active(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Enables sample delay, as controlled by the CCLK_SAMPLE_DELAY field."]
    #[inline(always)]
    pub const fn set_cclk_sample_delay_active(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Sdioclkctrl {
    #[inline(always)]
    fn default() -> Sdioclkctrl {
        Sdioclkctrl(0)
    }
}
impl core::fmt::Debug for Sdioclkctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sdioclkctrl")
            .field("cclk_drv_phase", &self.cclk_drv_phase())
            .field("cclk_sample_phase", &self.cclk_sample_phase())
            .field("phase_active", &self.phase_active())
            .field("cclk_drv_delay", &self.cclk_drv_delay())
            .field("cclk_drv_delay_active", &self.cclk_drv_delay_active())
            .field("cclk_sample_delay", &self.cclk_sample_delay())
            .field("cclk_sample_delay_active", &self.cclk_sample_delay_active())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sdioclkctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Sdioclkctrl {{ cclk_drv_phase: {=u8:?}, cclk_sample_phase: {=u8:?}, phase_active: {=bool:?}, cclk_drv_delay: {=u8:?}, cclk_drv_delay_active: {=bool:?}, cclk_sample_delay: {=u8:?}, cclk_sample_delay_active: {=bool:?} }}" , self . cclk_drv_phase () , self . cclk_sample_phase () , self . phase_active () , self . cclk_drv_delay () , self . cclk_drv_delay_active () , self . cclk_sample_delay () , self . cclk_sample_delay_active ())
    }
}
#[doc = "SDIO clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sdioclkdiv(pub u32);
impl Sdioclkdiv {
    #[doc = "Clock divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Sdioclkdiv {
    #[inline(always)]
    fn default() -> Sdioclkdiv {
        Sdioclkdiv(0)
    }
}
impl core::fmt::Debug for Sdioclkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sdioclkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sdioclkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sdioclkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reset(),
            self.halt(),
            self.reqflag()
        )
    }
}
#[doc = "SDIO clock source select."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sdioclksel(pub u32);
impl Sdioclksel {
    #[doc = "SDIO clock source select."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::SdioclkselSel {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::SdioclkselSel::from_bits(val as u8)
    }
    #[doc = "SDIO clock source select."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::SdioclkselSel) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
}
impl Default for Sdioclksel {
    #[inline(always)]
    fn default() -> Sdioclksel {
        Sdioclksel(0)
    }
}
impl core::fmt::Debug for Sdioclksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sdioclksel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sdioclksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Sdioclksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "SPIFI clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Spificlkdiv(pub u32);
impl Spificlkdiv {
    #[doc = "Clock divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter. Can be used to make sure a new divider value is used right away rather than completing the previous count."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter. Can be used to make sure a new divider value is used right away rather than completing the previous count."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter. The intent is to allow the divider clock source to be changed without the risk of a glitch at the output."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter. The intent is to allow the divider clock source to be changed without the risk of a glitch at the output."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Spificlkdiv {
    #[inline(always)]
    fn default() -> Spificlkdiv {
        Spificlkdiv(0)
    }
}
impl core::fmt::Debug for Spificlkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Spificlkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Spificlkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Spificlkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reset(),
            self.halt(),
            self.reqflag()
        )
    }
}
#[doc = "SPIFI clock source select."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Spificlksel(pub u32);
impl Spificlksel {
    #[doc = "System PLL clock source selection."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::SpificlkselSel {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::SpificlkselSel::from_bits(val as u8)
    }
    #[doc = "System PLL clock source selection."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::SpificlkselSel) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
}
impl Default for Spificlksel {
    #[inline(always)]
    fn default() -> Spificlksel {
        Spificlksel(0)
    }
}
impl core::fmt::Debug for Spificlksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Spificlksel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Spificlksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Spificlksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "Start logic 0 wake-up enable register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Starter0(pub u32);
impl Starter0 {
    #[doc = "WWDT and BOD interrupt wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn wdt_bod(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "WWDT and BOD interrupt wake-up."]
    #[inline(always)]
    pub const fn set_wdt_bod(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "DMA wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn dma(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "DMA wake-up."]
    #[inline(always)]
    pub const fn set_dma(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Group interrupt 0 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn gint0(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Group interrupt 0 wake-up."]
    #[inline(always)]
    pub const fn set_gint0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Group interrupt 1 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn gint1(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Group interrupt 1 wake-up."]
    #[inline(always)]
    pub const fn set_gint1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "GPIO pin interrupt 0 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn pin_int0(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "GPIO pin interrupt 0 wake-up."]
    #[inline(always)]
    pub const fn set_pin_int0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "GPIO pin interrupt 1 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn pin_int1(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "GPIO pin interrupt 1 wake-up."]
    #[inline(always)]
    pub const fn set_pin_int1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "GPIO pin interrupt 2 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn pin_int2(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "GPIO pin interrupt 2 wake-up."]
    #[inline(always)]
    pub const fn set_pin_int2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "GPIO pin interrupt 3 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn pin_int3(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "GPIO pin interrupt 3 wake-up."]
    #[inline(always)]
    pub const fn set_pin_int3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Micro-tick Timer wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn utick(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Micro-tick Timer wake-up."]
    #[inline(always)]
    pub const fn set_utick(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Multi-Rate Timer wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn mrt(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Multi-Rate Timer wake-up."]
    #[inline(always)]
    pub const fn set_mrt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Standard counter/timer CTIMER0 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn ctimer0(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Standard counter/timer CTIMER0 wake-up."]
    #[inline(always)]
    pub const fn set_ctimer0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Standard counter/timer CTIMER1 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn ctimer1(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Standard counter/timer CTIMER1 wake-up."]
    #[inline(always)]
    pub const fn set_ctimer1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "SCT0 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn sct0(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "SCT0 wake-up."]
    #[inline(always)]
    pub const fn set_sct0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Standard counter/timer CTIMER3 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn ctimer3(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Standard counter/timer CTIMER3 wake-up."]
    #[inline(always)]
    pub const fn set_ctimer3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Flexcomm0 peripheral interrupt wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm0(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm0 peripheral interrupt wake-up."]
    #[inline(always)]
    pub const fn set_flexcomm0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Flexcomm1 peripheral interrupt wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm1(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm1 peripheral interrupt wake-up."]
    #[inline(always)]
    pub const fn set_flexcomm1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Flexcomm2 peripheral interrupt wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm2(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm2 peripheral interrupt wake-up."]
    #[inline(always)]
    pub const fn set_flexcomm2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Flexcomm3 peripheral interrupt wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm3(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm3 peripheral interrupt wake-up."]
    #[inline(always)]
    pub const fn set_flexcomm3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Flexcomm4 peripheral interrupt wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm4(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm4 peripheral interrupt wake-up."]
    #[inline(always)]
    pub const fn set_flexcomm4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Flexcomm5 peripheral interrupt wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm5(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm5 peripheral interrupt wake-up."]
    #[inline(always)]
    pub const fn set_flexcomm5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Flexcomm6 peripheral interrupt wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm6(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm6 peripheral interrupt wake-up."]
    #[inline(always)]
    pub const fn set_flexcomm6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Flexcomm7 peripheral interrupt wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm7(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm7 peripheral interrupt wake-up."]
    #[inline(always)]
    pub const fn set_flexcomm7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "ADC0 sequence A interrupt wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn adc0_seqa(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "ADC0 sequence A interrupt wake-up."]
    #[inline(always)]
    pub const fn set_adc0_seqa(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "ADC0 sequence B interrupt wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn adc0_seqb(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "ADC0 sequence B interrupt wake-up."]
    #[inline(always)]
    pub const fn set_adc0_seqb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "ADC0 threshold and error interrupt wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn adc0_thcmp(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "ADC0 threshold and error interrupt wake-up."]
    #[inline(always)]
    pub const fn set_adc0_thcmp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Digital microphone interrupt wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn dmic(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Digital microphone interrupt wake-up."]
    #[inline(always)]
    pub const fn set_dmic(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Hardware voice activity detect interrupt wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn hwvad(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Hardware voice activity detect interrupt wake-up."]
    #[inline(always)]
    pub const fn set_hwvad(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "USB activity interrupt wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn usb0_needclk(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "USB activity interrupt wake-up."]
    #[inline(always)]
    pub const fn set_usb0_needclk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "USB function interrupt wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn usb0(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "USB function interrupt wake-up."]
    #[inline(always)]
    pub const fn set_usb0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "RTC interrupt alarm and wake-up timer."]
    #[must_use]
    #[inline(always)]
    pub const fn rtc(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "RTC interrupt alarm and wake-up timer."]
    #[inline(always)]
    pub const fn set_rtc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
}
impl Default for Starter0 {
    #[inline(always)]
    fn default() -> Starter0 {
        Starter0(0)
    }
}
impl core::fmt::Debug for Starter0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Starter0")
            .field("wdt_bod", &self.wdt_bod())
            .field("dma", &self.dma())
            .field("gint0", &self.gint0())
            .field("gint1", &self.gint1())
            .field("pin_int0", &self.pin_int0())
            .field("pin_int1", &self.pin_int1())
            .field("pin_int2", &self.pin_int2())
            .field("pin_int3", &self.pin_int3())
            .field("utick", &self.utick())
            .field("mrt", &self.mrt())
            .field("ctimer0", &self.ctimer0())
            .field("ctimer1", &self.ctimer1())
            .field("sct0", &self.sct0())
            .field("ctimer3", &self.ctimer3())
            .field("flexcomm0", &self.flexcomm0())
            .field("flexcomm1", &self.flexcomm1())
            .field("flexcomm2", &self.flexcomm2())
            .field("flexcomm3", &self.flexcomm3())
            .field("flexcomm4", &self.flexcomm4())
            .field("flexcomm5", &self.flexcomm5())
            .field("flexcomm6", &self.flexcomm6())
            .field("flexcomm7", &self.flexcomm7())
            .field("adc0_seqa", &self.adc0_seqa())
            .field("adc0_seqb", &self.adc0_seqb())
            .field("adc0_thcmp", &self.adc0_thcmp())
            .field("dmic", &self.dmic())
            .field("hwvad", &self.hwvad())
            .field("usb0_needclk", &self.usb0_needclk())
            .field("usb0", &self.usb0())
            .field("rtc", &self.rtc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Starter0 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Starter0 {{ wdt_bod: {=bool:?}, dma: {=bool:?}, gint0: {=bool:?}, gint1: {=bool:?}, pin_int0: {=bool:?}, pin_int1: {=bool:?}, pin_int2: {=bool:?}, pin_int3: {=bool:?}, utick: {=bool:?}, mrt: {=bool:?}, ctimer0: {=bool:?}, ctimer1: {=bool:?}, sct0: {=bool:?}, ctimer3: {=bool:?}, flexcomm0: {=bool:?}, flexcomm1: {=bool:?}, flexcomm2: {=bool:?}, flexcomm3: {=bool:?}, flexcomm4: {=bool:?}, flexcomm5: {=bool:?}, flexcomm6: {=bool:?}, flexcomm7: {=bool:?}, adc0_seqa: {=bool:?}, adc0_seqb: {=bool:?}, adc0_thcmp: {=bool:?}, dmic: {=bool:?}, hwvad: {=bool:?}, usb0_needclk: {=bool:?}, usb0: {=bool:?}, rtc: {=bool:?} }}" , self . wdt_bod () , self . dma () , self . gint0 () , self . gint1 () , self . pin_int0 () , self . pin_int1 () , self . pin_int2 () , self . pin_int3 () , self . utick () , self . mrt () , self . ctimer0 () , self . ctimer1 () , self . sct0 () , self . ctimer3 () , self . flexcomm0 () , self . flexcomm1 () , self . flexcomm2 () , self . flexcomm3 () , self . flexcomm4 () , self . flexcomm5 () , self . flexcomm6 () , self . flexcomm7 () , self . adc0_seqa () , self . adc0_seqb () , self . adc0_thcmp () , self . dmic () , self . hwvad () , self . usb0_needclk () , self . usb0 () , self . rtc ())
    }
}
#[doc = "Start logic 0 wake-up enable register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Starter1(pub u32);
impl Starter1 {
    #[doc = "GPIO pin interrupt 4 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn pint4(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "GPIO pin interrupt 4 wake-up."]
    #[inline(always)]
    pub const fn set_pint4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "GPIO pin interrupt 5 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn pint5(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "GPIO pin interrupt 5 wake-up."]
    #[inline(always)]
    pub const fn set_pint5(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "GPIO pin interrupt 6 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn pint6(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "GPIO pin interrupt 6 wake-up."]
    #[inline(always)]
    pub const fn set_pint6(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "GPIO pin interrupt 7 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn pint7(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "GPIO pin interrupt 7 wake-up."]
    #[inline(always)]
    pub const fn set_pint7(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Standard counter/timer CTIMER2 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn ctimer2(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Standard counter/timer CTIMER2 wake-up."]
    #[inline(always)]
    pub const fn set_ctimer2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Standard counter/timer CTIMER4 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn ctimer4(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Standard counter/timer CTIMER4 wake-up."]
    #[inline(always)]
    pub const fn set_ctimer4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "SPIFI interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn spifi(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "SPIFI interrupt wake-up. 0 = Wake-up disabled. 1 = Wake-up enabled."]
    #[inline(always)]
    pub const fn set_spifi(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Flexcomm Interface 8 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm8(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm Interface 8 wake-up."]
    #[inline(always)]
    pub const fn set_flexcomm8(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Flexcomm Interface 9 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn flexcomm9(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Flexcomm Interface 9 wake-up."]
    #[inline(always)]
    pub const fn set_flexcomm9(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "USB 1 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn usb1(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "USB 1 wake-up."]
    #[inline(always)]
    pub const fn set_usb1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "USB 1 activity wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn usb1_act(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "USB 1 activity wake-up."]
    #[inline(always)]
    pub const fn set_usb1_act(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Ethernet."]
    #[must_use]
    #[inline(always)]
    pub const fn enet_int1(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Ethernet."]
    #[inline(always)]
    pub const fn set_enet_int1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Ethernet."]
    #[must_use]
    #[inline(always)]
    pub const fn enet_int2(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Ethernet."]
    #[inline(always)]
    pub const fn set_enet_int2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Ethernet."]
    #[must_use]
    #[inline(always)]
    pub const fn enet_int0(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Ethernet."]
    #[inline(always)]
    pub const fn set_enet_int0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Smart card 0 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn smartcard0(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "Smart card 0 wake-up."]
    #[inline(always)]
    pub const fn set_smartcard0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "Smart card 1 wake-up."]
    #[must_use]
    #[inline(always)]
    pub const fn smartcard1(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Smart card 1 wake-up."]
    #[inline(always)]
    pub const fn set_smartcard1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
}
impl Default for Starter1 {
    #[inline(always)]
    fn default() -> Starter1 {
        Starter1(0)
    }
}
impl core::fmt::Debug for Starter1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Starter1")
            .field("pint4", &self.pint4())
            .field("pint5", &self.pint5())
            .field("pint6", &self.pint6())
            .field("pint7", &self.pint7())
            .field("ctimer2", &self.ctimer2())
            .field("ctimer4", &self.ctimer4())
            .field("spifi", &self.spifi())
            .field("flexcomm8", &self.flexcomm8())
            .field("flexcomm9", &self.flexcomm9())
            .field("usb1", &self.usb1())
            .field("usb1_act", &self.usb1_act())
            .field("enet_int1", &self.enet_int1())
            .field("enet_int2", &self.enet_int2())
            .field("enet_int0", &self.enet_int0())
            .field("smartcard0", &self.smartcard0())
            .field("smartcard1", &self.smartcard1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Starter1 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Starter1 {{ pint4: {=bool:?}, pint5: {=bool:?}, pint6: {=bool:?}, pint7: {=bool:?}, ctimer2: {=bool:?}, ctimer4: {=bool:?}, spifi: {=bool:?}, flexcomm8: {=bool:?}, flexcomm9: {=bool:?}, usb1: {=bool:?}, usb1_act: {=bool:?}, enet_int1: {=bool:?}, enet_int2: {=bool:?}, enet_int0: {=bool:?}, smartcard0: {=bool:?}, smartcard1: {=bool:?} }}" , self . pint4 () , self . pint5 () , self . pint6 () , self . pint7 () , self . ctimer2 () , self . ctimer4 () , self . spifi () , self . flexcomm8 () , self . flexcomm9 () , self . usb1 () , self . usb1_act () , self . enet_int1 () , self . enet_int2 () , self . enet_int0 () , self . smartcard0 () , self . smartcard1 ())
    }
}
#[doc = "System oscillator control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sysoscctrl(pub u32);
impl Sysoscctrl {
    #[doc = "Bypass system oscillator."]
    #[must_use]
    #[inline(always)]
    pub const fn bypass(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Bypass system oscillator."]
    #[inline(always)]
    pub const fn set_bypass(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Determines frequency range for system oscillator."]
    #[must_use]
    #[inline(always)]
    pub const fn freqrange(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Determines frequency range for system oscillator."]
    #[inline(always)]
    pub const fn set_freqrange(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
}
impl Default for Sysoscctrl {
    #[inline(always)]
    fn default() -> Sysoscctrl {
        Sysoscctrl(0)
    }
}
impl core::fmt::Debug for Sysoscctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sysoscctrl")
            .field("bypass", &self.bypass())
            .field("freqrange", &self.freqrange())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sysoscctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sysoscctrl {{ bypass: {=bool:?}, freqrange: {=bool:?} }}",
            self.bypass(),
            self.freqrange()
        )
    }
}
#[doc = "PLL clock source select."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Syspllclksel(pub u32);
impl Syspllclksel {
    #[doc = "System PLL clock source selection."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::SyspllclkselSel {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::SyspllclkselSel::from_bits(val as u8)
    }
    #[doc = "System PLL clock source selection."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::SyspllclkselSel) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
}
impl Default for Syspllclksel {
    #[inline(always)]
    fn default() -> Syspllclksel {
        Syspllclksel(0)
    }
}
impl core::fmt::Debug for Syspllclksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Syspllclksel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Syspllclksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Syspllclksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "System PLL control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Syspllctrl(pub u32);
impl Syspllctrl {
    #[doc = "Bandwidth select R value."]
    #[must_use]
    #[inline(always)]
    pub const fn selr(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Bandwidth select R value."]
    #[inline(always)]
    pub const fn set_selr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Bandwidth select I value."]
    #[must_use]
    #[inline(always)]
    pub const fn seli(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x3f;
        val as u8
    }
    #[doc = "Bandwidth select I value."]
    #[inline(always)]
    pub const fn set_seli(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 4usize)) | (((val as u32) & 0x3f) << 4usize);
    }
    #[doc = "Bandwidth select P value."]
    #[must_use]
    #[inline(always)]
    pub const fn selp(&self) -> u8 {
        let val = (self.0 >> 10usize) & 0x1f;
        val as u8
    }
    #[doc = "Bandwidth select P value."]
    #[inline(always)]
    pub const fn set_selp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 10usize)) | (((val as u32) & 0x1f) << 10usize);
    }
    #[doc = "PLL bypass control."]
    #[must_use]
    #[inline(always)]
    pub const fn bypass(&self) -> super::vals::SyspllctrlBypass {
        let val = (self.0 >> 15usize) & 0x01;
        super::vals::SyspllctrlBypass::from_bits(val as u8)
    }
    #[doc = "PLL bypass control."]
    #[inline(always)]
    pub const fn set_bypass(&mut self, val: super::vals::SyspllctrlBypass) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val.to_bits() as u32) & 0x01) << 15usize);
    }
    #[doc = "Disable upper frequency limiter."]
    #[must_use]
    #[inline(always)]
    pub const fn uplimoff(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Disable upper frequency limiter."]
    #[inline(always)]
    pub const fn set_uplimoff(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "PLL0 direct input enable."]
    #[must_use]
    #[inline(always)]
    pub const fn directi(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "PLL0 direct input enable."]
    #[inline(always)]
    pub const fn set_directi(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "PLL0 direct output enable."]
    #[must_use]
    #[inline(always)]
    pub const fn directo(&self) -> super::vals::SyspllctrlDirecto {
        let val = (self.0 >> 20usize) & 0x01;
        super::vals::SyspllctrlDirecto::from_bits(val as u8)
    }
    #[doc = "PLL0 direct output enable."]
    #[inline(always)]
    pub const fn set_directo(&mut self, val: super::vals::SyspllctrlDirecto) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val.to_bits() as u32) & 0x01) << 20usize);
    }
}
impl Default for Syspllctrl {
    #[inline(always)]
    fn default() -> Syspllctrl {
        Syspllctrl(0)
    }
}
impl core::fmt::Debug for Syspllctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Syspllctrl")
            .field("selr", &self.selr())
            .field("seli", &self.seli())
            .field("selp", &self.selp())
            .field("bypass", &self.bypass())
            .field("uplimoff", &self.uplimoff())
            .field("directi", &self.directi())
            .field("directo", &self.directo())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Syspllctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Syspllctrl {{ selr: {=u8:?}, seli: {=u8:?}, selp: {=u8:?}, bypass: {:?}, uplimoff: {=bool:?}, directi: {=bool:?}, directo: {:?} }}" , self . selr () , self . seli () , self . selp () , self . bypass () , self . uplimoff () , self . directi () , self . directo ())
    }
}
#[doc = "System PLL M divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Syspllmdec(pub u32);
impl Syspllmdec {
    #[doc = "Decoded M-divider coefficient value."]
    #[must_use]
    #[inline(always)]
    pub const fn mdec(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x0001_ffff;
        val as u32
    }
    #[doc = "Decoded M-divider coefficient value."]
    #[inline(always)]
    pub const fn set_mdec(&mut self, val: u32) {
        self.0 = (self.0 & !(0x0001_ffff << 0usize)) | (((val as u32) & 0x0001_ffff) << 0usize);
    }
    #[doc = "MDEC reload request."]
    #[must_use]
    #[inline(always)]
    pub const fn mreq(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "MDEC reload request."]
    #[inline(always)]
    pub const fn set_mreq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
}
impl Default for Syspllmdec {
    #[inline(always)]
    fn default() -> Syspllmdec {
        Syspllmdec(0)
    }
}
impl core::fmt::Debug for Syspllmdec {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Syspllmdec")
            .field("mdec", &self.mdec())
            .field("mreq", &self.mreq())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Syspllmdec {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Syspllmdec {{ mdec: {=u32:?}, mreq: {=bool:?} }}",
            self.mdec(),
            self.mreq()
        )
    }
}
#[doc = "PLL N divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Syspllndec(pub u32);
impl Syspllndec {
    #[doc = "Decoded N-divider coefficient value."]
    #[must_use]
    #[inline(always)]
    pub const fn ndec(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x03ff;
        val as u16
    }
    #[doc = "Decoded N-divider coefficient value."]
    #[inline(always)]
    pub const fn set_ndec(&mut self, val: u16) {
        self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
    }
    #[doc = "NDEC reload request."]
    #[must_use]
    #[inline(always)]
    pub const fn nreq(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "NDEC reload request."]
    #[inline(always)]
    pub const fn set_nreq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
}
impl Default for Syspllndec {
    #[inline(always)]
    fn default() -> Syspllndec {
        Syspllndec(0)
    }
}
impl core::fmt::Debug for Syspllndec {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Syspllndec")
            .field("ndec", &self.ndec())
            .field("nreq", &self.nreq())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Syspllndec {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Syspllndec {{ ndec: {=u16:?}, nreq: {=bool:?} }}",
            self.ndec(),
            self.nreq()
        )
    }
}
#[doc = "PLL P divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Syspllpdec(pub u32);
impl Syspllpdec {
    #[doc = "Decoded P-divider coefficient value."]
    #[must_use]
    #[inline(always)]
    pub const fn pdec(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x7f;
        val as u8
    }
    #[doc = "Decoded P-divider coefficient value."]
    #[inline(always)]
    pub const fn set_pdec(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
    }
    #[doc = "."]
    #[must_use]
    #[inline(always)]
    pub const fn preq(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "."]
    #[inline(always)]
    pub const fn set_preq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Syspllpdec {
    #[inline(always)]
    fn default() -> Syspllpdec {
        Syspllpdec(0)
    }
}
impl core::fmt::Debug for Syspllpdec {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Syspllpdec")
            .field("pdec", &self.pdec())
            .field("preq", &self.preq())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Syspllpdec {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Syspllpdec {{ pdec: {=u8:?}, preq: {=bool:?} }}",
            self.pdec(),
            self.preq()
        )
    }
}
#[doc = "PLL status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Syspllstat(pub u32);
impl Syspllstat {
    #[doc = "PLL lock indicator."]
    #[must_use]
    #[inline(always)]
    pub const fn lock(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "PLL lock indicator."]
    #[inline(always)]
    pub const fn set_lock(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
}
impl Default for Syspllstat {
    #[inline(always)]
    fn default() -> Syspllstat {
        Syspllstat(0)
    }
}
impl core::fmt::Debug for Syspllstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Syspllstat")
            .field("lock", &self.lock())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Syspllstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Syspllstat {{ lock: {=bool:?} }}", self.lock())
    }
}
#[doc = "System reset status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sysrststat(pub u32);
impl Sysrststat {
    #[doc = "POR reset status."]
    #[must_use]
    #[inline(always)]
    pub const fn por(&self) -> super::vals::Por {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::Por::from_bits(val as u8)
    }
    #[doc = "POR reset status."]
    #[inline(always)]
    pub const fn set_por(&mut self, val: super::vals::Por) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
    #[doc = "Status of the external RESET pin. External reset status."]
    #[must_use]
    #[inline(always)]
    pub const fn extrst(&self) -> super::vals::Extrst {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::Extrst::from_bits(val as u8)
    }
    #[doc = "Status of the external RESET pin. External reset status."]
    #[inline(always)]
    pub const fn set_extrst(&mut self, val: super::vals::Extrst) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
    #[doc = "Status of the Watchdog reset."]
    #[must_use]
    #[inline(always)]
    pub const fn wdt(&self) -> super::vals::Wdt {
        let val = (self.0 >> 2usize) & 0x01;
        super::vals::Wdt::from_bits(val as u8)
    }
    #[doc = "Status of the Watchdog reset."]
    #[inline(always)]
    pub const fn set_wdt(&mut self, val: super::vals::Wdt) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
    }
    #[doc = "Status of the Brown-out detect reset."]
    #[must_use]
    #[inline(always)]
    pub const fn bod(&self) -> super::vals::Bod {
        let val = (self.0 >> 3usize) & 0x01;
        super::vals::Bod::from_bits(val as u8)
    }
    #[doc = "Status of the Brown-out detect reset."]
    #[inline(always)]
    pub const fn set_bod(&mut self, val: super::vals::Bod) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val.to_bits() as u32) & 0x01) << 3usize);
    }
    #[doc = "Status of the software system reset."]
    #[must_use]
    #[inline(always)]
    pub const fn sysrst(&self) -> super::vals::Sysrst {
        let val = (self.0 >> 4usize) & 0x01;
        super::vals::Sysrst::from_bits(val as u8)
    }
    #[doc = "Status of the software system reset."]
    #[inline(always)]
    pub const fn set_sysrst(&mut self, val: super::vals::Sysrst) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val.to_bits() as u32) & 0x01) << 4usize);
    }
}
impl Default for Sysrststat {
    #[inline(always)]
    fn default() -> Sysrststat {
        Sysrststat(0)
    }
}
impl core::fmt::Debug for Sysrststat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sysrststat")
            .field("por", &self.por())
            .field("extrst", &self.extrst())
            .field("wdt", &self.wdt())
            .field("bod", &self.bod())
            .field("sysrst", &self.sysrst())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sysrststat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sysrststat {{ por: {:?}, extrst: {:?}, wdt: {:?}, bod: {:?}, sysrst: {:?} }}",
            self.por(),
            self.extrst(),
            self.wdt(),
            self.bod(),
            self.sysrst()
        )
    }
}
#[doc = "System tick counter calibration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Systckcal(pub u32);
impl Systckcal {
    #[doc = "System tick timer calibration value."]
    #[must_use]
    #[inline(always)]
    pub const fn cal(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "System tick timer calibration value."]
    #[inline(always)]
    pub const fn set_cal(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
    #[doc = "Initial value for the Systick timer."]
    #[must_use]
    #[inline(always)]
    pub const fn skew(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Initial value for the Systick timer."]
    #[inline(always)]
    pub const fn set_skew(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Initial value for the Systick timer."]
    #[must_use]
    #[inline(always)]
    pub const fn noref(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Initial value for the Systick timer."]
    #[inline(always)]
    pub const fn set_noref(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
}
impl Default for Systckcal {
    #[inline(always)]
    fn default() -> Systckcal {
        Systckcal(0)
    }
}
impl core::fmt::Debug for Systckcal {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Systckcal")
            .field("cal", &self.cal())
            .field("skew", &self.skew())
            .field("noref", &self.noref())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Systckcal {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Systckcal {{ cal: {=u32:?}, skew: {=bool:?}, noref: {=bool:?} }}",
            self.cal(),
            self.skew(),
            self.noref()
        )
    }
}
#[doc = "SYSTICK clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Systickclkdiv(pub u32);
impl Systickclkdiv {
    #[doc = "Clock divider value. 0: Divide by 1 up to 255: Divide by 256."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value. 0: Divide by 1 up to 255: Divide by 256."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter. Can be used to make sure a new divider value is used right away rather than completing the previous count."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter. Can be used to make sure a new divider value is used right away rather than completing the previous count."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Systickclkdiv {
    #[inline(always)]
    fn default() -> Systickclkdiv {
        Systickclkdiv(0)
    }
}
impl core::fmt::Debug for Systickclkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Systickclkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Systickclkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Systickclkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}" , self . div () , self . reset () , self . halt () , self . reqflag ())
    }
}
#[doc = "USB0 clock control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usb0clkctrl(pub u32);
impl Usb0clkctrl {
    #[doc = "USB0 Device USB0_NEEDCLK signal control."]
    #[must_use]
    #[inline(always)]
    pub const fn ap_fs_dev_clk(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "USB0 Device USB0_NEEDCLK signal control."]
    #[inline(always)]
    pub const fn set_ap_fs_dev_clk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "USB0 Device USB0_NEEDCLK polarity for triggering the USB0 wake-up interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn pol_fs_dev_clk(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "USB0 Device USB0_NEEDCLK polarity for triggering the USB0 wake-up interrupt."]
    #[inline(always)]
    pub const fn set_pol_fs_dev_clk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "USB0 Host USB0_NEEDCLK signal control."]
    #[must_use]
    #[inline(always)]
    pub const fn ap_fs_host_clk(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "USB0 Host USB0_NEEDCLK signal control."]
    #[inline(always)]
    pub const fn set_ap_fs_host_clk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "USB0 Host USB0_NEEDCLK polarity for triggering the USB0 wake-up interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn pol_fs_host_clk(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "USB0 Host USB0_NEEDCLK polarity for triggering the USB0 wake-up interrupt."]
    #[inline(always)]
    pub const fn set_pol_fs_host_clk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Internal pull-up disable control."]
    #[must_use]
    #[inline(always)]
    pub const fn pu_disable(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Internal pull-up disable control."]
    #[inline(always)]
    pub const fn set_pu_disable(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
}
impl Default for Usb0clkctrl {
    #[inline(always)]
    fn default() -> Usb0clkctrl {
        Usb0clkctrl(0)
    }
}
impl core::fmt::Debug for Usb0clkctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usb0clkctrl")
            .field("ap_fs_dev_clk", &self.ap_fs_dev_clk())
            .field("pol_fs_dev_clk", &self.pol_fs_dev_clk())
            .field("ap_fs_host_clk", &self.ap_fs_host_clk())
            .field("pol_fs_host_clk", &self.pol_fs_host_clk())
            .field("pu_disable", &self.pu_disable())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usb0clkctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Usb0clkctrl {{ ap_fs_dev_clk: {=bool:?}, pol_fs_dev_clk: {=bool:?}, ap_fs_host_clk: {=bool:?}, pol_fs_host_clk: {=bool:?}, pu_disable: {=bool:?} }}" , self . ap_fs_dev_clk () , self . pol_fs_dev_clk () , self . ap_fs_host_clk () , self . pol_fs_host_clk () , self . pu_disable ())
    }
}
#[doc = "USB0 clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usb0clkdiv(pub u32);
impl Usb0clkdiv {
    #[doc = "Clock divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Usb0clkdiv {
    #[inline(always)]
    fn default() -> Usb0clkdiv {
        Usb0clkdiv(0)
    }
}
impl core::fmt::Debug for Usb0clkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usb0clkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usb0clkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Usb0clkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reset(),
            self.halt(),
            self.reqflag()
        )
    }
}
#[doc = "USB0 clock source select."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usb0clksel(pub u32);
impl Usb0clksel {
    #[doc = "USB0 device clock source selection."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::Usb0clkselSel {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::Usb0clkselSel::from_bits(val as u8)
    }
    #[doc = "USB0 device clock source selection."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::Usb0clkselSel) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
}
impl Default for Usb0clksel {
    #[inline(always)]
    fn default() -> Usb0clksel {
        Usb0clksel(0)
    }
}
impl core::fmt::Debug for Usb0clksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usb0clksel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usb0clksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Usb0clksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "USB0 clock status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usb0clkstat(pub u32);
impl Usb0clkstat {
    #[doc = "USB0 Device USB0_NEEDCLK signal status."]
    #[must_use]
    #[inline(always)]
    pub const fn dev_need_clkst(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "USB0 Device USB0_NEEDCLK signal status."]
    #[inline(always)]
    pub const fn set_dev_need_clkst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "USB0 Host USB0_NEEDCLK signal status."]
    #[must_use]
    #[inline(always)]
    pub const fn host_need_clkst(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "USB0 Host USB0_NEEDCLK signal status."]
    #[inline(always)]
    pub const fn set_host_need_clkst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
}
impl Default for Usb0clkstat {
    #[inline(always)]
    fn default() -> Usb0clkstat {
        Usb0clkstat(0)
    }
}
impl core::fmt::Debug for Usb0clkstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usb0clkstat")
            .field("dev_need_clkst", &self.dev_need_clkst())
            .field("host_need_clkst", &self.host_need_clkst())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usb0clkstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Usb0clkstat {{ dev_need_clkst: {=bool:?}, host_need_clkst: {=bool:?} }}",
            self.dev_need_clkst(),
            self.host_need_clkst()
        )
    }
}
#[doc = "USB1 clock control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usb1clkctrl(pub u32);
impl Usb1clkctrl {
    #[doc = "USB1 Device need_clock signal control."]
    #[must_use]
    #[inline(always)]
    pub const fn ap_fs_dev_clk(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "USB1 Device need_clock signal control."]
    #[inline(always)]
    pub const fn set_ap_fs_dev_clk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "USB1 Device need_clock polarity for triggering the USB1 wake-up interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn pol_fs_dev_clk(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "USB1 Device need_clock polarity for triggering the USB1 wake-up interrupt."]
    #[inline(always)]
    pub const fn set_pol_fs_dev_clk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "USB1 Host need_clock signal control."]
    #[must_use]
    #[inline(always)]
    pub const fn ap_fs_host_clk(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "USB1 Host need_clock signal control."]
    #[inline(always)]
    pub const fn set_ap_fs_host_clk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "USB1 Host need_clock polarity for triggering the USB1 wake-up interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn pol_fs_host_clk(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "USB1 Host need_clock polarity for triggering the USB1 wake-up interrupt."]
    #[inline(always)]
    pub const fn set_pol_fs_host_clk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "External user wake-up signal for device mode; asserting this signal (active low) will result in exiting the low power mode; input to asynchronous control logic."]
    #[must_use]
    #[inline(always)]
    pub const fn hs_dev_wakeup_n(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "External user wake-up signal for device mode; asserting this signal (active low) will result in exiting the low power mode; input to asynchronous control logic."]
    #[inline(always)]
    pub const fn set_hs_dev_wakeup_n(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
}
impl Default for Usb1clkctrl {
    #[inline(always)]
    fn default() -> Usb1clkctrl {
        Usb1clkctrl(0)
    }
}
impl core::fmt::Debug for Usb1clkctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usb1clkctrl")
            .field("ap_fs_dev_clk", &self.ap_fs_dev_clk())
            .field("pol_fs_dev_clk", &self.pol_fs_dev_clk())
            .field("ap_fs_host_clk", &self.ap_fs_host_clk())
            .field("pol_fs_host_clk", &self.pol_fs_host_clk())
            .field("hs_dev_wakeup_n", &self.hs_dev_wakeup_n())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usb1clkctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Usb1clkctrl {{ ap_fs_dev_clk: {=bool:?}, pol_fs_dev_clk: {=bool:?}, ap_fs_host_clk: {=bool:?}, pol_fs_host_clk: {=bool:?}, hs_dev_wakeup_n: {=bool:?} }}" , self . ap_fs_dev_clk () , self . pol_fs_dev_clk () , self . ap_fs_host_clk () , self . pol_fs_host_clk () , self . hs_dev_wakeup_n ())
    }
}
#[doc = "USB1 clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usb1clkdiv(pub u32);
impl Usb1clkdiv {
    #[doc = "Clock divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Clock divider value."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Resets the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Resets the divider counter."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Halts the divider counter."]
    #[must_use]
    #[inline(always)]
    pub const fn halt(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Halts the divider counter."]
    #[inline(always)]
    pub const fn set_halt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Divider status flag."]
    #[must_use]
    #[inline(always)]
    pub const fn reqflag(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Divider status flag."]
    #[inline(always)]
    pub const fn set_reqflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Usb1clkdiv {
    #[inline(always)]
    fn default() -> Usb1clkdiv {
        Usb1clkdiv(0)
    }
}
impl core::fmt::Debug for Usb1clkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usb1clkdiv")
            .field("div", &self.div())
            .field("reset", &self.reset())
            .field("halt", &self.halt())
            .field("reqflag", &self.reqflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usb1clkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Usb1clkdiv {{ div: {=u8:?}, reset: {=bool:?}, halt: {=bool:?}, reqflag: {=bool:?} }}",
            self.div(),
            self.reset(),
            self.halt(),
            self.reqflag()
        )
    }
}
#[doc = "USB1 clock source select."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usb1clksel(pub u32);
impl Usb1clksel {
    #[doc = "USB1 PHY clock source selection."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::Usb1clkselSel {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::Usb1clkselSel::from_bits(val as u8)
    }
    #[doc = "USB1 PHY clock source selection."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::Usb1clkselSel) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
}
impl Default for Usb1clksel {
    #[inline(always)]
    fn default() -> Usb1clksel {
        Usb1clksel(0)
    }
}
impl core::fmt::Debug for Usb1clksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usb1clksel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usb1clksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Usb1clksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "USB1 clock status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usb1clkstat(pub u32);
impl Usb1clkstat {
    #[doc = "USB1 Device USB1_NEEDCLK signal status."]
    #[must_use]
    #[inline(always)]
    pub const fn dev_need_clkst(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "USB1 Device USB1_NEEDCLK signal status."]
    #[inline(always)]
    pub const fn set_dev_need_clkst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "USB1 Device host USB1_NEEDCLK signal status."]
    #[must_use]
    #[inline(always)]
    pub const fn host_need_clkst(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "USB1 Device host USB1_NEEDCLK signal status."]
    #[inline(always)]
    pub const fn set_host_need_clkst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
}
impl Default for Usb1clkstat {
    #[inline(always)]
    fn default() -> Usb1clkstat {
        Usb1clkstat(0)
    }
}
impl core::fmt::Debug for Usb1clkstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usb1clkstat")
            .field("dev_need_clkst", &self.dev_need_clkst())
            .field("host_need_clkst", &self.host_need_clkst())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usb1clkstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Usb1clkstat {{ dev_need_clkst: {=bool:?}, host_need_clkst: {=bool:?} }}",
            self.dev_need_clkst(),
            self.host_need_clkst()
        )
    }
}
#[doc = "USB PLL control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbpllctrl(pub u32);
impl Usbpllctrl {
    #[doc = "PLL feedback Divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn msel(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "PLL feedback Divider value."]
    #[inline(always)]
    pub const fn set_msel(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "PLL Divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn psel(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x03;
        val as u8
    }
    #[doc = "PLL Divider value."]
    #[inline(always)]
    pub const fn set_psel(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 8usize)) | (((val as u32) & 0x03) << 8usize);
    }
    #[doc = "PLL feedback Divider value."]
    #[must_use]
    #[inline(always)]
    pub const fn nsel(&self) -> u8 {
        let val = (self.0 >> 10usize) & 0x03;
        val as u8
    }
    #[doc = "PLL feedback Divider value."]
    #[inline(always)]
    pub const fn set_nsel(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 10usize)) | (((val as u32) & 0x03) << 10usize);
    }
    #[doc = "Direct CCO clock output control."]
    #[must_use]
    #[inline(always)]
    pub const fn direct(&self) -> super::vals::Direct {
        let val = (self.0 >> 12usize) & 0x01;
        super::vals::Direct::from_bits(val as u8)
    }
    #[doc = "Direct CCO clock output control."]
    #[inline(always)]
    pub const fn set_direct(&mut self, val: super::vals::Direct) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val.to_bits() as u32) & 0x01) << 12usize);
    }
    #[doc = "Input clock bypass control."]
    #[must_use]
    #[inline(always)]
    pub const fn bypass(&self) -> super::vals::UsbpllctrlBypass {
        let val = (self.0 >> 13usize) & 0x01;
        super::vals::UsbpllctrlBypass::from_bits(val as u8)
    }
    #[doc = "Input clock bypass control."]
    #[inline(always)]
    pub const fn set_bypass(&mut self, val: super::vals::UsbpllctrlBypass) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val.to_bits() as u32) & 0x01) << 13usize);
    }
    #[doc = "Feedback divider input clock control."]
    #[must_use]
    #[inline(always)]
    pub const fn fbsel(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Feedback divider input clock control."]
    #[inline(always)]
    pub const fn set_fbsel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
}
impl Default for Usbpllctrl {
    #[inline(always)]
    fn default() -> Usbpllctrl {
        Usbpllctrl(0)
    }
}
impl core::fmt::Debug for Usbpllctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usbpllctrl")
            .field("msel", &self.msel())
            .field("psel", &self.psel())
            .field("nsel", &self.nsel())
            .field("direct", &self.direct())
            .field("bypass", &self.bypass())
            .field("fbsel", &self.fbsel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usbpllctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Usbpllctrl {{ msel: {=u8:?}, psel: {=u8:?}, nsel: {=u8:?}, direct: {:?}, bypass: {:?}, fbsel: {=bool:?} }}" , self . msel () , self . psel () , self . nsel () , self . direct () , self . bypass () , self . fbsel ())
    }
}
#[doc = "USB PLL status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbpllstat(pub u32);
impl Usbpllstat {
    #[doc = "USBPLL lock indicator."]
    #[must_use]
    #[inline(always)]
    pub const fn lock(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "USBPLL lock indicator."]
    #[inline(always)]
    pub const fn set_lock(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
}
impl Default for Usbpllstat {
    #[inline(always)]
    fn default() -> Usbpllstat {
        Usbpllstat(0)
    }
}
impl core::fmt::Debug for Usbpllstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usbpllstat")
            .field("lock", &self.lock())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usbpllstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Usbpllstat {{ lock: {=bool:?} }}", self.lock())
    }
}
#[doc = "Watchdog oscillator control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Wdtoscctrl(pub u32);
impl Wdtoscctrl {
    #[doc = "Divider select."]
    #[must_use]
    #[inline(always)]
    pub const fn divsel(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Divider select."]
    #[inline(always)]
    pub const fn set_divsel(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
    #[doc = "Frequency select."]
    #[must_use]
    #[inline(always)]
    pub const fn freqsel(&self) -> u8 {
        let val = (self.0 >> 5usize) & 0x1f;
        val as u8
    }
    #[doc = "Frequency select."]
    #[inline(always)]
    pub const fn set_freqsel(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 5usize)) | (((val as u32) & 0x1f) << 5usize);
    }
}
impl Default for Wdtoscctrl {
    #[inline(always)]
    fn default() -> Wdtoscctrl {
        Wdtoscctrl(0)
    }
}
impl core::fmt::Debug for Wdtoscctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Wdtoscctrl")
            .field("divsel", &self.divsel())
            .field("freqsel", &self.freqsel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Wdtoscctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Wdtoscctrl {{ divsel: {=u8:?}, freqsel: {=u8:?} }}",
            self.divsel(),
            self.freqsel()
        )
    }
}
