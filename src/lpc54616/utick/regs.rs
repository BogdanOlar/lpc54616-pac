#[doc = "Capture value."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cap(pub u32);
impl Cap {
    #[doc = "Timer value at the capture, minus 1."]
    #[must_use]
    #[inline(always)]
    pub const fn cap_value(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x7fff_ffff;
        val as u32
    }
    #[doc = "Timer value at the capture, minus 1."]
    #[inline(always)]
    pub const fn set_cap_value(&mut self, val: u32) {
        self.0 = (self.0 & !(0x7fff_ffff << 0usize)) | (((val as u32) & 0x7fff_ffff) << 0usize);
    }
    #[doc = "A value was captured (cleared by capclr)."]
    #[must_use]
    #[inline(always)]
    pub const fn valid(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "A value was captured (cleared by capclr)."]
    #[inline(always)]
    pub const fn set_valid(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Cap {
    #[inline(always)]
    fn default() -> Cap {
        Cap(0)
    }
}
impl core::fmt::Debug for Cap {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cap")
            .field("cap_value", &self.cap_value())
            .field("valid", &self.valid())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cap {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Cap {{ cap_value: {=u32:?}, valid: {=bool:?} }}",
            self.cap_value(),
            self.valid()
        )
    }
}
#[doc = "Capture clear."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Capclr(pub u32);
impl Capclr {
    #[doc = "Write 1 to clear capture n."]
    #[must_use]
    #[inline(always)]
    pub const fn capclr(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Write 1 to clear capture n."]
    #[inline(always)]
    pub const fn set_capclr(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Capclr {
    #[inline(always)]
    fn default() -> Capclr {
        Capclr(0)
    }
}
impl core::fmt::Debug for Capclr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Capclr")
            .field("capclr[0]", &self.capclr(0usize))
            .field("capclr[1]", &self.capclr(1usize))
            .field("capclr[2]", &self.capclr(2usize))
            .field("capclr[3]", &self.capclr(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Capclr {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Capclr {{ capclr[0]: {=bool:?}, capclr[1]: {=bool:?}, capclr[2]: {=bool:?}, capclr[3]: {=bool:?} }}" , self . capclr (0usize) , self . capclr (1usize) , self . capclr (2usize) , self . capclr (3usize))
    }
}
#[doc = "Capture configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cfg(pub u32);
impl Cfg {
    #[doc = "Enable capture n."]
    #[must_use]
    #[inline(always)]
    pub const fn capen(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Enable capture n."]
    #[inline(always)]
    pub const fn set_capen(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Edge that captures on input n."]
    #[must_use]
    #[inline(always)]
    pub const fn cappol(&self, n: usize) -> super::vals::Cappol {
        assert!(n < 4usize);
        let offs = 8usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        super::vals::Cappol::from_bits(val as u8)
    }
    #[doc = "Edge that captures on input n."]
    #[inline(always)]
    pub const fn set_cappol(&mut self, n: usize, val: super::vals::Cappol) {
        assert!(n < 4usize);
        let offs = 8usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
    }
}
impl Default for Cfg {
    #[inline(always)]
    fn default() -> Cfg {
        Cfg(0)
    }
}
impl core::fmt::Debug for Cfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cfg")
            .field("capen[0]", &self.capen(0usize))
            .field("capen[1]", &self.capen(1usize))
            .field("capen[2]", &self.capen(2usize))
            .field("capen[3]", &self.capen(3usize))
            .field("cappol[0]", &self.cappol(0usize))
            .field("cappol[1]", &self.cappol(1usize))
            .field("cappol[2]", &self.cappol(2usize))
            .field("cappol[3]", &self.cappol(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cfg {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Cfg {{ capen[0]: {=bool:?}, capen[1]: {=bool:?}, capen[2]: {=bool:?}, capen[3]: {=bool:?}, cappol[0]: {:?}, cappol[1]: {:?}, cappol[2]: {:?}, cappol[3]: {:?} }}" , self . capen (0usize) , self . capen (1usize) , self . capen (2usize) , self . capen (3usize) , self . cappol (0usize) , self . cappol (1usize) , self . cappol (2usize) , self . cappol (3usize))
    }
}
#[doc = "Control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "Delay of delayval + 1 timer clocks; 1 is the minimum (2 clocks), 0 stops the timer."]
    #[must_use]
    #[inline(always)]
    pub const fn delayval(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x7fff_ffff;
        val as u32
    }
    #[doc = "Delay of delayval + 1 timer clocks; 1 is the minimum (2 clocks), 0 stops the timer."]
    #[inline(always)]
    pub const fn set_delayval(&mut self, val: u32) {
        self.0 = (self.0 & !(0x7fff_ffff << 0usize)) | (((val as u32) & 0x7fff_ffff) << 0usize);
    }
    #[doc = "Repeat the delay continuously (false: one-shot)."]
    #[must_use]
    #[inline(always)]
    pub const fn repeat(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Repeat the delay continuously (false: one-shot)."]
    #[inline(always)]
    pub const fn set_repeat(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
            .field("delayval", &self.delayval())
            .field("repeat", &self.repeat())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctrl {{ delayval: {=u32:?}, repeat: {=bool:?} }}",
            self.delayval(),
            self.repeat()
        )
    }
}
#[doc = "Status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Stat(pub u32);
impl Stat {
    #[doc = "Interrupt pending. Any write to STAT clears it."]
    #[must_use]
    #[inline(always)]
    pub const fn intr(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt pending. Any write to STAT clears it."]
    #[inline(always)]
    pub const fn set_intr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "The timer is running. Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn active(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "The timer is running. Read-only."]
    #[inline(always)]
    pub const fn set_active(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
}
impl Default for Stat {
    #[inline(always)]
    fn default() -> Stat {
        Stat(0)
    }
}
impl core::fmt::Debug for Stat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Stat")
            .field("intr", &self.intr())
            .field("active", &self.active())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Stat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Stat {{ intr: {=bool:?}, active: {=bool:?} }}",
            self.intr(),
            self.active()
        )
    }
}
