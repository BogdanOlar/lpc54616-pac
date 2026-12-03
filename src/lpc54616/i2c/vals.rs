#[doc = "Transfer direction for autoack."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Automatchread {
    #[doc = "The master writes."]
    Write = 0x0,
    #[doc = "The master reads."]
    Read = 0x01,
}
impl Automatchread {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Automatchread {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Automatchread {
    #[inline(always)]
    fn from(val: u8) -> Automatchread {
        Automatchread::from_bits(val)
    }
}
impl From<Automatchread> for u8 {
    #[inline(always)]
    fn from(val: Automatchread) -> u8 {
        Automatchread::to_bits(val)
    }
}
#[doc = "SCL low or high time multiplier, in I2C function clocks (UM10912 27.7.2.1)."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Clocks {
    #[doc = "2 clocks."]
    Clocks2 = 0x0,
    #[doc = "3 clocks."]
    Clocks3 = 0x01,
    #[doc = "4 clocks."]
    Clocks4 = 0x02,
    #[doc = "5 clocks."]
    Clocks5 = 0x03,
    #[doc = "6 clocks."]
    Clocks6 = 0x04,
    #[doc = "7 clocks."]
    Clocks7 = 0x05,
    #[doc = "8 clocks."]
    Clocks8 = 0x06,
    #[doc = "9 clocks (reset value)."]
    Clocks9 = 0x07,
}
impl Clocks {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Clocks {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Clocks {
    #[inline(always)]
    fn from(val: u8) -> Clocks {
        Clocks::from_bits(val)
    }
}
impl From<Clocks> for u8 {
    #[inline(always)]
    fn from(val: Clocks) -> u8 {
        Clocks::to_bits(val)
    }
}
#[doc = "Supported bus modes."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Hscapable {
    #[doc = "Standard, Fast and Fast-mode Plus (pin drive and filtering set in IOCON)."]
    FastModePlus = 0x0,
    #[doc = "Also High-speed mode: addresses are then acknowledged by the hardware."]
    HighSpeed = 0x01,
}
impl Hscapable {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Hscapable {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Hscapable {
    #[inline(always)]
    fn from(val: u8) -> Hscapable {
        Hscapable::from_bits(val)
    }
}
impl From<Hscapable> for u8 {
    #[inline(always)]
    fn from(val: Hscapable) -> u8 {
        Hscapable::to_bits(val)
    }
}
#[doc = "Master state. 5 to 7 are reserved."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mststate {
    #[doc = "Idle: send a Start, or disable the mstpending interrupt."]
    Idle = 0x0,
    #[doc = "Received data available (address + read was acknowledged): read it, then continue, Stop or repeated Start. DMA allowed."]
    ReceiveReady = 0x01,
    #[doc = "Data can be sent (address + write was acknowledged): write it and continue, or Stop or repeated Start. DMA allowed."]
    TransmitReady = 0x02,
    #[doc = "The slave NACKed the address: Stop or repeated Start."]
    NackAddress = 0x03,
    #[doc = "The slave NACKed sent data: Stop or repeated Start."]
    NackData = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl Mststate {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Mststate {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Mststate {
    #[inline(always)]
    fn from(val: u8) -> Mststate {
        Mststate::from_bits(val)
    }
}
impl From<Mststate> for u8 {
    #[inline(always)]
    fn from(val: Mststate) -> u8 {
        Mststate::to_bits(val)
    }
}
#[doc = "Slave address 0 qualifier mode."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Qualmode {
    #[doc = "Mask: address bits set in slvqual0 always match."]
    Mask = 0x0,
    #[doc = "Range: addresses from slvadr(0) to slvqual0 match."]
    Extend = 0x01,
}
impl Qualmode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Qualmode {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Qualmode {
    #[inline(always)]
    fn from(val: u8) -> Qualmode {
        Qualmode::from_bits(val)
    }
}
impl From<Qualmode> for u8 {
    #[inline(always)]
    fn from(val: Qualmode) -> u8 {
        Qualmode::to_bits(val)
    }
}
#[doc = "Slave state. 3 is reserved."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Slvstate {
    #[doc = "Address + R/W received and matched: ACK (slvcontinue) or NACK (slvnack) it."]
    Address = 0x0,
    #[doc = "Received data available: read it, then ACK or NACK. DMA allowed."]
    Receive = 0x01,
    #[doc = "Data can be sent: write it. DMA allowed. A master NACK deselects the slave."]
    Transmit = 0x02,
    _RESERVED_3 = 0x03,
}
impl Slvstate {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Slvstate {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Slvstate {
    #[inline(always)]
    fn from(val: u8) -> Slvstate {
        Slvstate::from_bits(val)
    }
}
impl From<Slvstate> for u8 {
    #[inline(always)]
    fn from(val: Slvstate) -> u8 {
        Slvstate::to_bits(val)
    }
}
