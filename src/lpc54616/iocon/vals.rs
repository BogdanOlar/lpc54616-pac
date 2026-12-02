#[doc = "Analog or digital mode."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Digimode {
    #[doc = "Analog mode."]
    Analog = 0x0,
    #[doc = "Digital mode."]
    Digital = 0x01,
}
impl Digimode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Digimode {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Digimode {
    #[inline(always)]
    fn from(val: u8) -> Digimode {
        Digimode::from_bits(val)
    }
}
impl From<Digimode> for u8 {
    #[inline(always)]
    fn from(val: Digimode) -> u8 {
        Digimode::to_bits(val)
    }
}
#[doc = "Pin function. Values 8 to 15 are reserved."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Func {
    #[doc = "Function 0 (GPIO on most pins)."]
    Alt0 = 0x0,
    #[doc = "Function 1."]
    Alt1 = 0x01,
    #[doc = "Function 2."]
    Alt2 = 0x02,
    #[doc = "Function 3."]
    Alt3 = 0x03,
    #[doc = "Function 4."]
    Alt4 = 0x04,
    #[doc = "Function 5."]
    Alt5 = 0x05,
    #[doc = "Function 6."]
    Alt6 = 0x06,
    #[doc = "Function 7."]
    Alt7 = 0x07,
    _RESERVED_8 = 0x08,
    _RESERVED_9 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Func {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Func {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Func {
    #[inline(always)]
    fn from(val: u8) -> Func {
        Func::from_bits(val)
    }
}
impl From<Func> for u8 {
    #[inline(always)]
    fn from(val: Func) -> u8 {
        Func::to_bits(val)
    }
}
#[doc = "Pull-up/pull-down resistor control."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mode {
    #[doc = "No pull-down or pull-up resistor."]
    Inactive = 0x0,
    #[doc = "Pull-down resistor enabled."]
    PullDown = 0x01,
    #[doc = "Pull-up resistor enabled."]
    PullUp = 0x02,
    #[doc = "Repeater mode (bus keeper)."]
    Repeater = 0x03,
}
impl Mode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Mode {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Mode {
    #[inline(always)]
    fn from(val: u8) -> Mode {
        Mode::from_bits(val)
    }
}
impl From<Mode> for u8 {
    #[inline(always)]
    fn from(val: Mode) -> u8 {
        Mode::to_bits(val)
    }
}
#[doc = "Output slew rate."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Slew {
    #[doc = "Standard: slower, more outputs can switch at the same time."]
    Standard = 0x0,
    #[doc = "Fast."]
    Fast = 0x01,
}
impl Slew {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Slew {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Slew {
    #[inline(always)]
    fn from(val: u8) -> Slew {
        Slew::from_bits(val)
    }
}
impl From<Slew> for u8 {
    #[inline(always)]
    fn from(val: Slew) -> u8 {
        Slew::to_bits(val)
    }
}
