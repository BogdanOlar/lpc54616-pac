#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Accel {
    #[doc = "Flash acceleration is disabled. Every flash read (including those fulfilled from a buffer) takes FLASHTIM + 1 system clocks. This allows more determinism at a cost of performance."]
    Disabled = 0x0,
    #[doc = "Flash acceleration is enabled. Performance is enhanced, dependent on other FLASHCFG settings."]
    Enabled = 0x01,
}
impl Accel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Accel {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Accel {
    #[inline(always)]
    fn from(val: u8) -> Accel {
        Accel::from_bits(val)
    }
}
impl From<Accel> for u8 {
    #[inline(always)]
    fn from(val: Accel) -> u8 {
        Accel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum AdcclkselSel {
    #[doc = "FRO 96 or 48 MHz (fro_hf)."]
    FroHf = 0x0,
    #[doc = "System PLL output (pll_clk)."]
    SystemPllOutput = 0x01,
    #[doc = "USB PLL clock (usb_pll_clk)."]
    UsbPllClock = 0x02,
    #[doc = "Audio PLL clock (audio_pll_clk)."]
    AudioPllClock = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl AdcclkselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> AdcclkselSel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for AdcclkselSel {
    #[inline(always)]
    fn from(val: u8) -> AdcclkselSel {
        AdcclkselSel::from_bits(val)
    }
}
impl From<AdcclkselSel> for u8 {
    #[inline(always)]
    fn from(val: AdcclkselSel) -> u8 {
        AdcclkselSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum AudpllclkselSel {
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
impl AudpllclkselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> AudpllclkselSel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for AudpllclkselSel {
    #[inline(always)]
    fn from(val: u8) -> AudpllclkselSel {
        AudpllclkselSel::from_bits(val)
    }
}
impl From<AudpllclkselSel> for u8 {
    #[inline(always)]
    fn from(val: AudpllclkselSel) -> u8 {
        AudpllclkselSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum AudpllctrlBypass {
    #[doc = "Bypass disabled. PLL CCO is sent to the PLL post-dividers."]
    Disabled = 0x0,
    #[doc = "Bypass enabled. PLL input clock is sent directly to the PLL output (default)."]
    Enabled = 0x01,
}
impl AudpllctrlBypass {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> AudpllctrlBypass {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for AudpllctrlBypass {
    #[inline(always)]
    fn from(val: u8) -> AudpllctrlBypass {
        AudpllctrlBypass::from_bits(val)
    }
}
impl From<AudpllctrlBypass> for u8 {
    #[inline(always)]
    fn from(val: AudpllctrlBypass) -> u8 {
        AudpllctrlBypass::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum AudpllctrlDirecto {
    #[doc = "Disabled. The PLL output divider (P divider) is used to create the PLL output."]
    Disabled = 0x0,
    #[doc = "Enabled. The PLL output divider (P divider) is bypassed, the PLL CCO output is used as the PLL output."]
    Enabled = 0x01,
}
impl AudpllctrlDirecto {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> AudpllctrlDirecto {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for AudpllctrlDirecto {
    #[inline(always)]
    fn from(val: u8) -> AudpllctrlDirecto {
        AudpllctrlDirecto::from_bits(val)
    }
}
impl From<AudpllctrlDirecto> for u8 {
    #[inline(always)]
    fn from(val: AudpllctrlDirecto) -> u8 {
        AudpllctrlDirecto::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Bod {
    #[doc = "No BOD reset detected."]
    NoBodResetDetected = 0x0,
    #[doc = "BOD reset detected. Writing a one clears this reset."]
    BodResetDetected = 0x01,
}
impl Bod {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Bod {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Bod {
    #[inline(always)]
    fn from(val: u8) -> Bod {
        Bod::from_bits(val)
    }
}
impl From<Bod> for u8 {
    #[inline(always)]
    fn from(val: Bod) -> u8 {
        Bod::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Bodintena {
    #[doc = "Disable interrupt function."]
    Disable = 0x0,
    #[doc = "Enable interrupt function."]
    Enable = 0x01,
}
impl Bodintena {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Bodintena {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Bodintena {
    #[inline(always)]
    fn from(val: u8) -> Bodintena {
        Bodintena::from_bits(val)
    }
}
impl From<Bodintena> for u8 {
    #[inline(always)]
    fn from(val: Bodintena) -> u8 {
        Bodintena::to_bits(val)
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
pub enum Bodrstena {
    #[doc = "Disable reset function."]
    Disable = 0x0,
    #[doc = "Enable reset function."]
    Enable = 0x01,
}
impl Bodrstena {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Bodrstena {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Bodrstena {
    #[inline(always)]
    fn from(val: u8) -> Bodrstena {
        Bodrstena::from_bits(val)
    }
}
impl From<Bodrstena> for u8 {
    #[inline(always)]
    fn from(val: Bodrstena) -> u8 {
        Bodrstena::to_bits(val)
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
pub enum ClkoutselaSel {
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
    UsbPllClock = 0x05,
    #[doc = "Audio PLL clock (audio_pll_clk)."]
    AudioPllOutput = 0x06,
    #[doc = "RTC oscillator 32 kHz output (32k_clk)."]
    RtcOscOutput = 0x07,
}
impl ClkoutselaSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ClkoutselaSel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ClkoutselaSel {
    #[inline(always)]
    fn from(val: u8) -> ClkoutselaSel {
        ClkoutselaSel::from_bits(val)
    }
}
impl From<ClkoutselaSel> for u8 {
    #[inline(always)]
    fn from(val: ClkoutselaSel) -> u8 {
        ClkoutselaSel::to_bits(val)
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
pub enum Direct {
    #[doc = "CCO Clock signal goes through post divider."]
    Disabled = 0x0,
    #[doc = "CCO Clock signal goes directly to output(s).."]
    Enabled = 0x01,
}
impl Direct {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Direct {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Direct {
    #[inline(always)]
    fn from(val: u8) -> Direct {
        Direct::from_bits(val)
    }
}
impl From<Direct> for u8 {
    #[inline(always)]
    fn from(val: Direct) -> u8 {
        Direct::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DmicclkselSel {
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
impl DmicclkselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> DmicclkselSel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for DmicclkselSel {
    #[inline(always)]
    fn from(val: u8) -> DmicclkselSel {
        DmicclkselSel::from_bits(val)
    }
}
impl From<DmicclkselSel> for u8 {
    #[inline(always)]
    fn from(val: DmicclkselSel) -> u8 {
        DmicclkselSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Enable {
    #[doc = "Disabled. Asynchronous APB bridge is disabled."]
    Disabled = 0x0,
    #[doc = "Enabled. Asynchronous APB bridge is enabled."]
    Enabled = 0x01,
}
impl Enable {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Enable {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Enable {
    #[inline(always)]
    fn from(val: u8) -> Enable {
        Enable::from_bits(val)
    }
}
impl From<Enable> for u8 {
    #[inline(always)]
    fn from(val: Enable) -> u8 {
        Enable::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Extrst {
    #[doc = "No reset event detected."]
    NoResetDetected = 0x0,
    #[doc = "Reset detected. Writing a one clears this reset."]
    ResetDetected = 0x01,
}
impl Extrst {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Extrst {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Extrst {
    #[inline(always)]
    fn from(val: u8) -> Extrst {
        Extrst::from_bits(val)
    }
}
impl From<Extrst> for u8 {
    #[inline(always)]
    fn from(val: Extrst) -> u8 {
        Extrst::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FclkselSel {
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
impl FclkselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FclkselSel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FclkselSel {
    #[inline(always)]
    fn from(val: u8) -> FclkselSel {
        FclkselSel::from_bits(val)
    }
}
impl From<FclkselSel> for u8 {
    #[inline(always)]
    fn from(val: FclkselSel) -> u8 {
        FclkselSel::to_bits(val)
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
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
    _RESERVED_8 = 0x08,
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
pub enum FrgclkselSel {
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
impl FrgclkselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FrgclkselSel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FrgclkselSel {
    #[inline(always)]
    fn from(val: u8) -> FrgclkselSel {
        FrgclkselSel::from_bits(val)
    }
}
impl From<FrgclkselSel> for u8 {
    #[inline(always)]
    fn from(val: FrgclkselSel) -> u8 {
        FrgclkselSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum LcdclkselSel {
    #[doc = "Main clock (main_clk)."]
    MainClock = 0x0,
    #[doc = "LCDCLKIN (LCDCLK_EXT)."]
    Lcdclkin = 0x01,
    #[doc = "FRO 96 or 48 MHz (fro_hf)."]
    FroHf = 0x02,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x03,
}
impl LcdclkselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> LcdclkselSel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for LcdclkselSel {
    #[inline(always)]
    fn from(val: u8) -> LcdclkselSel {
        LcdclkselSel::from_bits(val)
    }
}
impl From<LcdclkselSel> for u8 {
    #[inline(always)]
    fn from(val: LcdclkselSel) -> u8 {
        LcdclkselSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum MainclkselaSel {
    #[doc = "FRO 12 MHz (fro_12m)."]
    Fro12Mhz = 0x0,
    #[doc = "CLKIN (clk_in)."]
    Clkin = 0x01,
    #[doc = "Watchdog oscillator (wdt_clk)."]
    WatchdogOscillator = 0x02,
    #[doc = "FRO 96 or 48 MHz (fro_hf)."]
    FroHf = 0x03,
}
impl MainclkselaSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> MainclkselaSel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for MainclkselaSel {
    #[inline(always)]
    fn from(val: u8) -> MainclkselaSel {
        MainclkselaSel::from_bits(val)
    }
}
impl From<MainclkselaSel> for u8 {
    #[inline(always)]
    fn from(val: MainclkselaSel) -> u8 {
        MainclkselaSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum MainclkselbSel {
    #[doc = "MAINCLKSELA. Use the clock source selected in MAINCLKSELA register."]
    Mainclksela = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "System PLL output (pll_clk)."]
    SystemPllOutput = 0x02,
    #[doc = "RTC oscillator 32 kHz output (32k_clk)."]
    RtcOscOutput = 0x03,
}
impl MainclkselbSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> MainclkselbSel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for MainclkselbSel {
    #[inline(always)]
    fn from(val: u8) -> MainclkselbSel {
        MainclkselbSel::from_bits(val)
    }
}
impl From<MainclkselbSel> for u8 {
    #[inline(always)]
    fn from(val: MainclkselbSel) -> u8 {
        MainclkselbSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum MclkclkselSel {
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
impl MclkclkselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> MclkclkselSel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for MclkclkselSel {
    #[inline(always)]
    fn from(val: u8) -> MclkclkselSel {
        MclkclkselSel::from_bits(val)
    }
}
impl From<MclkclkselSel> for u8 {
    #[inline(always)]
    fn from(val: MclkclkselSel) -> u8 {
        MclkclkselSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Por {
    #[doc = "No POR detected."]
    NoPorDetected = 0x0,
    #[doc = "POR detected. Writing a one clears this reset."]
    PorDetected = 0x01,
}
impl Por {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Por {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Por {
    #[inline(always)]
    fn from(val: u8) -> Por {
        Por::from_bits(val)
    }
}
impl From<Por> for u8 {
    #[inline(always)]
    fn from(val: Por) -> u8 {
        Por::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Prefen {
    #[doc = "No instruction prefetch is performed."]
    NoPrefetch = 0x0,
    #[doc = "If the FETCHCFG field is not 0, the next flash line following the current execution address is automatically prefetched if it is not already buffered."]
    Prefetch = 0x01,
}
impl Prefen {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Prefen {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Prefen {
    #[inline(always)]
    fn from(val: u8) -> Prefen {
        Prefen::from_bits(val)
    }
}
impl From<Prefen> for u8 {
    #[inline(always)]
    fn from(val: Prefen) -> u8 {
        Prefen::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Prefovr {
    #[doc = "Any previously initiated prefetch will be completed."]
    PrefetchCompleted = 0x0,
    #[doc = "Any previously initiated prefetch will be aborted, and the next flash line following the current execution address will be prefetched if not already buffered."]
    PrefetchAbort = 0x01,
}
impl Prefovr {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Prefovr {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Prefovr {
    #[inline(always)]
    fn from(val: u8) -> Prefovr {
        Prefovr::from_bits(val)
    }
}
impl From<Prefovr> for u8 {
    #[inline(always)]
    fn from(val: Prefovr) -> u8 {
        Prefovr::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SctclkselSel {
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
impl SctclkselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SctclkselSel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SctclkselSel {
    #[inline(always)]
    fn from(val: u8) -> SctclkselSel {
        SctclkselSel::from_bits(val)
    }
}
impl From<SctclkselSel> for u8 {
    #[inline(always)]
    fn from(val: SctclkselSel) -> u8 {
        SctclkselSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SdioclkselSel {
    #[doc = "Main clock (main_clk)."]
    MainClock = 0x0,
    #[doc = "System PLL output (pll_clk)."]
    SystemPllOutput = 0x01,
    #[doc = "USB PLL clock (usb_pll_clk)."]
    UsbPllClock = 0x02,
    #[doc = "FRO 96 or 48 MHz (fro_hf)."]
    FroHf = 0x03,
    #[doc = "Audio PLL clock (audio_pll_clk)."]
    AudioPllOutput = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl SdioclkselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SdioclkselSel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SdioclkselSel {
    #[inline(always)]
    fn from(val: u8) -> SdioclkselSel {
        SdioclkselSel::from_bits(val)
    }
}
impl From<SdioclkselSel> for u8 {
    #[inline(always)]
    fn from(val: SdioclkselSel) -> u8 {
        SdioclkselSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SpificlkselSel {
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
impl SpificlkselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SpificlkselSel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SpificlkselSel {
    #[inline(always)]
    fn from(val: u8) -> SpificlkselSel {
        SpificlkselSel::from_bits(val)
    }
}
impl From<SpificlkselSel> for u8 {
    #[inline(always)]
    fn from(val: SpificlkselSel) -> u8 {
        SpificlkselSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SyspllclkselSel {
    #[doc = "FRO 12 MHz (fro_12m)."]
    Fro12Mhz = 0x0,
    #[doc = "CLKIN (clk_in)."]
    Clkin = 0x01,
    #[doc = "Watchdog oscillator (wdt_clk)."]
    WatchdogOscillator = 0x02,
    #[doc = "RTC oscillator 32 kHz output (32k_clk)."]
    RtcOscOutput = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl SyspllclkselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SyspllclkselSel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SyspllclkselSel {
    #[inline(always)]
    fn from(val: u8) -> SyspllclkselSel {
        SyspllclkselSel::from_bits(val)
    }
}
impl From<SyspllclkselSel> for u8 {
    #[inline(always)]
    fn from(val: SyspllclkselSel) -> u8 {
        SyspllclkselSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SyspllctrlBypass {
    #[doc = "Bypass disabled. PLL CCO is sent to the PLL post-dividers."]
    Disabled = 0x0,
    #[doc = "Bypass enabled. PLL input clock is sent directly to the PLL output (default)."]
    Enabled = 0x01,
}
impl SyspllctrlBypass {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SyspllctrlBypass {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SyspllctrlBypass {
    #[inline(always)]
    fn from(val: u8) -> SyspllctrlBypass {
        SyspllctrlBypass::from_bits(val)
    }
}
impl From<SyspllctrlBypass> for u8 {
    #[inline(always)]
    fn from(val: SyspllctrlBypass) -> u8 {
        SyspllctrlBypass::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SyspllctrlDirecto {
    #[doc = "Disabled. The PLL output divider (P divider) is used to create the PLL output."]
    Disabled = 0x0,
    #[doc = "Enabled. The PLL output divider (P divider) is bypassed, the PLL CCO output is used as the PLL output."]
    Enabled = 0x01,
}
impl SyspllctrlDirecto {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SyspllctrlDirecto {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SyspllctrlDirecto {
    #[inline(always)]
    fn from(val: u8) -> SyspllctrlDirecto {
        SyspllctrlDirecto::from_bits(val)
    }
}
impl From<SyspllctrlDirecto> for u8 {
    #[inline(always)]
    fn from(val: SyspllctrlDirecto) -> u8 {
        SyspllctrlDirecto::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Sysrst {
    #[doc = "No System reset detected."]
    NoSystemResetDetected = 0x0,
    #[doc = "System reset detected. Writing a one clears this reset."]
    SystemResetDetected = 0x01,
}
impl Sysrst {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Sysrst {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Sysrst {
    #[inline(always)]
    fn from(val: u8) -> Sysrst {
        Sysrst::from_bits(val)
    }
}
impl From<Sysrst> for u8 {
    #[inline(always)]
    fn from(val: Sysrst) -> u8 {
        Sysrst::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Usb0clkselSel {
    #[doc = "FRO 96 or 48 MHz (fro_hf)."]
    FroHf = 0x0,
    #[doc = "System PLL output (pll_clk)."]
    SystemPllOutput = 0x01,
    #[doc = "USB PLL clock (usb_pll_clk)."]
    UsbPllClock = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl Usb0clkselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Usb0clkselSel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Usb0clkselSel {
    #[inline(always)]
    fn from(val: u8) -> Usb0clkselSel {
        Usb0clkselSel::from_bits(val)
    }
}
impl From<Usb0clkselSel> for u8 {
    #[inline(always)]
    fn from(val: Usb0clkselSel) -> u8 {
        Usb0clkselSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Usb1clkselSel {
    #[doc = "Main clock (main_clk)."]
    MainClock = 0x0,
    #[doc = "System PLL output (pll_clk)."]
    SystemPllOutput = 0x01,
    #[doc = "USB PLL clock (usb_pll_clk)."]
    UsbPllClock = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "None, this may be selected in order to reduce power when no output is needed."]
    None = 0x07,
}
impl Usb1clkselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Usb1clkselSel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Usb1clkselSel {
    #[inline(always)]
    fn from(val: u8) -> Usb1clkselSel {
        Usb1clkselSel::from_bits(val)
    }
}
impl From<Usb1clkselSel> for u8 {
    #[inline(always)]
    fn from(val: Usb1clkselSel) -> u8 {
        Usb1clkselSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum UsbpllctrlBypass {
    #[doc = "CCO clock is sent to post dividers.."]
    Disabled = 0x0,
    #[doc = "PLL input clock is sent to post dividers.."]
    Enabled = 0x01,
}
impl UsbpllctrlBypass {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> UsbpllctrlBypass {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for UsbpllctrlBypass {
    #[inline(always)]
    fn from(val: u8) -> UsbpllctrlBypass {
        UsbpllctrlBypass::from_bits(val)
    }
}
impl From<UsbpllctrlBypass> for u8 {
    #[inline(always)]
    fn from(val: UsbpllctrlBypass) -> u8 {
        UsbpllctrlBypass::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Wdt {
    #[doc = "No WDT reset detected."]
    NoWdtResetDetected = 0x0,
    #[doc = "WDT reset detected. Writing a one clears this reset."]
    WdtResetDetected = 0x01,
}
impl Wdt {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Wdt {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Wdt {
    #[inline(always)]
    fn from(val: u8) -> Wdt {
        Wdt::from_bits(val)
    }
}
impl From<Wdt> for u8 {
    #[inline(always)]
    fn from(val: Wdt) -> u8 {
        Wdt::to_bits(val)
    }
}
