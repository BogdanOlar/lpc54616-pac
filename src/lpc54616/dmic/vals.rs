#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dcpole {
    #[doc = "Flat response, no filter."]
    FlatResponse = 0x0,
    #[doc = "155 Hz."]
    Hz155 = 0x01,
    #[doc = "78 Hz."]
    Hz78 = 0x02,
    #[doc = "39 Hz."]
    Hz39 = 0x03,
}
impl Dcpole {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dcpole {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dcpole {
    #[inline(always)]
    fn from(val: u8) -> Dcpole {
        Dcpole::from_bits(val)
    }
}
impl From<Dcpole> for u8 {
    #[inline(always)]
    fn from(val: Dcpole) -> u8 {
        Dcpole::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Hpfs {
    #[doc = "First filter by-pass."]
    Bypass = 0x0,
    #[doc = "High pass filter with -3dB cut-off at 1750Hz."]
    HighPass1750hz = 0x01,
    #[doc = "High pass filter with -3dB cut-off at 215Hz."]
    HighPass215hz = 0x02,
    _RESERVED_3 = 0x03,
}
impl Hpfs {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Hpfs {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Hpfs {
    #[inline(always)]
    fn from(val: u8) -> Hpfs {
        Hpfs::from_bits(val)
    }
}
impl From<Hpfs> for u8 {
    #[inline(always)]
    fn from(val: Hpfs) -> u8 {
        Hpfs::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum PhyFall {
    #[doc = "Capture PDM_DATA on the rising edge of PDM_CLK."]
    RisingEdge = 0x0,
    #[doc = "Capture PDM_DATA on the falling edge of PDM_CLK."]
    FallingEdge = 0x01,
}
impl PhyFall {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> PhyFall {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for PhyFall {
    #[inline(always)]
    fn from(val: u8) -> PhyFall {
        PhyFall::from_bits(val)
    }
}
impl From<PhyFall> for u8 {
    #[inline(always)]
    fn from(val: PhyFall) -> u8 {
        PhyFall::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Resetn {
    #[doc = "Reset the FIFO."]
    Reset = 0x0,
    #[doc = "Normal operation."]
    Normal = 0x01,
}
impl Resetn {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Resetn {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Resetn {
    #[inline(always)]
    fn from(val: u8) -> Resetn {
        Resetn::from_bits(val)
    }
}
impl From<Resetn> for u8 {
    #[inline(always)]
    fn from(val: Resetn) -> u8 {
        Resetn::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum St10 {
    #[doc = "Normal operation, waiting for HWVAD trigger event (stage 0)."]
    Normal = 0x0,
    #[doc = "Reset internal interrupt flag by writing a '1' pulse."]
    Reset = 0x01,
}
impl St10 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> St10 {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for St10 {
    #[inline(always)]
    fn from(val: u8) -> St10 {
        St10::from_bits(val)
    }
}
impl From<St10> for u8 {
    #[inline(always)]
    fn from(val: St10) -> u8 {
        St10::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Use2fs {
    #[doc = "Use 1FS output for PCM data."]
    Use1fs = 0x0,
    #[doc = "Use 2FS output for PCM data."]
    Use2fs = 0x01,
}
impl Use2fs {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Use2fs {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Use2fs {
    #[inline(always)]
    fn from(val: u8) -> Use2fs {
        Use2fs::from_bits(val)
    }
}
impl From<Use2fs> for u8 {
    #[inline(always)]
    fn from(val: Use2fs) -> u8 {
        Use2fs::to_bits(val)
    }
}
