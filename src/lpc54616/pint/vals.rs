#[doc = "Bit slice match condition. The sticky edges stay detected until pmsrc or pmcfg is written."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Cfg {
    #[doc = "Always matches."]
    ConstantHigh = 0x0,
    #[doc = "A rising edge occurred since the edge detection was last cleared."]
    StickyRisingEdge = 0x01,
    #[doc = "A falling edge occurred since the edge detection was last cleared."]
    StickyFallingEdge = 0x02,
    #[doc = "A rising or falling edge occurred since the edge detection was last cleared."]
    StickyRisingFallingEdge = 0x03,
    #[doc = "The input is HIGH."]
    HighLevel = 0x04,
    #[doc = "The input is LOW."]
    LowLevel = 0x05,
    #[doc = "Never matches: use for unused slices."]
    ConstantZero = 0x06,
    #[doc = "Non-sticky rising or falling edge: matches for one clock after the edge."]
    Event = 0x07,
}
impl Cfg {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Cfg {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Cfg {
    #[inline(always)]
    fn from(val: u8) -> Cfg {
        Cfg::from_bits(val)
    }
}
impl From<Cfg> for u8 {
    #[inline(always)]
    fn from(val: Cfg) -> u8 {
        Cfg::to_bits(val)
    }
}
#[doc = "Pin interrupt mode."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pmode {
    #[doc = "Edge sensitive: ienr/ienf enable the rising/falling edge."]
    Edge = 0x0,
    #[doc = "Level sensitive: ienr enables, ienf selects the active level."]
    Level = 0x01,
}
impl Pmode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pmode {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pmode {
    #[inline(always)]
    fn from(val: u8) -> Pmode {
        Pmode::from_bits(val)
    }
}
impl From<Pmode> for u8 {
    #[inline(always)]
    fn from(val: Pmode) -> u8 {
        Pmode::to_bits(val)
    }
}
#[doc = "Pin interrupt request source."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SelPmatch {
    #[doc = "Pin interrupts: requests come from the pin interrupt registers (isel, ienr, ienf, ...)."]
    PinInterrupt = 0x0,
    #[doc = "Pattern match: interrupt n is raised when the product term ending at slice n matches."]
    PatternMatch = 0x01,
}
impl SelPmatch {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SelPmatch {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SelPmatch {
    #[inline(always)]
    fn from(val: u8) -> SelPmatch {
        SelPmatch::from_bits(val)
    }
}
impl From<SelPmatch> for u8 {
    #[inline(always)]
    fn from(val: SelPmatch) -> u8 {
        SelPmatch::to_bits(val)
    }
}
