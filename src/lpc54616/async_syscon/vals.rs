#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Sel {
    #[doc = "Main clock (main_clk)."]
    MainClock = 0x0,
    #[doc = "FRO 12 MHz (fro_12m)."]
    Fro12Mhz = 0x01,
    #[doc = "Audio PLL clock.(AUDPLL_BYPASS)."]
    AudioPllClock = 0x02,
    #[doc = "fc6 fclk (fc6_fclk)."]
    Fc6Fclk = 0x03,
}
impl Sel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Sel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Sel {
    #[inline(always)]
    fn from(val: u8) -> Sel {
        Sel::from_bits(val)
    }
}
impl From<Sel> for u8 {
    #[inline(always)]
    fn from(val: Sel) -> u8 {
        Sel::to_bits(val)
    }
}
