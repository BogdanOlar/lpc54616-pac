#[doc = "GPIO grouped interrupt control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "Group interrupt status. This bit is cleared by writing a one to it. Writing zero has no effect."]
    #[must_use]
    #[inline(always)]
    pub const fn int(&self) -> super::vals::Int {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::Int::from_bits(val as u8)
    }
    #[doc = "Group interrupt status. This bit is cleared by writing a one to it. Writing zero has no effect."]
    #[inline(always)]
    pub const fn set_int(&mut self, val: super::vals::Int) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
    #[doc = "Combine enabled inputs for group interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn comb(&self) -> super::vals::Comb {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::Comb::from_bits(val as u8)
    }
    #[doc = "Combine enabled inputs for group interrupt."]
    #[inline(always)]
    pub const fn set_comb(&mut self, val: super::vals::Comb) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
    #[doc = "Group interrupt trigger."]
    #[must_use]
    #[inline(always)]
    pub const fn trig(&self) -> super::vals::Trig {
        let val = (self.0 >> 2usize) & 0x01;
        super::vals::Trig::from_bits(val as u8)
    }
    #[doc = "Group interrupt trigger."]
    #[inline(always)]
    pub const fn set_trig(&mut self, val: super::vals::Trig) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
    }
}
impl Default for Ctrl {
    #[inline(always)]
    fn default() -> Ctrl {
        Ctrl(0)
    }
}
impl core::fmt::Debug for Ctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ctrl")
            .field("int", &self.int())
            .field("comb", &self.comb())
            .field("trig", &self.trig())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctrl {{ int: {:?}, comb: {:?}, trig: {:?} }}",
            self.int(),
            self.comb(),
            self.trig()
        )
    }
}
