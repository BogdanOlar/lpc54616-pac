#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Adcclksel {
    #[doc = "FRO 96 or 48 MHz (fro_hf)."]
    FroHf = 0x0,
    #[doc = "System PLL output (pll_clk)."]
    SystemPllOutput = 0x01,
    #[doc = "USB PLL clock (usb_pll_clk)."]
    UsbPllOutput = 0x02,
    #[doc = "Audio PLL clock (audio_pll_clk)."]
    AudioPllOutput = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl Adcclksel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Adcclksel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Adcclksel {
    #[inline(always)]
    fn from(val: u8) -> Adcclksel {
        Adcclksel::from_bits(val)
    }
}
impl From<Adcclksel> for u8 {
    #[inline(always)]
    fn from(val: Adcclksel) -> u8 {
        Adcclksel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Audpllclksel {
    #[doc = "FRO 12 MHz (fro_12m)."]
    Fro12Mhz = 0x0,
    #[doc = "CLKIN (clk_in)."]
    Clkin = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl Audpllclksel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Audpllclksel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Audpllclksel {
    #[inline(always)]
    fn from(val: u8) -> Audpllclksel {
        Audpllclksel::from_bits(val)
    }
}
impl From<Audpllclksel> for u8 {
    #[inline(always)]
    fn from(val: Audpllclksel) -> u8 {
        Audpllclksel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Bodintlev {
    #[doc = "Level 0: 2.05 V."]
    Level0 = 0x0,
    #[doc = "Level 1: 2.45 V."]
    Level1 = 0x01,
    #[doc = "Level 2: 2.75 V."]
    Level2 = 0x02,
    #[doc = "Level 3: 3.05 V."]
    Level3 = 0x03,
}
impl Bodintlev {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Bodintlev {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Bodintlev {
    #[inline(always)]
    fn from(val: u8) -> Bodintlev {
        Bodintlev::from_bits(val)
    }
}
impl From<Bodintlev> for u8 {
    #[inline(always)]
    fn from(val: Bodintlev) -> u8 {
        Bodintlev::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Bodrstlev {
    #[doc = "Level 0: 1.5 V."]
    Level0 = 0x0,
    #[doc = "Level 1: 1.85 V."]
    Level1 = 0x01,
    #[doc = "Level 2: 2.0 V."]
    Level2 = 0x02,
    #[doc = "Level 3: 2.3 V."]
    Level3 = 0x03,
}
impl Bodrstlev {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Bodrstlev {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Bodrstlev {
    #[inline(always)]
    fn from(val: u8) -> Bodrstlev {
        Bodrstlev::from_bits(val)
    }
}
impl From<Bodrstlev> for u8 {
    #[inline(always)]
    fn from(val: Bodrstlev) -> u8 {
        Bodrstlev::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Clkoutsela {
    #[doc = "Main clock (main_clk)."]
    MainClock = 0x0,
    #[doc = "CLKIN (clk_in)."]
    Clkin = 0x01,
    #[doc = "Watchdog oscillator (wdt_clk)."]
    WatchdogOscillator = 0x02,
    #[doc = "FRO 96 or 48 MHz (fro_hf)."]
    FroHf = 0x03,
    #[doc = "PLL output (pll_clk)."]
    SystemPllOutput = 0x04,
    #[doc = "USB PLL clock (usb_pll_clk)."]
    UsbPllOutput = 0x05,
    #[doc = "Audio PLL clock (audio_pll_clk)."]
    AudioPllOutput = 0x06,
    #[doc = "RTC oscillator 32 kHz output (32k_clk)."]
    RtcOscOutput = 0x07,
}
impl Clkoutsela {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Clkoutsela {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Clkoutsela {
    #[inline(always)]
    fn from(val: u8) -> Clkoutsela {
        Clkoutsela::from_bits(val)
    }
}
impl From<Clkoutsela> for u8 {
    #[inline(always)]
    fn from(val: Clkoutsela) -> u8 {
        Clkoutsela::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Datacfg {
    #[doc = "Data accesses from flash are not buffered. Every data access from the CPU results in a read of the flash memory."]
    NotBuffered = 0x0,
    #[doc = "One buffer is used for all data accesses."]
    OneBuffer = 0x01,
    #[doc = "All buffers may be used for data accesses."]
    AllBuffers = 0x02,
    _RESERVED_3 = 0x03,
}
impl Datacfg {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Datacfg {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Datacfg {
    #[inline(always)]
    fn from(val: u8) -> Datacfg {
        Datacfg::from_bits(val)
    }
}
impl From<Datacfg> for u8 {
    #[inline(always)]
    fn from(val: Datacfg) -> u8 {
        Datacfg::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dmicclksel {
    #[doc = "FRO 12 MHz (fro_12m)."]
    Fro12Mhz = 0x0,
    #[doc = "FRO HF DIV (fro_hf_div)."]
    FroHfDiv = 0x01,
    #[doc = "Audio PLL clock (audio_pll_clk)."]
    AudioPllOutput = 0x02,
    #[doc = "MCLK pin input, when selected in IOCON (mclk_in)."]
    MclkInput = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl Dmicclksel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dmicclksel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dmicclksel {
    #[inline(always)]
    fn from(val: u8) -> Dmicclksel {
        Dmicclksel::from_bits(val)
    }
}
impl From<Dmicclksel> for u8 {
    #[inline(always)]
    fn from(val: Dmicclksel) -> u8 {
        Dmicclksel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Fclksel {
    #[doc = "FRO 12 MHz (fro_12m)."]
    Fro12Mhz = 0x0,
    #[doc = "FRO HF DIV (fro_hf_div)."]
    FroHfDiv = 0x01,
    #[doc = "Audio PLL clock (audio_pll_clk)."]
    AudioPllOutput = 0x02,
    #[doc = "MCLK pin input, when selected in IOCON (mclk_in)."]
    MclkInput = 0x03,
    #[doc = "FRG clock, the output of the fractional rate generator (frg_clk)."]
    FrgClockOutput = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl Fclksel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Fclksel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Fclksel {
    #[inline(always)]
    fn from(val: u8) -> Fclksel {
        Fclksel::from_bits(val)
    }
}
impl From<Fclksel> for u8 {
    #[inline(always)]
    fn from(val: Fclksel) -> u8 {
        Fclksel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Fetchcfg {
    #[doc = "Instruction fetches from flash are not buffered. Every fetch request from the CPU results in a read of the flash memory. This setting may use significantly more power than when buffering is enabled."]
    NoBuffer = 0x0,
    #[doc = "One buffer is used for all instruction fetches."]
    OneBuffer = 0x01,
    #[doc = "All buffers may be used for instruction fetches."]
    AllBuffers = 0x02,
    _RESERVED_3 = 0x03,
}
impl Fetchcfg {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Fetchcfg {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Fetchcfg {
    #[inline(always)]
    fn from(val: u8) -> Fetchcfg {
        Fetchcfg::from_bits(val)
    }
}
impl From<Fetchcfg> for u8 {
    #[inline(always)]
    fn from(val: Fetchcfg) -> u8 {
        Fetchcfg::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Flashtim {
    #[doc = "1 system clock flash access time (for system clock rates up to 12 MHz)."]
    N1ClockCycle = 0x0,
    #[doc = "2 system clocks flash access time (for system clock rates up to 30 MHz)."]
    N2ClockCycles = 0x01,
    #[doc = "3 system clocks flash access time (for system clock rates up to 60 MHz)."]
    N3ClockCycles = 0x02,
    #[doc = "4 system clocks flash access time (for system clock rates up to 85 MHz)."]
    N4ClockCycles = 0x03,
    #[doc = "5 system clocks flash access time (for system clock rates up to 100 MHz)."]
    N5ClockCycles = 0x04,
    #[doc = "6 system clocks flash access time (for system clock rates up to 120 MHz)."]
    N6ClockCycles = 0x05,
    #[doc = "7 system clocks flash access time (for system clock rates up to 144 MHz)."]
    N7ClockCycles = 0x06,
    #[doc = "8 system clocks flash access time (for system clock rates up to 168 MHz, and 180 to 220 MHz on parts rated for it)."]
    N8ClockCycles = 0x07,
    #[doc = "9 system clocks flash access time (for system clock rates up to 180 MHz)."]
    N9ClockCycles = 0x08,
    _RESERVED_9 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Flashtim {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Flashtim {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Flashtim {
    #[inline(always)]
    fn from(val: u8) -> Flashtim {
        Flashtim::from_bits(val)
    }
}
impl From<Flashtim> for u8 {
    #[inline(always)]
    fn from(val: Flashtim) -> u8 {
        Flashtim::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Frgclksel {
    #[doc = "Main clock (main_clk)."]
    MainClock = 0x0,
    #[doc = "System PLL output (pll_clk)."]
    SystemPllOutput = 0x01,
    #[doc = "FRO 12 MHz (fro_12m)."]
    Fro12Mhz = 0x02,
    #[doc = "FRO 96 or 48 MHz (fro_hf)."]
    FroHf = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl Frgclksel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Frgclksel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Frgclksel {
    #[inline(always)]
    fn from(val: u8) -> Frgclksel {
        Frgclksel::from_bits(val)
    }
}
impl From<Frgclksel> for u8 {
    #[inline(always)]
    fn from(val: Frgclksel) -> u8 {
        Frgclksel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Lcdclksel {
    #[doc = "Main clock (main_clk)."]
    MainClock = 0x0,
    #[doc = "LCDCLKIN (LCDCLK_EXT)."]
    Lcdclkin = 0x01,
    #[doc = "FRO 96 or 48 MHz (fro_hf)."]
    FroHf = 0x02,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x03,
}
impl Lcdclksel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Lcdclksel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Lcdclksel {
    #[inline(always)]
    fn from(val: u8) -> Lcdclksel {
        Lcdclksel::from_bits(val)
    }
}
impl From<Lcdclksel> for u8 {
    #[inline(always)]
    fn from(val: Lcdclksel) -> u8 {
        Lcdclksel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mainclksela {
    #[doc = "FRO 12 MHz (fro_12m)."]
    Fro12Mhz = 0x0,
    #[doc = "CLKIN (clk_in)."]
    Clkin = 0x01,
    #[doc = "Watchdog oscillator (wdt_clk)."]
    WatchdogOscillator = 0x02,
    #[doc = "FRO 96 or 48 MHz (fro_hf)."]
    FroHf = 0x03,
}
impl Mainclksela {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Mainclksela {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Mainclksela {
    #[inline(always)]
    fn from(val: u8) -> Mainclksela {
        Mainclksela::from_bits(val)
    }
}
impl From<Mainclksela> for u8 {
    #[inline(always)]
    fn from(val: Mainclksela) -> u8 {
        Mainclksela::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mainclkselb {
    #[doc = "MAINCLKSELA. Use the clock source selected in MAINCLKSELA register."]
    Mainclksela = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "System PLL output (pll_clk)."]
    SystemPllOutput = 0x02,
    #[doc = "RTC oscillator 32 kHz output (32k_clk)."]
    RtcOscOutput = 0x03,
}
impl Mainclkselb {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Mainclkselb {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Mainclkselb {
    #[inline(always)]
    fn from(val: u8) -> Mainclkselb {
        Mainclkselb::from_bits(val)
    }
}
impl From<Mainclkselb> for u8 {
    #[inline(always)]
    fn from(val: Mainclkselb) -> u8 {
        Mainclkselb::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mclkclksel {
    #[doc = "FRO HF DIV (fro_hf_div)."]
    FroHfDiv = 0x0,
    #[doc = "Audio PLL clock (audio_pll_clk)."]
    AudioPllOutput = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl Mclkclksel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Mclkclksel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Mclkclksel {
    #[inline(always)]
    fn from(val: u8) -> Mclkclksel {
        Mclkclksel::from_bits(val)
    }
}
impl From<Mclkclksel> for u8 {
    #[inline(always)]
    fn from(val: Mclkclksel) -> u8 {
        Mclkclksel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Sctclksel {
    #[doc = "Main clock (main_clk)."]
    MainClock = 0x0,
    #[doc = "System PLL output (pll_clk)."]
    SystemPllOutput = 0x01,
    #[doc = "FRO 96 or 48 MHz (fro_hf)."]
    FroHf = 0x02,
    #[doc = "Audio PLL clock (audio_pll_clk)."]
    AudioPllOutput = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl Sctclksel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Sctclksel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Sctclksel {
    #[inline(always)]
    fn from(val: u8) -> Sctclksel {
        Sctclksel::from_bits(val)
    }
}
impl From<Sctclksel> for u8 {
    #[inline(always)]
    fn from(val: Sctclksel) -> u8 {
        Sctclksel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Sdioclksel {
    #[doc = "Main clock (main_clk)."]
    MainClock = 0x0,
    #[doc = "System PLL output (pll_clk)."]
    SystemPllOutput = 0x01,
    #[doc = "USB PLL clock (usb_pll_clk)."]
    UsbPllOutput = 0x02,
    #[doc = "FRO 96 or 48 MHz (fro_hf)."]
    FroHf = 0x03,
    #[doc = "Audio PLL clock (audio_pll_clk)."]
    AudioPllOutput = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl Sdioclksel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Sdioclksel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Sdioclksel {
    #[inline(always)]
    fn from(val: u8) -> Sdioclksel {
        Sdioclksel::from_bits(val)
    }
}
impl From<Sdioclksel> for u8 {
    #[inline(always)]
    fn from(val: Sdioclksel) -> u8 {
        Sdioclksel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Spificlksel {
    #[doc = "Main clock (main_clk)."]
    MainClock = 0x0,
    #[doc = "System PLL output (pll_clk)."]
    SystemPllOutput = 0x01,
    #[doc = "USB PLL clock (usb_pll_clk)."]
    UsbPllOutput = 0x02,
    #[doc = "FRO 96 or 48 MHz (fro_hf)."]
    FroHf = 0x03,
    #[doc = "Audio PLL clock (audio_pll_clk)."]
    AudioPllOutput = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl Spificlksel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Spificlksel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Spificlksel {
    #[inline(always)]
    fn from(val: u8) -> Spificlksel {
        Spificlksel::from_bits(val)
    }
}
impl From<Spificlksel> for u8 {
    #[inline(always)]
    fn from(val: Spificlksel) -> u8 {
        Spificlksel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Syspllclksel {
    #[doc = "FRO 12 MHz (fro_12m)."]
    Fro12Mhz = 0x0,
    #[doc = "CLKIN (clk_in)."]
    Clkin = 0x01,
    _RESERVED_2 = 0x02,
    #[doc = "RTC oscillator 32 kHz output (32k_clk)."]
    RtcOscOutput = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl Syspllclksel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Syspllclksel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Syspllclksel {
    #[inline(always)]
    fn from(val: u8) -> Syspllclksel {
        Syspllclksel::from_bits(val)
    }
}
impl From<Syspllclksel> for u8 {
    #[inline(always)]
    fn from(val: Syspllclksel) -> u8 {
        Syspllclksel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Usb0clksel {
    #[doc = "FRO 96 or 48 MHz (fro_hf)."]
    FroHf = 0x0,
    #[doc = "System PLL output (pll_clk)."]
    SystemPllOutput = 0x01,
    #[doc = "USB PLL clock (usb_pll_clk)."]
    UsbPllOutput = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl Usb0clksel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Usb0clksel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Usb0clksel {
    #[inline(always)]
    fn from(val: u8) -> Usb0clksel {
        Usb0clksel::from_bits(val)
    }
}
impl From<Usb0clksel> for u8 {
    #[inline(always)]
    fn from(val: Usb0clksel) -> u8 {
        Usb0clksel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Usb1clksel {
    #[doc = "Main clock (main_clk)."]
    MainClock = 0x0,
    #[doc = "System PLL output (pll_clk)."]
    SystemPllOutput = 0x01,
    #[doc = "USB PLL clock (usb_pll_clk)."]
    UsbPllOutput = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl Usb1clksel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Usb1clksel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Usb1clksel {
    #[inline(always)]
    fn from(val: u8) -> Usb1clksel {
        Usb1clksel::from_bits(val)
    }
}
impl From<Usb1clksel> for u8 {
    #[inline(always)]
    fn from(val: Usb1clksel) -> u8 {
        Usb1clksel::to_bits(val)
    }
}
