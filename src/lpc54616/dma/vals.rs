#[doc = "Address increment per transfer."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Increment {
    #[doc = "No increment (peripheral data register)."]
    NoIncrement = 0x0,
    #[doc = "1 x width (memory buffer)."]
    WidthX1 = 0x01,
    #[doc = "2 x width."]
    WidthX2 = 0x02,
    #[doc = "4 x width."]
    WidthX4 = 0x03,
}
impl Increment {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Increment {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Increment {
    #[inline(always)]
    fn from(val: u8) -> Increment {
        Increment::from_bits(val)
    }
}
impl From<Increment> for u8 {
    #[inline(always)]
    fn from(val: Increment) -> u8 {
        Increment::to_bits(val)
    }
}
#[doc = "Hardware trigger polarity."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Trigpol {
    #[doc = "Active low (level) or falling edge (edge)."]
    ActiveLowFalling = 0x0,
    #[doc = "Active high (level) or rising edge (edge)."]
    ActiveHighRising = 0x01,
}
impl Trigpol {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Trigpol {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Trigpol {
    #[inline(always)]
    fn from(val: u8) -> Trigpol {
        Trigpol::from_bits(val)
    }
}
impl From<Trigpol> for u8 {
    #[inline(always)]
    fn from(val: Trigpol) -> u8 {
        Trigpol::to_bits(val)
    }
}
#[doc = "Hardware trigger type."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Trigtype {
    #[doc = "Edge triggered: a trigger starts the transfers configured for one trigger."]
    Edge = 0x0,
    #[doc = "Level triggered: transfers continue while the trigger is asserted (pausing only after the current burst)."]
    Level = 0x01,
}
impl Trigtype {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Trigtype {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Trigtype {
    #[inline(always)]
    fn from(val: u8) -> Trigtype {
        Trigtype::from_bits(val)
    }
}
impl From<Trigtype> for u8 {
    #[inline(always)]
    fn from(val: Trigtype) -> u8 {
        Trigtype::to_bits(val)
    }
}
#[doc = "Transfer width. 3 is reserved."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Width {
    #[doc = "8-bit transfers."]
    Bit8 = 0x0,
    #[doc = "16-bit transfers (2-byte aligned addresses)."]
    Bit16 = 0x01,
    #[doc = "32-bit transfers (4-byte aligned addresses)."]
    Bit32 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Width {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Width {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Width {
    #[inline(always)]
    fn from(val: u8) -> Width {
        Width::from_bits(val)
    }
}
impl From<Width> for u8 {
    #[inline(always)]
    fn from(val: Width) -> u8 {
        Width::to_bits(val)
    }
}
