#[doc = "CRC polynomial. 3 is also CRC-32."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum CrcPoly {
    #[doc = "CRC-CCITT: x^16 + x^12 + x^5 + 1."]
    CrcCcitt = 0x0,
    #[doc = "CRC-16: x^16 + x^15 + x^2 + 1."]
    Crc16 = 0x01,
    #[doc = "CRC-32 (Ethernet polynomial 0x04C1_1DB7)."]
    Crc32 = 0x02,
    _RESERVED_3 = 0x03,
}
impl CrcPoly {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> CrcPoly {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for CrcPoly {
    #[inline(always)]
    fn from(val: u8) -> CrcPoly {
        CrcPoly::from_bits(val)
    }
}
impl From<CrcPoly> for u8 {
    #[inline(always)]
    fn from(val: CrcPoly) -> u8 {
        CrcPoly::to_bits(val)
    }
}
