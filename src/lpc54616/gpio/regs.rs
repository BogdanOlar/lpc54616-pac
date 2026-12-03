#[doc = "Byte pin register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct B(pub u8);
impl B {
    #[doc = "Read: pin level. Write: output bit."]
    #[must_use]
    #[inline(always)]
    pub const fn pbyte(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Read: pin level. Write: output bit."]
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
