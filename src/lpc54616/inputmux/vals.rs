#[doc = "DMA trigger input."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DmaTrigger {
    #[doc = "ADC0 sequence A interrupt."]
    Adc0SeqaIrq = 0x0,
    #[doc = "ADC0 sequence B interrupt."]
    Adc0SeqbIrq = 0x01,
    #[doc = "SCT0 DMA request 0."]
    Sct0DmaReq0 = 0x02,
    #[doc = "SCT0 DMA request 1."]
    Sct0DmaReq1 = 0x03,
    #[doc = "Pin interrupt 0."]
    PinInt0 = 0x04,
    #[doc = "Pin interrupt 1."]
    PinInt1 = 0x05,
    #[doc = "Pin interrupt 2."]
    PinInt2 = 0x06,
    #[doc = "Pin interrupt 3."]
    PinInt3 = 0x07,
    #[doc = "CTIMER0 match 0."]
    Ctimer0Match0 = 0x08,
    #[doc = "CTIMER0 match 1."]
    Ctimer0Match1 = 0x09,
    #[doc = "CTIMER1 match 0."]
    Ctimer1Match0 = 0x0a,
    #[doc = "CTIMER1 match 1."]
    Ctimer1Match1 = 0x0b,
    #[doc = "CTIMER2 match 0."]
    Ctimer2Match0 = 0x0c,
    #[doc = "CTIMER2 match 1."]
    Ctimer2Match1 = 0x0d,
    #[doc = "CTIMER3 match 0."]
    Ctimer3Match0 = 0x0e,
    #[doc = "CTIMER3 match 1."]
    Ctimer3Match1 = 0x0f,
    #[doc = "CTIMER4 match 0."]
    Ctimer4Match0 = 0x10,
    #[doc = "CTIMER4 match 1."]
    Ctimer4Match1 = 0x11,
    #[doc = "DMA output trigger feedback 0 (dma_otrig_inmux(0))."]
    Otrig0 = 0x12,
    #[doc = "DMA output trigger feedback 1 (dma_otrig_inmux(1))."]
    Otrig1 = 0x13,
    #[doc = "DMA output trigger feedback 2 (dma_otrig_inmux(2))."]
    Otrig2 = 0x14,
    #[doc = "DMA output trigger feedback 3 (dma_otrig_inmux(3))."]
    Otrig3 = 0x15,
    _RESERVED_16 = 0x16,
    _RESERVED_17 = 0x17,
    _RESERVED_18 = 0x18,
    _RESERVED_19 = 0x19,
    _RESERVED_1a = 0x1a,
    _RESERVED_1b = 0x1b,
    _RESERVED_1c = 0x1c,
    _RESERVED_1d = 0x1d,
    _RESERVED_1e = 0x1e,
    #[doc = "No trigger (reset value)."]
    None = 0x1f,
}
impl DmaTrigger {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> DmaTrigger {
        unsafe { core::mem::transmute(val & 0x1f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for DmaTrigger {
    #[inline(always)]
    fn from(val: u8) -> DmaTrigger {
        DmaTrigger::from_bits(val)
    }
}
impl From<DmaTrigger> for u8 {
    #[inline(always)]
    fn from(val: DmaTrigger) -> u8 {
        DmaTrigger::to_bits(val)
    }
}
#[doc = "Frequency measure clock."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FreqmeasClock {
    #[doc = "Crystal oscillator (clk_in)."]
    ClkIn = 0x0,
    #[doc = "FRO 12 MHz (fro_12m)."]
    Fro12m = 0x01,
    #[doc = "FRO 96 or 48 MHz (fro_hf)."]
    FroHf = 0x02,
    #[doc = "Watchdog oscillator (wdt_clk)."]
    WdtOsc = 0x03,
    #[doc = "32 kHz RTC oscillator (32k_clk)."]
    Osc32k = 0x04,
    #[doc = "Main clock (main_clk)."]
    MainClk = 0x05,
    #[doc = "FREQME_GPIO_CLK_A pin."]
    GpioClkA = 0x06,
    #[doc = "FREQME_GPIO_CLK_B pin."]
    GpioClkB = 0x07,
    _RESERVED_8 = 0x08,
    _RESERVED_9 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    #[doc = "No clock (reset value)."]
    None = 0x0f,
}
impl FreqmeasClock {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FreqmeasClock {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FreqmeasClock {
    #[inline(always)]
    fn from(val: u8) -> FreqmeasClock {
        FreqmeasClock::from_bits(val)
    }
}
impl From<FreqmeasClock> for u8 {
    #[inline(always)]
    fn from(val: FreqmeasClock) -> u8 {
        FreqmeasClock::to_bits(val)
    }
}
#[doc = "SCT0 input source."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Sct0Input {
    #[doc = "SCT_GPI0 function selected in IOCON."]
    SctGpi0 = 0x0,
    #[doc = "SCT_GPI1 function selected in IOCON."]
    SctGpi1 = 0x01,
    #[doc = "SCT_GPI2 function selected in IOCON."]
    SctGpi2 = 0x02,
    #[doc = "SCT_GPI3 function selected in IOCON."]
    SctGpi3 = 0x03,
    #[doc = "SCT_GPI4 function selected in IOCON."]
    SctGpi4 = 0x04,
    #[doc = "SCT_GPI5 function selected in IOCON."]
    SctGpi5 = 0x05,
    #[doc = "SCT_GPI6 function selected in IOCON."]
    SctGpi6 = 0x06,
    #[doc = "SCT_GPI7 function selected in IOCON."]
    SctGpi7 = 0x07,
    #[doc = "CTIMER0 match output 0."]
    T0Out0 = 0x08,
    #[doc = "CTIMER1 match output 0."]
    T1Out0 = 0x09,
    #[doc = "CTIMER2 match output 0."]
    T2Out0 = 0x0a,
    #[doc = "CTIMER3 match output 0."]
    T3Out0 = 0x0b,
    #[doc = "CTIMER4 match output 0."]
    T4Out0 = 0x0c,
    #[doc = "ADC threshold compare interrupt."]
    AdcThcmpIrq = 0x0d,
    #[doc = "Pattern match engine output (GPIOINT_BMATCH)."]
    GpiointBmatch = 0x0e,
    #[doc = "USB0 frame toggle."]
    Usb0FrameToggle = 0x0f,
    #[doc = "USB1 frame toggle."]
    Usb1FrameToggle = 0x10,
    #[doc = "Cortex-M4 TXEV."]
    ArmTxev = 0x11,
    #[doc = "CPU halted by the debugger."]
    DebugHalted = 0x12,
    #[doc = "SMARTCARD0 transmit active."]
    Smartcard0TxActive = 0x13,
    #[doc = "SMARTCARD0 receive active."]
    Smartcard0RxActive = 0x14,
    #[doc = "SMARTCARD1 transmit active."]
    Smartcard1TxActive = 0x15,
    #[doc = "SMARTCARD1 receive active."]
    Smartcard1RxActive = 0x16,
    #[doc = "Flexcomm 6 I2S SCK."]
    I2s6Sclk = 0x17,
    #[doc = "Flexcomm 7 I2S SCK."]
    I2s7Sclk = 0x18,
    _RESERVED_19 = 0x19,
    _RESERVED_1a = 0x1a,
    _RESERVED_1b = 0x1b,
    _RESERVED_1c = 0x1c,
    _RESERVED_1d = 0x1d,
    _RESERVED_1e = 0x1e,
    #[doc = "No input (reset value)."]
    None = 0x1f,
}
impl Sct0Input {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Sct0Input {
        unsafe { core::mem::transmute(val & 0x1f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Sct0Input {
    #[inline(always)]
    fn from(val: u8) -> Sct0Input {
        Sct0Input::from_bits(val)
    }
}
impl From<Sct0Input> for u8 {
    #[inline(always)]
    fn from(val: Sct0Input) -> u8 {
        Sct0Input::to_bits(val)
    }
}
