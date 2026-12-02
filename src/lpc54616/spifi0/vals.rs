#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum CmdFieldform {
    #[doc = "All serial. All fields of the command are serial."]
    AllSerial = 0x0,
    #[doc = "Quad/dual data. Data field is quad/dual, other fields are serial."]
    QuadDualData = 0x01,
    #[doc = "Serial opcode. Opcode field is serial. Other fields are quad/dual."]
    SerialOpcode = 0x02,
    #[doc = "All quad/dual. All fields of the command are in quad/dual format."]
    AllQuadDual = 0x03,
}
impl CmdFieldform {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> CmdFieldform {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for CmdFieldform {
    #[inline(always)]
    fn from(val: u8) -> CmdFieldform {
        CmdFieldform::from_bits(val)
    }
}
impl From<CmdFieldform> for u8 {
    #[inline(always)]
    fn from(val: CmdFieldform) -> u8 {
        CmdFieldform::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum CmdFrameform {
    _RESERVED_0 = 0x0,
    #[doc = "Opcode. Opcode only, no address."]
    Opcode = 0x01,
    #[doc = "Opcode one byte. Opcode, least significant byte of address."]
    Opcode1Byte = 0x02,
    #[doc = "Opcode two bytes. Opcode, two least significant bytes of address."]
    Opcode2Bytes = 0x03,
    #[doc = "Opcode three bytes. Opcode, three least significant bytes of address."]
    Opcode3Bytes = 0x04,
    #[doc = "Opcode four bytes. Opcode, 4 bytes of address."]
    Opcode4Bytes = 0x05,
    #[doc = "No opcode three bytes. No opcode, 3 least significant bytes of address."]
    NoOpcode3Bytes = 0x06,
    #[doc = "No opcode four bytes. No opcode, 4 bytes of address."]
    NoOpcode4Bytes = 0x07,
}
impl CmdFrameform {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> CmdFrameform {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for CmdFrameform {
    #[inline(always)]
    fn from(val: u8) -> CmdFrameform {
        CmdFrameform::from_bits(val)
    }
}
impl From<CmdFrameform> for u8 {
    #[inline(always)]
    fn from(val: CmdFrameform) -> u8 {
        CmdFrameform::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dout {
    #[doc = "Input from serial flash."]
    Input = 0x0,
    #[doc = "Output to serial flash."]
    Output = 0x01,
}
impl Dout {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dout {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dout {
    #[inline(always)]
    fn from(val: u8) -> Dout {
        Dout::from_bits(val)
    }
}
impl From<Dout> for u8 {
    #[inline(always)]
    fn from(val: Dout) -> u8 {
        Dout::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dual {
    #[doc = "Quad protocol. This protocol uses IO3:0."]
    Quad = 0x0,
    #[doc = "Dual protocol. This protocol uses IO1:0."]
    Dual = 0x01,
}
impl Dual {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dual {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dual {
    #[inline(always)]
    fn from(val: u8) -> Dual {
        Dual::from_bits(val)
    }
}
impl From<Dual> for u8 {
    #[inline(always)]
    fn from(val: Dual) -> u8 {
        Dual::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Fbclk {
    #[doc = "Internal clock. The SPIFI samples read data using an internal clock."]
    InternalClock = 0x0,
    #[doc = "Feedback clock. Read data is sampled using a feedback clock from the SCK pin. This allows slightly more time for each received bit. MODE3, RFCLK, and FBCLK should not all be 1, because in this case there is no final falling edge on SCK on which to sample the last data bit of the frame."]
    FeedbackClock = 0x01,
}
impl Fbclk {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Fbclk {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Fbclk {
    #[inline(always)]
    fn from(val: u8) -> Fbclk {
        Fbclk::from_bits(val)
    }
}
impl From<Fbclk> for u8 {
    #[inline(always)]
    fn from(val: Fbclk) -> u8 {
        Fbclk::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum McmdFieldform {
    #[doc = "All serial. All fields of the command are serial."]
    AllSerial = 0x0,
    #[doc = "Quad/dual data. Data field is quad/dual, other fields are serial."]
    QuadDualData = 0x01,
    #[doc = "Serial opcode. Opcode field is serial. Other fields are quad/dual."]
    SerialOpcode = 0x02,
    #[doc = "All quad/dual. All fields of the command are in quad/dual format."]
    AllQuadDual = 0x03,
}
impl McmdFieldform {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> McmdFieldform {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for McmdFieldform {
    #[inline(always)]
    fn from(val: u8) -> McmdFieldform {
        McmdFieldform::from_bits(val)
    }
}
impl From<McmdFieldform> for u8 {
    #[inline(always)]
    fn from(val: McmdFieldform) -> u8 {
        McmdFieldform::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum McmdFrameform {
    _RESERVED_0 = 0x0,
    #[doc = "Opcode. Opcode only, no address."]
    Opcode = 0x01,
    #[doc = "Opcode one byte. Opcode, least-significant byte of address."]
    Opcode1Byte = 0x02,
    #[doc = "Opcode two bytes. Opcode, 2 least-significant bytes of address."]
    Opcode2Bytes = 0x03,
    #[doc = "Opcode three bytes. Opcode, 3 least-significant bytes of address."]
    Opcode3Bytes = 0x04,
    #[doc = "Opcode four bytes. Opcode, 4 bytes of address."]
    Opcode4Bytes = 0x05,
    #[doc = "No opcode three bytes. No opcode, 3 least-significant bytes of address."]
    NoOpcode3Bytes = 0x06,
    #[doc = "No opcode, 4 bytes of address."]
    NoOpcode4Bytes = 0x07,
}
impl McmdFrameform {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> McmdFrameform {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for McmdFrameform {
    #[inline(always)]
    fn from(val: u8) -> McmdFrameform {
        McmdFrameform::from_bits(val)
    }
}
impl From<McmdFrameform> for u8 {
    #[inline(always)]
    fn from(val: McmdFrameform) -> u8 {
        McmdFrameform::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mode3 {
    #[doc = "SCK LOW. The SPIFI drives SCK low after the rising edge at which the last bit of each command is captured, and keeps it low while CS is HIGH."]
    SckLow = 0x0,
    #[doc = "SCK HIGH. the SPIFI keeps SCK high after the rising edge for the last bit of each command and while CS is HIGH, and drives it low after it drives CS LOW. (Known serial flash devices can handle either mode, but some devices may require a particular mode for proper operation.) MODE3, RFCLK, and FBCLK should not all be 1, because in this case there is no final falling edge on SCK on which to sample the last data bit of the frame."]
    SckHigh = 0x01,
}
impl Mode3 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Mode3 {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Mode3 {
    #[inline(always)]
    fn from(val: u8) -> Mode3 {
        Mode3::from_bits(val)
    }
}
impl From<Mode3> for u8 {
    #[inline(always)]
    fn from(val: Mode3) -> u8 {
        Mode3::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum PrftchDis {
    #[doc = "Enable. Cache prefetching enabled."]
    Enable = 0x0,
    #[doc = "Disable. Disables prefetching of cache lines."]
    Disable = 0x01,
}
impl PrftchDis {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> PrftchDis {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for PrftchDis {
    #[inline(always)]
    fn from(val: u8) -> PrftchDis {
        PrftchDis::from_bits(val)
    }
}
impl From<PrftchDis> for u8 {
    #[inline(always)]
    fn from(val: PrftchDis) -> u8 {
        PrftchDis::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Rfclk {
    #[doc = "Rising edge. Read data is sampled on rising edges on the clock, as in classic SPI operation."]
    RisingEdge = 0x0,
    #[doc = "Falling edge. Read data is sampled on falling edges of the clock, allowing a full serial clock of of time in order to maximize the serial clock frequency. MODE3, RFCLK, and FBCLK should not all be 1, because in this case there is no final falling edge on SCK on which to sample the last data bit of the frame."]
    FallingEdge = 0x01,
}
impl Rfclk {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Rfclk {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Rfclk {
    #[inline(always)]
    fn from(val: u8) -> Rfclk {
        Rfclk::from_bits(val)
    }
}
impl From<Rfclk> for u8 {
    #[inline(always)]
    fn from(val: Rfclk) -> u8 {
        Rfclk::to_bits(val)
    }
}
