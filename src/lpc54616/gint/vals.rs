#[doc = "Combination of the enabled inputs."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Comb {
    #[doc = "Interrupt when any enabled input is active."]
    Or = 0x0,
    #[doc = "Interrupt when all enabled inputs are active."]
    And = 0x01,
}
impl Comb {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Comb {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Comb {
    #[inline(always)]
    fn from(val: u8) -> Comb {
        Comb::from_bits(val)
    }
}
impl From<Comb> for u8 {
    #[inline(always)]
    fn from(val: Comb) -> u8 {
        Comb::to_bits(val)
    }
}
#[doc = "Group interrupt trigger."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Trig {
    #[doc = "Edge triggered."]
    Edge = 0x0,
    #[doc = "Level triggered."]
    Level = 0x01,
}
impl Trig {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Trig {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Trig {
    #[inline(always)]
    fn from(val: u8) -> Trig {
        Trig::from_bits(val)
    }
}
impl From<Trig> for u8 {
    #[inline(always)]
    fn from(val: Trig) -> u8 {
        Trig::to_bits(val)
    }
}
