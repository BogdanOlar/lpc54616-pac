#[doc = "Clock phase. With Cpol: mode 0 = (Low, CaptureOnFirst), 1 = (Low, CaptureOnSecond), 2 = (High, CaptureOnFirst), 3 = (High, CaptureOnSecond)."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Cpha {
    #[doc = "Capture data on the first SCK edge of a transfer (away from the rest level), change it on the following edge. UM10912/SVD name: Change."]
    CaptureOnFirst = 0x0,
    #[doc = "Change data on the first SCK edge, capture it on the following edge. UM10912/SVD name: Capture."]
    CaptureOnSecond = 0x01,
}
impl Cpha {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Cpha {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Cpha {
    #[inline(always)]
    fn from(val: u8) -> Cpha {
        Cpha::from_bits(val)
    }
}
impl From<Cpha> for u8 {
    #[inline(always)]
    fn from(val: Cpha) -> u8 {
        Cpha::to_bits(val)
    }
}
#[doc = "Clock polarity."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Cpol {
    #[doc = "SCK rests low."]
    Low = 0x0,
    #[doc = "SCK rests high."]
    High = 0x01,
}
impl Cpol {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Cpol {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Cpol {
    #[inline(always)]
    fn from(val: u8) -> Cpol {
        Cpol::from_bits(val)
    }
}
impl From<Cpol> for u8 {
    #[inline(always)]
    fn from(val: Cpol) -> u8 {
        Cpol::to_bits(val)
    }
}
#[doc = "SPI mode."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Master {
    #[doc = "Slave: SCK, MOSI and SSEL are inputs, MISO is an output."]
    Slave = 0x0,
    #[doc = "Master: SCK, MOSI and SSEL are outputs, MISO is an input."]
    Master = 0x01,
}
impl Master {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Master {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Master {
    #[inline(always)]
    fn from(val: u8) -> Master {
        Master::from_bits(val)
    }
}
impl From<Master> for u8 {
    #[inline(always)]
    fn from(val: Master) -> u8 {
        Master::to_bits(val)
    }
}
#[doc = "SSEL polarity."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Spol {
    #[doc = "Active low."]
    Low = 0x0,
    #[doc = "Active high."]
    High = 0x01,
}
impl Spol {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Spol {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Spol {
    #[inline(always)]
    fn from(val: u8) -> Spol {
        Spol::from_bits(val)
    }
}
impl From<Spol> for u8 {
    #[inline(always)]
    fn from(val: Spol) -> u8 {
        Spol::to_bits(val)
    }
}
#[doc = "Slave select state (the pin level follows cfg.spol(n))."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ssel {
    #[doc = "Asserted."]
    Asserted = 0x0,
    #[doc = "Not asserted."]
    NotAsserted = 0x01,
}
impl Ssel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ssel {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ssel {
    #[inline(always)]
    fn from(val: u8) -> Ssel {
        Ssel::from_bits(val)
    }
}
impl From<Ssel> for u8 {
    #[inline(always)]
    fn from(val: Ssel) -> u8 {
        Ssel::to_bits(val)
    }
}
