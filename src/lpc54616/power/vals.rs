#[doc = "Regulator output voltage, 0.65 V + 50 mV * value (SDK voltage_level_t)."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum VoltageLevel {
    #[doc = "0.65 V."]
    V0650 = 0x0,
    #[doc = "0.70 V."]
    V0700 = 0x01,
    #[doc = "0.75 V."]
    V0750 = 0x02,
    #[doc = "0.80 V."]
    V0800 = 0x03,
    #[doc = "0.85 V."]
    V0850 = 0x04,
    #[doc = "0.90 V."]
    V0900 = 0x05,
    #[doc = "0.95 V."]
    V0950 = 0x06,
    #[doc = "1.00 V."]
    V1000 = 0x07,
    #[doc = "1.05 V."]
    V1050 = 0x08,
    #[doc = "1.10 V."]
    V1100 = 0x09,
    #[doc = "1.15 V."]
    V1150 = 0x0a,
    #[doc = "1.20 V."]
    V1200 = 0x0b,
    #[doc = "1.25 V."]
    V1250 = 0x0c,
    #[doc = "1.30 V."]
    V1300 = 0x0d,
    #[doc = "1.35 V."]
    V1350 = 0x0e,
    #[doc = "1.40 V."]
    V1400 = 0x0f,
}
impl VoltageLevel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> VoltageLevel {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for VoltageLevel {
    #[inline(always)]
    fn from(val: u8) -> VoltageLevel {
        VoltageLevel::from_bits(val)
    }
}
impl From<VoltageLevel> for u8 {
    #[inline(always)]
    fn from(val: VoltageLevel) -> u8 {
        VoltageLevel::to_bits(val)
    }
}
