#[doc = "Byte pin registers for all port 0 and 1 GPIO pins."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct B(pub u8);
impl B {
    #[doc = "Read: state of the pin PIOm_n, regardless of direction, masking, or alternate function, except that pins configured as analog I/O always read as 0. One register for each port pin. Supported pins depends on the specific device and package. Write: loads the pin's output bit. One register for each port pin. Supported pins depends on the specific device and package."]
    #[must_use]
    #[inline(always)]
    pub const fn pbyte(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Read: state of the pin PIOm_n, regardless of direction, masking, or alternate function, except that pins configured as analog I/O always read as 0. One register for each port pin. Supported pins depends on the specific device and package. Write: loads the pin's output bit. One register for each port pin. Supported pins depends on the specific device and package."]
    #[inline(always)]
    pub const fn set_pbyte(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
}
impl Default for B {
    #[inline(always)]
    fn default() -> B {
        B(0)
    }
}
impl core::fmt::Debug for B {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("B").field("pbyte", &self.pbyte()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for B {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "B {{ pbyte: {=bool:?} }}", self.pbyte())
    }
}
#[doc = "Clear pin direction bits for port."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dirclr(pub u32);
impl Dirclr {
    #[doc = "Clear direction bits (bit 0 = PIOn_0, bit 1 = PIOn_1, etc.). Supported pins depends on the specific device and package. 0 = No operation. 1 = Clear direction bit."]
    #[must_use]
    #[inline(always)]
    pub const fn dirclrp(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x1fff_ffff;
        val as u32
    }
    #[doc = "Clear direction bits (bit 0 = PIOn_0, bit 1 = PIOn_1, etc.). Supported pins depends on the specific device and package. 0 = No operation. 1 = Clear direction bit."]
    #[inline(always)]
    pub const fn set_dirclrp(&mut self, val: u32) {
        self.0 = (self.0 & !(0x1fff_ffff << 0usize)) | (((val as u32) & 0x1fff_ffff) << 0usize);
    }
}
impl Default for Dirclr {
    #[inline(always)]
    fn default() -> Dirclr {
        Dirclr(0)
    }
}
impl core::fmt::Debug for Dirclr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dirclr")
            .field("dirclrp", &self.dirclrp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dirclr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dirclr {{ dirclrp: {=u32:?} }}", self.dirclrp())
    }
}
#[doc = "Toggle pin direction bits for port."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dirnot(pub u32);
impl Dirnot {
    #[doc = "Toggle direction bits (bit 0 = PIOn_0, bit 1 = PIOn_1, etc.). Supported pins depends on the specific device and package. 0 = no operation. 1 = Toggle direction bit."]
    #[must_use]
    #[inline(always)]
    pub const fn dirnotp(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x1fff_ffff;
        val as u32
    }
    #[doc = "Toggle direction bits (bit 0 = PIOn_0, bit 1 = PIOn_1, etc.). Supported pins depends on the specific device and package. 0 = no operation. 1 = Toggle direction bit."]
    #[inline(always)]
    pub const fn set_dirnotp(&mut self, val: u32) {
        self.0 = (self.0 & !(0x1fff_ffff << 0usize)) | (((val as u32) & 0x1fff_ffff) << 0usize);
    }
}
impl Default for Dirnot {
    #[inline(always)]
    fn default() -> Dirnot {
        Dirnot(0)
    }
}
impl core::fmt::Debug for Dirnot {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dirnot")
            .field("dirnotp", &self.dirnotp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dirnot {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dirnot {{ dirnotp: {=u32:?} }}", self.dirnotp())
    }
}
#[doc = "Set pin direction bits for port."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dirset(pub u32);
impl Dirset {
    #[doc = "Set direction bits (bit 0 = PIOn_0, bit 1 = PIOn_1, etc.). Supported pins depends on the specific device and package. 0 = No operation. 1 = Set direction bit."]
    #[must_use]
    #[inline(always)]
    pub const fn dirsetp(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x1fff_ffff;
        val as u32
    }
    #[doc = "Set direction bits (bit 0 = PIOn_0, bit 1 = PIOn_1, etc.). Supported pins depends on the specific device and package. 0 = No operation. 1 = Set direction bit."]
    #[inline(always)]
    pub const fn set_dirsetp(&mut self, val: u32) {
        self.0 = (self.0 & !(0x1fff_ffff << 0usize)) | (((val as u32) & 0x1fff_ffff) << 0usize);
    }
}
impl Default for Dirset {
    #[inline(always)]
    fn default() -> Dirset {
        Dirset(0)
    }
}
impl core::fmt::Debug for Dirset {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dirset")
            .field("dirsetp", &self.dirsetp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dirset {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dirset {{ dirsetp: {=u32:?} }}", self.dirsetp())
    }
}
