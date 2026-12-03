#[doc = "Error code."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ErrCode {
    #[doc = "No error."]
    NoError = 0x0,
    #[doc = "PID encoding error."]
    PidEncoding = 0x01,
    #[doc = "Unknown PID."]
    PidUnknown = 0x02,
    #[doc = "Unexpected packet."]
    UnexpectedPacket = 0x03,
    #[doc = "Token CRC error."]
    TokenCrc = 0x04,
    #[doc = "Data CRC error."]
    DataCrc = 0x05,
    #[doc = "Time-out."]
    Timeout = 0x06,
    #[doc = "Babble."]
    Babble = 0x07,
    #[doc = "Truncated EOP."]
    TruncatedEop = 0x08,
    #[doc = "NAK sent or received."]
    Nak = 0x09,
    #[doc = "STALL sent."]
    SentStall = 0x0a,
    #[doc = "Overrun."]
    Overrun = 0x0b,
    #[doc = "Empty packet sent."]
    SentEmptyPacket = 0x0c,
    #[doc = "Bit stuffing error."]
    Bitstuff = 0x0d,
    #[doc = "Sync error."]
    Sync = 0x0e,
    #[doc = "Wrong data toggle."]
    WrongDataToggle = 0x0f,
}
impl ErrCode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ErrCode {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ErrCode {
    #[inline(always)]
    fn from(val: u8) -> ErrCode {
        ErrCode::from_bits(val)
    }
}
impl From<ErrCode> for u8 {
    #[inline(always)]
    fn from(val: ErrCode) -> u8 {
        ErrCode::to_bits(val)
    }
}
#[doc = "USB 2.0 test mode (USB 2.0 specification 7.1.20). 6 and 7 are reserved."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum PhyTestMode {
    #[doc = "Normal operation."]
    Disabled = 0x0,
    #[doc = "Test_J."]
    TestJ = 0x01,
    #[doc = "Test_K."]
    TestK = 0x02,
    #[doc = "Test_SE0_NAK."]
    TestSe0Nak = 0x03,
    #[doc = "Test_Packet."]
    TestPacket = 0x04,
    #[doc = "Test_Force_Enable."]
    TestForceEnable = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl PhyTestMode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> PhyTestMode {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for PhyTestMode {
    #[inline(always)]
    fn from(val: u8) -> PhyTestMode {
        PhyTestMode::from_bits(val)
    }
}
impl From<PhyTestMode> for u8 {
    #[inline(always)]
    fn from(val: PhyTestMode) -> u8 {
        PhyTestMode::to_bits(val)
    }
}
#[doc = "Bus speed. 0 and 3 (SuperSpeed) are reserved."]
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Speed {
    _RESERVED_0 = 0x0,
    #[doc = "Full speed (12 Mbit/s)."]
    Full = 0x01,
    #[doc = "High speed (480 Mbit/s)."]
    High = 0x02,
    _RESERVED_3 = 0x03,
}
impl Speed {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Speed {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Speed {
    #[inline(always)]
    fn from(val: u8) -> Speed {
        Speed::from_bits(val)
    }
}
impl From<Speed> for u8 {
    #[inline(always)]
    fn from(val: Speed) -> u8 {
        Speed::to_bits(val)
    }
}
