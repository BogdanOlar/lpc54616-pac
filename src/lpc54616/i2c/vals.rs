#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Automatchread {
    #[doc = "The expected next operation in Automatic Mode is an I2C write."]
    I2cWrite = 0x0,
    #[doc = "The expected next operation in Automatic Mode is an I2C read."]
    I2cRead = 0x01,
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
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Hscapable {
    #[doc = "Fast-mode plus. The I 2C interface will support Standard-mode, Fast-mode, and Fast-mode Plus, to the extent that the pin electronics support these modes. Any changes that need to be made to the pin controls, such as changing the drive strength or filtering, must be made by software via the IOCON register associated with each I2C pin,."]
    FastModePlus = 0x0,
    #[doc = "High-speed. In addition to Standard-mode, Fast-mode, and Fast-mode Plus, the I 2C interface will support High-speed mode to the extent that the pin electronics support these modes. See Section 25.7.2.2 for more information."]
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
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mstsclhigh {
    #[doc = "2 clocks. Minimum SCL high time is 2 clock of the I2C clock pre-divider."]
    Clocks2 = 0x0,
    #[doc = "3 clocks. Minimum SCL high time is 3 clocks of the I2C clock pre-divider."]
    Clocks3 = 0x01,
    #[doc = "4 clocks. Minimum SCL high time is 4 clock of the I2C clock pre-divider."]
    Clocks4 = 0x02,
    #[doc = "5 clocks. Minimum SCL high time is 5 clock of the I2C clock pre-divider."]
    Clocks5 = 0x03,
    #[doc = "6 clocks. Minimum SCL high time is 6 clock of the I2C clock pre-divider."]
    Clocks6 = 0x04,
    #[doc = "7 clocks. Minimum SCL high time is 7 clock of the I2C clock pre-divider."]
    Clocks7 = 0x05,
    #[doc = "8 clocks. Minimum SCL high time is 8 clock of the I2C clock pre-divider."]
    Clocks8 = 0x06,
    #[doc = "9 clocks. Minimum SCL high time is 9 clocks of the I2C clock pre-divider."]
    Clocks9 = 0x07,
}
impl Mstsclhigh {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Mstsclhigh {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Mstsclhigh {
    #[inline(always)]
    fn from(val: u8) -> Mstsclhigh {
        Mstsclhigh::from_bits(val)
    }
}
impl From<Mstsclhigh> for u8 {
    #[inline(always)]
    fn from(val: Mstsclhigh) -> u8 {
        Mstsclhigh::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mstscllow {
    #[doc = "2 clocks. Minimum SCL low time is 2 clocks of the I2C clock pre-divider."]
    Clocks2 = 0x0,
    #[doc = "3 clocks. Minimum SCL low time is 3 clocks of the I2C clock pre-divider."]
    Clocks3 = 0x01,
    #[doc = "4 clocks. Minimum SCL low time is 4 clocks of the I2C clock pre-divider."]
    Clocks4 = 0x02,
    #[doc = "5 clocks. Minimum SCL low time is 5 clocks of the I2C clock pre-divider."]
    Clocks5 = 0x03,
    #[doc = "6 clocks. Minimum SCL low time is 6 clocks of the I2C clock pre-divider."]
    Clocks6 = 0x04,
    #[doc = "7 clocks. Minimum SCL low time is 7 clocks of the I2C clock pre-divider."]
    Clocks7 = 0x05,
    #[doc = "8 clocks. Minimum SCL low time is 8 clocks of the I2C clock pre-divider."]
    Clocks8 = 0x06,
    #[doc = "9 clocks. Minimum SCL low time is 9 clocks of the I2C clock pre-divider."]
    Clocks9 = 0x07,
}
impl Mstscllow {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Mstscllow {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Mstscllow {
    #[inline(always)]
    fn from(val: u8) -> Mstscllow {
        Mstscllow::from_bits(val)
    }
}
impl From<Mstscllow> for u8 {
    #[inline(always)]
    fn from(val: Mstscllow) -> u8 {
        Mstscllow::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mststate {
    #[doc = "Idle. The Master function is available to be used for a new transaction."]
    Idle = 0x0,
    #[doc = "Receive ready. Received data available (Master Receiver mode). Address plus Read was previously sent and Acknowledged by slave."]
    ReceiveReady = 0x01,
    #[doc = "Transmit ready. Data can be transmitted (Master Transmitter mode). Address plus Write was previously sent and Acknowledged by slave."]
    TransmitReady = 0x02,
    #[doc = "NACK Address. Slave NACKed address."]
    NackAddress = 0x03,
    #[doc = "NACK Data. Slave NACKed transmitted data."]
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
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Qualmode0 {
    #[doc = "Mask. The SLVQUAL0 field is used as a logical mask for matching address 0."]
    Mask = 0x0,
    #[doc = "Extend. The SLVQUAL0 field is used to extend address 0 matching in a range of addresses."]
    Extend = 0x01,
}
impl Qualmode0 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Qualmode0 {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Qualmode0 {
    #[inline(always)]
    fn from(val: u8) -> Qualmode0 {
        Qualmode0::from_bits(val)
    }
}
impl From<Qualmode0> for u8 {
    #[inline(always)]
    fn from(val: Qualmode0) -> u8 {
        Qualmode0::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Slvidx {
    #[doc = "Address 0. Slave address 0 was matched."]
    Address0 = 0x0,
    #[doc = "Address 1. Slave address 1 was matched."]
    Address1 = 0x01,
    #[doc = "Address 2. Slave address 2 was matched."]
    Address2 = 0x02,
    #[doc = "Address 3. Slave address 3 was matched."]
    Address3 = 0x03,
}
impl Slvidx {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Slvidx {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Slvidx {
    #[inline(always)]
    fn from(val: u8) -> Slvidx {
        Slvidx::from_bits(val)
    }
}
impl From<Slvidx> for u8 {
    #[inline(always)]
    fn from(val: Slvidx) -> u8 {
        Slvidx::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Slvstate {
    #[doc = "Slave address. Address plus R/W received. At least one of the four slave addresses has been matched by hardware."]
    SlaveAddress = 0x0,
    #[doc = "Slave receive. Received data is available (Slave Receiver mode)."]
    SlaveReceive = 0x01,
    #[doc = "Slave transmit. Data can be transmitted (Slave Transmitter mode)."]
    SlaveTransmit = 0x02,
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
