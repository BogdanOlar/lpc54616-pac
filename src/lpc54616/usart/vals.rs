#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Clkpol {
    #[doc = "Falling edge. Un_RXD is sampled on the falling edge of SCLK."]
    FallingEdge = 0x0,
    #[doc = "Rising edge. Un_RXD is sampled on the rising edge of SCLK."]
    RisingEdge = 0x01,
}
impl Clkpol {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Clkpol {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Clkpol {
    #[inline(always)]
    fn from(val: u8) -> Clkpol {
        Clkpol::from_bits(val)
    }
}
impl From<Clkpol> for u8 {
    #[inline(always)]
    fn from(val: Clkpol) -> u8 {
        Clkpol::to_bits(val)
    }
}
#[doc = "Data length. 3 is reserved."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Datalen {
    #[doc = "7 data bits."]
    Bits7 = 0x0,
    #[doc = "8 data bits."]
    Bits8 = 0x01,
    #[doc = "9 data bits (the 9th is commonly the address flag, see ctl.addrdet)."]
    Bits9 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Datalen {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Datalen {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Datalen {
    #[inline(always)]
    fn from(val: u8) -> Datalen {
        Datalen::from_bits(val)
    }
}
impl From<Datalen> for u8 {
    #[inline(always)]
    fn from(val: Datalen) -> u8 {
        Datalen::to_bits(val)
    }
}
#[doc = "Parity. 1 is reserved."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Paritysel {
    #[doc = "No parity."]
    NoParity = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "Even parity."]
    Even = 0x02,
    #[doc = "Odd parity."]
    Odd = 0x03,
}
impl Paritysel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Paritysel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Paritysel {
    #[inline(always)]
    fn from(val: u8) -> Paritysel {
        Paritysel::from_bits(val)
    }
}
impl From<Paritysel> for u8 {
    #[inline(always)]
    fn from(val: Paritysel) -> u8 {
        Paritysel::to_bits(val)
    }
}
#[doc = "Stop bits."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Stoplen {
    #[doc = "1 stop bit."]
    Bits1 = 0x0,
    #[doc = "2 stop bits."]
    Bits2 = 0x01,
}
impl Stoplen {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Stoplen {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Stoplen {
    #[inline(always)]
    fn from(val: u8) -> Stoplen {
        Stoplen::from_bits(val)
    }
}
impl From<Stoplen> for u8 {
    #[inline(always)]
    fn from(val: Stoplen) -> u8 {
        Stoplen::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Syncmst {
    #[doc = "Slave. When synchronous mode is enabled, the USART is a slave."]
    Slave = 0x0,
    #[doc = "Master. When synchronous mode is enabled, the USART is a master."]
    Master = 0x01,
}
impl Syncmst {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Syncmst {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Syncmst {
    #[inline(always)]
    fn from(val: u8) -> Syncmst {
        Syncmst::from_bits(val)
    }
}
impl From<Syncmst> for u8 {
    #[inline(always)]
    fn from(val: Syncmst) -> u8 {
        Syncmst::to_bits(val)
    }
}
