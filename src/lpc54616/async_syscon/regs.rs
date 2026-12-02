#[doc = "Async peripheral clock control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Asyncapbclkctrl(pub u32);
impl Asyncapbclkctrl {
    #[doc = "Controls the clock for CTIMER3. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ctimer3(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Controls the clock for CTIMER3. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_ctimer3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Controls the clock for CTIMER4. 0 = Disable; 1 = Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ctimer4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Controls the clock for CTIMER4. 0 = Disable; 1 = Enable."]
    #[inline(always)]
    pub const fn set_ctimer4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
}
impl Default for Asyncapbclkctrl {
    #[inline(always)]
    fn default() -> Asyncapbclkctrl {
        Asyncapbclkctrl(0)
    }
}
impl core::fmt::Debug for Asyncapbclkctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Asyncapbclkctrl")
            .field("ctimer3", &self.ctimer3())
            .field("ctimer4", &self.ctimer4())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Asyncapbclkctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Asyncapbclkctrl {{ ctimer3: {=bool:?}, ctimer4: {=bool:?} }}",
            self.ctimer3(),
            self.ctimer4()
        )
    }
}
#[doc = "Async APB clock source select A."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Asyncapbclksela(pub u32);
impl Asyncapbclksela {
    #[doc = "Clock source for asynchronous clock source selector A."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::Sel {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Sel::from_bits(val as u8)
    }
    #[doc = "Clock source for asynchronous clock source selector A."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::Sel) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
}
impl Default for Asyncapbclksela {
    #[inline(always)]
    fn default() -> Asyncapbclksela {
        Asyncapbclksela(0)
    }
}
impl core::fmt::Debug for Asyncapbclksela {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Asyncapbclksela")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Asyncapbclksela {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Asyncapbclksela {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "Async peripheral reset control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Asyncpresetctrl(pub u32);
impl Asyncpresetctrl {
    #[doc = "Standard counter/timer CTIMER3 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn ctimer3(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Standard counter/timer CTIMER3 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_ctimer3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Standard counter/timer CTIMER4 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[must_use]
    #[inline(always)]
    pub const fn ctimer4(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Standard counter/timer CTIMER4 reset control. 0 = Clear reset to this function. 1 = Assert reset to this function."]
    #[inline(always)]
    pub const fn set_ctimer4(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
}
impl Default for Asyncpresetctrl {
    #[inline(always)]
    fn default() -> Asyncpresetctrl {
        Asyncpresetctrl(0)
    }
}
impl core::fmt::Debug for Asyncpresetctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Asyncpresetctrl")
            .field("ctimer3", &self.ctimer3())
            .field("ctimer4", &self.ctimer4())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Asyncpresetctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Asyncpresetctrl {{ ctimer3: {=bool:?}, ctimer4: {=bool:?} }}",
            self.ctimer3(),
            self.ctimer4()
        )
    }
}
