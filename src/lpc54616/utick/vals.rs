#[doc = "Capture edge."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Cappol {
    #[doc = "Rising edge."]
    Rising = 0x0,
    #[doc = "Falling edge."]
    Falling = 0x01,
}
impl Cappol {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Cappol {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Cappol {
    #[inline(always)]
    fn from(val: u8) -> Cappol {
        Cappol::from_bits(val)
    }
}
impl From<Cappol> for u8 {
    #[inline(always)]
    fn from(val: Cappol) -> u8 {
        Cappol::to_bits(val)
    }
}
