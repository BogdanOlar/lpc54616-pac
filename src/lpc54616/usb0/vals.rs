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
