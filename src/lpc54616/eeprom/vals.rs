#[doc = "Automatic erase/program mode. 3 is reserved."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Autoprog {
    #[doc = "Off: program with cmd."]
    Off = 0x0,
    #[doc = "Program after every word written."]
    Word = 0x01,
    #[doc = "Program after a write to the last word of a page."]
    LastWord = 0x02,
    _RESERVED_3 = 0x03,
}
impl Autoprog {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Autoprog {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Autoprog {
    #[inline(always)]
    fn from(val: u8) -> Autoprog {
        Autoprog::from_bits(val)
    }
}
impl From<Autoprog> for u8 {
    #[inline(always)]
    fn from(val: Autoprog) -> u8 {
        Autoprog::to_bits(val)
    }
}
#[doc = "EEPROM command. All other values are reserved."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Cmd {
    _RESERVED_0 = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    #[doc = "Erase/program the page."]
    EraseProgram = 0x06,
    _RESERVED_7 = 0x07,
}
impl Cmd {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Cmd {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Cmd {
    #[inline(always)]
    fn from(val: u8) -> Cmd {
        Cmd::from_bits(val)
    }
}
impl From<Cmd> for u8 {
    #[inline(always)]
    fn from(val: Cmd) -> u8 {
        Cmd::to_bits(val)
    }
}
