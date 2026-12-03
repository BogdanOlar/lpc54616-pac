#[doc = "Compare value MSB register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CompvalH(pub u32);
impl CompvalH {
    #[doc = "Compare value MSB register."]
    #[must_use]
    #[inline(always)]
    pub const fn ricomp(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Compare value MSB register."]
    #[inline(always)]
    pub const fn set_ricomp(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for CompvalH {
    #[inline(always)]
    fn default() -> CompvalH {
        CompvalH(0)
    }
}
impl core::fmt::Debug for CompvalH {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CompvalH")
            .field("ricomp", &self.ricomp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for CompvalH {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "CompvalH {{ ricomp: {=u16:?} }}", self.ricomp())
    }
}
#[doc = "Counter MSB register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CounterH(pub u32);
impl CounterH {
    #[doc = "16 LSBs of the up counter."]
    #[must_use]
    #[inline(always)]
    pub const fn ricounter(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "16 LSBs of the up counter."]
    #[inline(always)]
    pub const fn set_ricounter(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for CounterH {
    #[inline(always)]
    fn default() -> CounterH {
        CounterH(0)
    }
}
impl core::fmt::Debug for CounterH {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CounterH")
            .field("ricounter", &self.ricounter())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for CounterH {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "CounterH {{ ricounter: {=u16:?} }}", self.ricounter())
    }
}
#[doc = "Control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "The counter equalled the masked compare value. Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn ritint(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "The counter equalled the masked compare value. Write 1 to clear."]
    #[inline(always)]
    pub const fn set_ritint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Clear the counter to 0 on a compare match (in the clock that sets ritint)."]
    #[must_use]
    #[inline(always)]
    pub const fn ritenclr(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Clear the counter to 0 on a compare match (in the clock that sets ritint)."]
    #[inline(always)]
    pub const fn set_ritenclr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Halt the counter while the CPU is halted by the debugger (reset value 1)."]
    #[must_use]
    #[inline(always)]
    pub const fn ritenbr(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Halt the counter while the CPU is halted by the debugger (reset value 1)."]
    #[inline(always)]
    pub const fn set_ritenbr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Counter enabled (reset value 1)."]
    #[must_use]
    #[inline(always)]
    pub const fn riten(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Counter enabled (reset value 1)."]
    #[inline(always)]
    pub const fn set_riten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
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
            .field("ritint", &self.ritint())
            .field("ritenclr", &self.ritenclr())
            .field("ritenbr", &self.ritenbr())
            .field("riten", &self.riten())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ctrl {{ ritint: {=bool:?}, ritenclr: {=bool:?}, ritenbr: {=bool:?}, riten: {=bool:?} }}" , self . ritint () , self . ritenclr () , self . ritenbr () , self . riten ())
    }
}
#[doc = "Mask MSB register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MaskH(pub u32);
impl MaskH {
    #[doc = "Mask register."]
    #[must_use]
    #[inline(always)]
    pub const fn rimask(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Mask register."]
    #[inline(always)]
    pub const fn set_rimask(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for MaskH {
    #[inline(always)]
    fn default() -> MaskH {
        MaskH(0)
    }
}
impl core::fmt::Debug for MaskH {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MaskH")
            .field("rimask", &self.rimask())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MaskH {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MaskH {{ rimask: {=u16:?} }}", self.rimask())
    }
}
