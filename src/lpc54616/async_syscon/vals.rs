#[doc = "Async APB clock source."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Asyncapbclksela {
    #[doc = "Main clock."]
    MainClock = 0x0,
    #[doc = "FRO 12 MHz."]
    Fro12Mhz = 0x01,
    #[doc = "Audio PLL output (audio_pll_clk)."]
    AudioPllOutput = 0x02,
    #[doc = "Flexcomm 6 function clock (i2c_clk_fc6 in UM10912)."]
    Fc6Fclk = 0x03,
}
impl Asyncapbclksela {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Asyncapbclksela {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Asyncapbclksela {
    #[inline(always)]
    fn from(val: u8) -> Asyncapbclksela {
        Asyncapbclksela::from_bits(val)
    }
}
impl From<Asyncapbclksela> for u8 {
    #[inline(always)]
    fn from(val: Asyncapbclksela) -> u8 {
        Asyncapbclksela::to_bits(val)
    }
}
