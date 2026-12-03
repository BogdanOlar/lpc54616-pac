#[doc = "Capture value."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cap(pub u32);
impl Cap {
    #[doc = "Captured L counter, or bits 15:0 of the unified counter."]
    #[must_use]
    #[inline(always)]
    pub const fn cap_l(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Captured L counter, or bits 15:0 of the unified counter."]
    #[inline(always)]
    pub const fn set_cap_l(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Captured H counter, or bits 31:16 of the unified counter."]
    #[must_use]
    #[inline(always)]
    pub const fn cap_h(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Captured H counter, or bits 31:16 of the unified counter."]
    #[inline(always)]
    pub const fn set_cap_h(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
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
            .field("cap_l", &self.cap_l())
            .field("cap_h", &self.cap_h())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cap {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Cap {{ cap_l: {=u16:?}, cap_h: {=u16:?} }}",
            self.cap_l(),
            self.cap_h()
        )
    }
}
#[doc = "Capture control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Capctrl(pub u32);
impl Capctrl {
    #[doc = "Event n loads cap_l (or the unified cap)."]
    #[must_use]
    #[inline(always)]
    pub const fn capcon_l(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Event n loads cap_l (or the unified cap)."]
    #[inline(always)]
    pub const fn set_capcon_l(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Event n loads cap_h."]
    #[must_use]
    #[inline(always)]
    pub const fn capcon_h(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 16usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Event n loads cap_h."]
    #[inline(always)]
    pub const fn set_capcon_h(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 16usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Capctrl {
    #[inline(always)]
    fn default() -> Capctrl {
        Capctrl(0)
    }
}
impl core::fmt::Debug for Capctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Capctrl")
            .field("capcon_l[0]", &self.capcon_l(0usize))
            .field("capcon_l[1]", &self.capcon_l(1usize))
            .field("capcon_l[2]", &self.capcon_l(2usize))
            .field("capcon_l[3]", &self.capcon_l(3usize))
            .field("capcon_l[4]", &self.capcon_l(4usize))
            .field("capcon_l[5]", &self.capcon_l(5usize))
            .field("capcon_l[6]", &self.capcon_l(6usize))
            .field("capcon_l[7]", &self.capcon_l(7usize))
            .field("capcon_l[8]", &self.capcon_l(8usize))
            .field("capcon_l[9]", &self.capcon_l(9usize))
            .field("capcon_h[0]", &self.capcon_h(0usize))
            .field("capcon_h[1]", &self.capcon_h(1usize))
            .field("capcon_h[2]", &self.capcon_h(2usize))
            .field("capcon_h[3]", &self.capcon_h(3usize))
            .field("capcon_h[4]", &self.capcon_h(4usize))
            .field("capcon_h[5]", &self.capcon_h(5usize))
            .field("capcon_h[6]", &self.capcon_h(6usize))
            .field("capcon_h[7]", &self.capcon_h(7usize))
            .field("capcon_h[8]", &self.capcon_h(8usize))
            .field("capcon_h[9]", &self.capcon_h(9usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Capctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Capctrl {{ capcon_l[0]: {=bool:?}, capcon_l[1]: {=bool:?}, capcon_l[2]: {=bool:?}, capcon_l[3]: {=bool:?}, capcon_l[4]: {=bool:?}, capcon_l[5]: {=bool:?}, capcon_l[6]: {=bool:?}, capcon_l[7]: {=bool:?}, capcon_l[8]: {=bool:?}, capcon_l[9]: {=bool:?}, capcon_h[0]: {=bool:?}, capcon_h[1]: {=bool:?}, capcon_h[2]: {=bool:?}, capcon_h[3]: {=bool:?}, capcon_h[4]: {=bool:?}, capcon_h[5]: {=bool:?}, capcon_h[6]: {=bool:?}, capcon_h[7]: {=bool:?}, capcon_h[8]: {=bool:?}, capcon_h[9]: {=bool:?} }}" , self . capcon_l (0usize) , self . capcon_l (1usize) , self . capcon_l (2usize) , self . capcon_l (3usize) , self . capcon_l (4usize) , self . capcon_l (5usize) , self . capcon_l (6usize) , self . capcon_l (7usize) , self . capcon_l (8usize) , self . capcon_l (9usize) , self . capcon_h (0usize) , self . capcon_h (1usize) , self . capcon_h (2usize) , self . capcon_h (3usize) , self . capcon_h (4usize) , self . capcon_h (5usize) , self . capcon_h (6usize) , self . capcon_h (7usize) , self . capcon_h (8usize) , self . capcon_h (9usize))
    }
}
#[doc = "Conflict interrupt enables."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Conen(pub u32);
impl Conen {
    #[doc = "Interrupt on a no-change conflict on output n."]
    #[must_use]
    #[inline(always)]
    pub const fn ncen(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Interrupt on a no-change conflict on output n."]
    #[inline(always)]
    pub const fn set_ncen(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Conen {
    #[inline(always)]
    fn default() -> Conen {
        Conen(0)
    }
}
impl core::fmt::Debug for Conen {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Conen")
            .field("ncen[0]", &self.ncen(0usize))
            .field("ncen[1]", &self.ncen(1usize))
            .field("ncen[2]", &self.ncen(2usize))
            .field("ncen[3]", &self.ncen(3usize))
            .field("ncen[4]", &self.ncen(4usize))
            .field("ncen[5]", &self.ncen(5usize))
            .field("ncen[6]", &self.ncen(6usize))
            .field("ncen[7]", &self.ncen(7usize))
            .field("ncen[8]", &self.ncen(8usize))
            .field("ncen[9]", &self.ncen(9usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Conen {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Conen {{ ncen[0]: {=bool:?}, ncen[1]: {=bool:?}, ncen[2]: {=bool:?}, ncen[3]: {=bool:?}, ncen[4]: {=bool:?}, ncen[5]: {=bool:?}, ncen[6]: {=bool:?}, ncen[7]: {=bool:?}, ncen[8]: {=bool:?}, ncen[9]: {=bool:?} }}" , self . ncen (0usize) , self . ncen (1usize) , self . ncen (2usize) , self . ncen (3usize) , self . ncen (4usize) , self . ncen (5usize) , self . ncen (6usize) , self . ncen (7usize) , self . ncen (8usize) , self . ncen (9usize))
    }
}
#[doc = "Configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Config(pub u32);
impl Config {
    #[doc = "Counter configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn unify(&self) -> super::vals::Unify {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::Unify::from_bits(val as u8)
    }
    #[doc = "Counter configuration."]
    #[inline(always)]
    pub const fn set_unify(&mut self, val: super::vals::Unify) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
    #[doc = "Clock mode."]
    #[must_use]
    #[inline(always)]
    pub const fn clkmode(&self) -> super::vals::Clkmode {
        let val = (self.0 >> 1usize) & 0x03;
        super::vals::Clkmode::from_bits(val as u8)
    }
    #[doc = "Clock mode."]
    #[inline(always)]
    pub const fn set_clkmode(&mut self, val: super::vals::Clkmode) {
        self.0 = (self.0 & !(0x03 << 1usize)) | (((val.to_bits() as u32) & 0x03) << 1usize);
    }
    #[doc = "Input edge used by clkmode SampledSystem, Input and Asynchronous."]
    #[must_use]
    #[inline(always)]
    pub const fn cksel(&self) -> super::vals::Cksel {
        let val = (self.0 >> 3usize) & 0x0f;
        super::vals::Cksel::from_bits(val as u8)
    }
    #[doc = "Input edge used by clkmode SampledSystem, Input and Asynchronous."]
    #[inline(always)]
    pub const fn set_cksel(&mut self, val: super::vals::Cksel) {
        self.0 = (self.0 & !(0x0f << 3usize)) | (((val.to_bits() as u32) & 0x0f) << 3usize);
    }
    #[doc = "Don't reload the L (or unified) match registers from matchrel."]
    #[must_use]
    #[inline(always)]
    pub const fn noreload_l(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Don't reload the L (or unified) match registers from matchrel."]
    #[inline(always)]
    pub const fn set_noreload_l(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Don't reload the H match registers from matchrel (unused when unified)."]
    #[must_use]
    #[inline(always)]
    pub const fn noreload_h(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Don't reload the H match registers from matchrel (unused when unified)."]
    #[inline(always)]
    pub const fn set_noreload_h(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Synchronize input n to the SCT clock (2 clocks of delay; reset: all set). Clear only if the input is already synchronous and the SCT clock is at most 100 MHz."]
    #[must_use]
    #[inline(always)]
    pub const fn insync(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = 9usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Synchronize input n to the SCT clock (2 clocks of delay; reset: all set). Clear only if the input is already synchronous and the SCT clock is at most 100 MHz."]
    #[inline(always)]
    pub const fn set_insync(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 9usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "A match on match_(0) is a limit for the L (or unified) counter, without an event."]
    #[must_use]
    #[inline(always)]
    pub const fn autolimit_l(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "A match on match_(0) is a limit for the L (or unified) counter, without an event."]
    #[inline(always)]
    pub const fn set_autolimit_l(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "A match on match_(0) is a limit for the H counter (unused when unified)."]
    #[must_use]
    #[inline(always)]
    pub const fn autolimit_h(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "A match on match_(0) is a limit for the H counter (unused when unified)."]
    #[inline(always)]
    pub const fn set_autolimit_h(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
}
impl Default for Config {
    #[inline(always)]
    fn default() -> Config {
        Config(0)
    }
}
impl core::fmt::Debug for Config {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Config")
            .field("unify", &self.unify())
            .field("clkmode", &self.clkmode())
            .field("cksel", &self.cksel())
            .field("noreload_l", &self.noreload_l())
            .field("noreload_h", &self.noreload_h())
            .field("insync[0]", &self.insync(0usize))
            .field("insync[1]", &self.insync(1usize))
            .field("insync[2]", &self.insync(2usize))
            .field("insync[3]", &self.insync(3usize))
            .field("insync[4]", &self.insync(4usize))
            .field("insync[5]", &self.insync(5usize))
            .field("insync[6]", &self.insync(6usize))
            .field("insync[7]", &self.insync(7usize))
            .field("autolimit_l", &self.autolimit_l())
            .field("autolimit_h", &self.autolimit_h())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Config {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Config {{ unify: {:?}, clkmode: {:?}, cksel: {:?}, noreload_l: {=bool:?}, noreload_h: {=bool:?}, insync[0]: {=bool:?}, insync[1]: {=bool:?}, insync[2]: {=bool:?}, insync[3]: {=bool:?}, insync[4]: {=bool:?}, insync[5]: {=bool:?}, insync[6]: {=bool:?}, insync[7]: {=bool:?}, autolimit_l: {=bool:?}, autolimit_h: {=bool:?} }}" , self . unify () , self . clkmode () , self . cksel () , self . noreload_l () , self . noreload_h () , self . insync (0usize) , self . insync (1usize) , self . insync (2usize) , self . insync (3usize) , self . insync (4usize) , self . insync (5usize) , self . insync (6usize) , self . insync (7usize) , self . autolimit_l () , self . autolimit_h ())
    }
}
#[doc = "Conflict flags."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Conflag(pub u32);
impl Conflag {
    #[doc = "A no-change conflict occurred on output n (res.ores(n) = NoChange). Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn ncflag(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "A no-change conflict occurred on output n (res.ores(n) = NoChange). Write 1 to clear."]
    #[inline(always)]
    pub const fn set_ncflag(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "The last bus error was a write to the L (or unified) count, state or match, or to output, while not halted. A word write to an L/H register pair can half succeed."]
    #[must_use]
    #[inline(always)]
    pub const fn buserrl(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "The last bus error was a write to the L (or unified) count, state or match, or to output, while not halted. A word write to an L/H register pair can half succeed."]
    #[inline(always)]
    pub const fn set_buserrl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "The last bus error was a write to the H count, state or match, or to output, while not halted."]
    #[must_use]
    #[inline(always)]
    pub const fn buserrh(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "The last bus error was a write to the H count, state or match, or to output, while not halted."]
    #[inline(always)]
    pub const fn set_buserrh(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Conflag {
    #[inline(always)]
    fn default() -> Conflag {
        Conflag(0)
    }
}
impl core::fmt::Debug for Conflag {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Conflag")
            .field("ncflag[0]", &self.ncflag(0usize))
            .field("ncflag[1]", &self.ncflag(1usize))
            .field("ncflag[2]", &self.ncflag(2usize))
            .field("ncflag[3]", &self.ncflag(3usize))
            .field("ncflag[4]", &self.ncflag(4usize))
            .field("ncflag[5]", &self.ncflag(5usize))
            .field("ncflag[6]", &self.ncflag(6usize))
            .field("ncflag[7]", &self.ncflag(7usize))
            .field("ncflag[8]", &self.ncflag(8usize))
            .field("ncflag[9]", &self.ncflag(9usize))
            .field("buserrl", &self.buserrl())
            .field("buserrh", &self.buserrh())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Conflag {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Conflag {{ ncflag[0]: {=bool:?}, ncflag[1]: {=bool:?}, ncflag[2]: {=bool:?}, ncflag[3]: {=bool:?}, ncflag[4]: {=bool:?}, ncflag[5]: {=bool:?}, ncflag[6]: {=bool:?}, ncflag[7]: {=bool:?}, ncflag[8]: {=bool:?}, ncflag[9]: {=bool:?}, buserrl: {=bool:?}, buserrh: {=bool:?} }}" , self . ncflag (0usize) , self . ncflag (1usize) , self . ncflag (2usize) , self . ncflag (3usize) , self . ncflag (4usize) , self . ncflag (5usize) , self . ncflag (6usize) , self . ncflag (7usize) , self . ncflag (8usize) , self . ncflag (9usize) , self . buserrl () , self . buserrh ())
    }
}
#[doc = "Counter value."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Count(pub u32);
impl Count {
    #[doc = "L counter, or bits 15:0 of the unified counter."]
    #[must_use]
    #[inline(always)]
    pub const fn ctr_l(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "L counter, or bits 15:0 of the unified counter."]
    #[inline(always)]
    pub const fn set_ctr_l(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "H counter, or bits 31:16 of the unified counter."]
    #[must_use]
    #[inline(always)]
    pub const fn ctr_h(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "H counter, or bits 31:16 of the unified counter."]
    #[inline(always)]
    pub const fn set_ctr_h(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Count {
    #[inline(always)]
    fn default() -> Count {
        Count(0)
    }
}
impl core::fmt::Debug for Count {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Count")
            .field("ctr_l", &self.ctr_l())
            .field("ctr_h", &self.ctr_h())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Count {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Count {{ ctr_l: {=u16:?}, ctr_h: {=u16:?} }}",
            self.ctr_l(),
            self.ctr_h()
        )
    }
}
#[doc = "Counter control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "The L (or unified) counter is counting down. Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn down_l(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "The L (or unified) counter is counting down. Read-only."]
    #[inline(always)]
    pub const fn set_down_l(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "The L (or unified) counter is stopped: it doesn't count, but events can still occur (a start event clears this)."]
    #[must_use]
    #[inline(always)]
    pub const fn stop_l(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "The L (or unified) counter is stopped: it doesn't count, but events can still occur (a start event clears this)."]
    #[inline(always)]
    pub const fn set_stop_l(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "The L (or unified) counter is halted: no counting and no events. Set at reset; only software clears it. Clearing halt and setting stop in one write leaves the counter stopped."]
    #[must_use]
    #[inline(always)]
    pub const fn halt_l(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "The L (or unified) counter is halted: no counting and no events. Set at reset; only software clears it. Clearing halt and setting stop in one write leaves the counter stopped."]
    #[inline(always)]
    pub const fn set_halt_l(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Write 1 to clear the L (or unified) counter; only while halted. Reads 0."]
    #[must_use]
    #[inline(always)]
    pub const fn clrctr_l(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Write 1 to clear the L (or unified) counter; only while halted. Reads 0."]
    #[inline(always)]
    pub const fn set_clrctr_l(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Count direction of the L (or unified) counter."]
    #[must_use]
    #[inline(always)]
    pub const fn bidir_l(&self) -> super::vals::Bidir {
        let val = (self.0 >> 4usize) & 0x01;
        super::vals::Bidir::from_bits(val as u8)
    }
    #[doc = "Count direction of the L (or unified) counter."]
    #[inline(always)]
    pub const fn set_bidir_l(&mut self, val: super::vals::Bidir) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val.to_bits() as u32) & 0x01) << 4usize);
    }
    #[doc = "L (or unified) counter clock = SCT clock / (pre_l + 1). Clear the counter (clrctr_l) when changing it."]
    #[must_use]
    #[inline(always)]
    pub const fn pre_l(&self) -> u8 {
        let val = (self.0 >> 5usize) & 0xff;
        val as u8
    }
    #[doc = "L (or unified) counter clock = SCT clock / (pre_l + 1). Clear the counter (clrctr_l) when changing it."]
    #[inline(always)]
    pub const fn set_pre_l(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 5usize)) | (((val as u32) & 0xff) << 5usize);
    }
    #[doc = "The H counter is counting down. Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn down_h(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "The H counter is counting down. Read-only."]
    #[inline(always)]
    pub const fn set_down_h(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "The H counter is stopped (events can still occur)."]
    #[must_use]
    #[inline(always)]
    pub const fn stop_h(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "The H counter is stopped (events can still occur)."]
    #[inline(always)]
    pub const fn set_stop_h(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "The H counter is halted. Set at reset; only software clears it."]
    #[must_use]
    #[inline(always)]
    pub const fn halt_h(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "The H counter is halted. Set at reset; only software clears it."]
    #[inline(always)]
    pub const fn set_halt_h(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Write 1 to clear the H counter; only while halted. Reads 0."]
    #[must_use]
    #[inline(always)]
    pub const fn clrctr_h(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Write 1 to clear the H counter; only while halted. Reads 0."]
    #[inline(always)]
    pub const fn set_clrctr_h(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Count direction of the H counter."]
    #[must_use]
    #[inline(always)]
    pub const fn bidir_h(&self) -> super::vals::Bidir {
        let val = (self.0 >> 20usize) & 0x01;
        super::vals::Bidir::from_bits(val as u8)
    }
    #[doc = "Count direction of the H counter."]
    #[inline(always)]
    pub const fn set_bidir_h(&mut self, val: super::vals::Bidir) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val.to_bits() as u32) & 0x01) << 20usize);
    }
    #[doc = "H counter clock = SCT clock / (pre_h + 1). Clear the counter (clrctr_h) when changing it."]
    #[must_use]
    #[inline(always)]
    pub const fn pre_h(&self) -> u8 {
        let val = (self.0 >> 21usize) & 0xff;
        val as u8
    }
    #[doc = "H counter clock = SCT clock / (pre_h + 1). Clear the counter (clrctr_h) when changing it."]
    #[inline(always)]
    pub const fn set_pre_h(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 21usize)) | (((val as u32) & 0xff) << 21usize);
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
            .field("down_l", &self.down_l())
            .field("stop_l", &self.stop_l())
            .field("halt_l", &self.halt_l())
            .field("clrctr_l", &self.clrctr_l())
            .field("bidir_l", &self.bidir_l())
            .field("pre_l", &self.pre_l())
            .field("down_h", &self.down_h())
            .field("stop_h", &self.stop_h())
            .field("halt_h", &self.halt_h())
            .field("clrctr_h", &self.clrctr_h())
            .field("bidir_h", &self.bidir_h())
            .field("pre_h", &self.pre_h())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ctrl {{ down_l: {=bool:?}, stop_l: {=bool:?}, halt_l: {=bool:?}, clrctr_l: {=bool:?}, bidir_l: {:?}, pre_l: {=u8:?}, down_h: {=bool:?}, stop_h: {=bool:?}, halt_h: {=bool:?}, clrctr_h: {=bool:?}, bidir_h: {:?}, pre_h: {=u8:?} }}" , self . down_l () , self . stop_l () , self . halt_l () , self . clrctr_l () , self . bidir_l () , self . pre_l () , self . down_h () , self . stop_h () , self . halt_h () , self . clrctr_h () , self . bidir_h () , self . pre_h ())
    }
}
#[doc = "DMA request triggers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dmareq(pub u32);
impl Dmareq {
    #[doc = "Event n triggers the DMA request."]
    #[must_use]
    #[inline(always)]
    pub const fn dev(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Event n triggers the DMA request."]
    #[inline(always)]
    pub const fn set_dev(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Trigger the DMA request when the L (or unified) match registers are reloaded from matchrel."]
    #[must_use]
    #[inline(always)]
    pub const fn drl(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Trigger the DMA request when the L (or unified) match registers are reloaded from matchrel."]
    #[inline(always)]
    pub const fn set_drl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "State of the DMA request (normally cleared at once by the DMA). Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn drq(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "State of the DMA request (normally cleared at once by the DMA). Read-only."]
    #[inline(always)]
    pub const fn set_drq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Dmareq {
    #[inline(always)]
    fn default() -> Dmareq {
        Dmareq(0)
    }
}
impl core::fmt::Debug for Dmareq {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dmareq")
            .field("dev[0]", &self.dev(0usize))
            .field("dev[1]", &self.dev(1usize))
            .field("dev[2]", &self.dev(2usize))
            .field("dev[3]", &self.dev(3usize))
            .field("dev[4]", &self.dev(4usize))
            .field("dev[5]", &self.dev(5usize))
            .field("dev[6]", &self.dev(6usize))
            .field("dev[7]", &self.dev(7usize))
            .field("dev[8]", &self.dev(8usize))
            .field("dev[9]", &self.dev(9usize))
            .field("drl", &self.drl())
            .field("drq", &self.drq())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dmareq {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Dmareq {{ dev[0]: {=bool:?}, dev[1]: {=bool:?}, dev[2]: {=bool:?}, dev[3]: {=bool:?}, dev[4]: {=bool:?}, dev[5]: {=bool:?}, dev[6]: {=bool:?}, dev[7]: {=bool:?}, dev[8]: {=bool:?}, dev[9]: {=bool:?}, drl: {=bool:?}, drq: {=bool:?} }}" , self . dev (0usize) , self . dev (1usize) , self . dev (2usize) , self . dev (3usize) , self . dev (4usize) , self . dev (5usize) , self . dev (6usize) , self . dev (7usize) , self . dev (8usize) , self . dev (9usize) , self . drl () , self . drq ())
    }
}
#[doc = "Event control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct EvCtrl(pub u32);
impl EvCtrl {
    #[doc = "Match register (0..=9) of this event, if combmode uses a match. Matches only while the selected counter runs."]
    #[must_use]
    #[inline(always)]
    pub const fn matchsel(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Match register (0..=9) of this event, if combmode uses a match. Matches only while the selected counter runs."]
    #[inline(always)]
    pub const fn set_matchsel(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Counter (state and match half) of this event. L when unified."]
    #[must_use]
    #[inline(always)]
    pub const fn hevent(&self) -> super::vals::Hevent {
        let val = (self.0 >> 4usize) & 0x01;
        super::vals::Hevent::from_bits(val as u8)
    }
    #[doc = "Counter (state and match half) of this event. L when unified."]
    #[inline(always)]
    pub const fn set_hevent(&mut self, val: super::vals::Hevent) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val.to_bits() as u32) & 0x01) << 4usize);
    }
    #[doc = "Whether iosel selects an input or an output."]
    #[must_use]
    #[inline(always)]
    pub const fn outsel(&self) -> super::vals::Outsel {
        let val = (self.0 >> 5usize) & 0x01;
        super::vals::Outsel::from_bits(val as u8)
    }
    #[doc = "Whether iosel selects an input or an output."]
    #[inline(always)]
    pub const fn set_outsel(&mut self, val: super::vals::Outsel) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val.to_bits() as u32) & 0x01) << 5usize);
    }
    #[doc = "Input or output number of this event, if combmode uses I/O. Don't select an input with clkmode SampledSystem or Input (the clock input is part of every event)."]
    #[must_use]
    #[inline(always)]
    pub const fn iosel(&self) -> u8 {
        let val = (self.0 >> 6usize) & 0x0f;
        val as u8
    }
    #[doc = "Input or output number of this event, if combmode uses I/O. Don't select an input with clkmode SampledSystem or Input (the clock input is part of every event)."]
    #[inline(always)]
    pub const fn set_iosel(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 6usize)) | (((val as u32) & 0x0f) << 6usize);
    }
    #[doc = "I/O condition. Edges on outputs are seen one SCT clock late; input pulses must last one SCT clock."]
    #[must_use]
    #[inline(always)]
    pub const fn iocond(&self) -> super::vals::Iocond {
        let val = (self.0 >> 10usize) & 0x03;
        super::vals::Iocond::from_bits(val as u8)
    }
    #[doc = "I/O condition. Edges on outputs are seen one SCT clock late; input pulses must last one SCT clock."]
    #[inline(always)]
    pub const fn set_iocond(&mut self, val: super::vals::Iocond) {
        self.0 = (self.0 & !(0x03 << 10usize)) | (((val.to_bits() as u32) & 0x03) << 10usize);
    }
    #[doc = "How the match and the I/O condition combine."]
    #[must_use]
    #[inline(always)]
    pub const fn combmode(&self) -> super::vals::Combmode {
        let val = (self.0 >> 12usize) & 0x03;
        super::vals::Combmode::from_bits(val as u8)
    }
    #[doc = "How the match and the I/O condition combine."]
    #[inline(always)]
    pub const fn set_combmode(&mut self, val: super::vals::Combmode) {
        self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
    }
    #[doc = "How statev changes the state, when this is the highest-numbered event of its counter in this clock."]
    #[must_use]
    #[inline(always)]
    pub const fn stateld(&self) -> super::vals::Stateld {
        let val = (self.0 >> 14usize) & 0x01;
        super::vals::Stateld::from_bits(val as u8)
    }
    #[doc = "How statev changes the state, when this is the highest-numbered event of its counter in this clock."]
    #[inline(always)]
    pub const fn set_stateld(&mut self, val: super::vals::Stateld) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val.to_bits() as u32) & 0x01) << 14usize);
    }
    #[doc = "Value added to or loaded into the state. Add with 0: no change."]
    #[must_use]
    #[inline(always)]
    pub const fn statev(&self) -> u8 {
        let val = (self.0 >> 15usize) & 0x1f;
        val as u8
    }
    #[doc = "Value added to or loaded into the state. Add with 0: no change."]
    #[inline(always)]
    pub const fn set_statev(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 15usize)) | (((val as u32) & 0x1f) << 15usize);
    }
    #[doc = "The match is active while the counter is >= the match value (counting up) or <= (counting down), not only when equal."]
    #[must_use]
    #[inline(always)]
    pub const fn matchmem(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "The match is active while the counter is >= the match value (counting up) or <= (counting down), not only when equal."]
    #[inline(always)]
    pub const fn set_matchmem(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Count direction qualifier (only with bidir UpDown)."]
    #[must_use]
    #[inline(always)]
    pub const fn direction(&self) -> super::vals::Direction {
        let val = (self.0 >> 21usize) & 0x03;
        super::vals::Direction::from_bits(val as u8)
    }
    #[doc = "Count direction qualifier (only with bidir UpDown)."]
    #[inline(always)]
    pub const fn set_direction(&mut self, val: super::vals::Direction) {
        self.0 = (self.0 & !(0x03 << 21usize)) | (((val.to_bits() as u32) & 0x03) << 21usize);
    }
}
impl Default for EvCtrl {
    #[inline(always)]
    fn default() -> EvCtrl {
        EvCtrl(0)
    }
}
impl core::fmt::Debug for EvCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("EvCtrl")
            .field("matchsel", &self.matchsel())
            .field("hevent", &self.hevent())
            .field("outsel", &self.outsel())
            .field("iosel", &self.iosel())
            .field("iocond", &self.iocond())
            .field("combmode", &self.combmode())
            .field("stateld", &self.stateld())
            .field("statev", &self.statev())
            .field("matchmem", &self.matchmem())
            .field("direction", &self.direction())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for EvCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "EvCtrl {{ matchsel: {=u8:?}, hevent: {:?}, outsel: {:?}, iosel: {=u8:?}, iocond: {:?}, combmode: {:?}, stateld: {:?}, statev: {=u8:?}, matchmem: {=bool:?}, direction: {:?} }}" , self . matchsel () , self . hevent () , self . outsel () , self . iosel () , self . iocond () , self . combmode () , self . stateld () , self . statev () , self . matchmem () , self . direction ())
    }
}
#[doc = "Event state mask."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct EvState(pub u32);
impl EvState {
    #[doc = "The event is enabled in state m (of the counter selected by ctrl.hevent)."]
    #[must_use]
    #[inline(always)]
    pub const fn statemsk(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "The event is enabled in state m (of the counter selected by ctrl.hevent)."]
    #[inline(always)]
    pub const fn set_statemsk(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for EvState {
    #[inline(always)]
    fn default() -> EvState {
        EvState(0)
    }
}
impl core::fmt::Debug for EvState {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("EvState")
            .field("statemsk[0]", &self.statemsk(0usize))
            .field("statemsk[1]", &self.statemsk(1usize))
            .field("statemsk[2]", &self.statemsk(2usize))
            .field("statemsk[3]", &self.statemsk(3usize))
            .field("statemsk[4]", &self.statemsk(4usize))
            .field("statemsk[5]", &self.statemsk(5usize))
            .field("statemsk[6]", &self.statemsk(6usize))
            .field("statemsk[7]", &self.statemsk(7usize))
            .field("statemsk[8]", &self.statemsk(8usize))
            .field("statemsk[9]", &self.statemsk(9usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for EvState {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "EvState {{ statemsk[0]: {=bool:?}, statemsk[1]: {=bool:?}, statemsk[2]: {=bool:?}, statemsk[3]: {=bool:?}, statemsk[4]: {=bool:?}, statemsk[5]: {=bool:?}, statemsk[6]: {=bool:?}, statemsk[7]: {=bool:?}, statemsk[8]: {=bool:?}, statemsk[9]: {=bool:?} }}" , self . statemsk (0usize) , self . statemsk (1usize) , self . statemsk (2usize) , self . statemsk (3usize) , self . statemsk (4usize) , self . statemsk (5usize) , self . statemsk (6usize) , self . statemsk (7usize) , self . statemsk (8usize) , self . statemsk (9usize))
    }
}
#[doc = "Event interrupt enables."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Even(pub u32);
impl Even {
    #[doc = "Interrupt when event n's flag (evflag.flag(n)) is set."]
    #[must_use]
    #[inline(always)]
    pub const fn ien(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Interrupt when event n's flag (evflag.flag(n)) is set."]
    #[inline(always)]
    pub const fn set_ien(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Even {
    #[inline(always)]
    fn default() -> Even {
        Even(0)
    }
}
impl core::fmt::Debug for Even {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Even")
            .field("ien[0]", &self.ien(0usize))
            .field("ien[1]", &self.ien(1usize))
            .field("ien[2]", &self.ien(2usize))
            .field("ien[3]", &self.ien(3usize))
            .field("ien[4]", &self.ien(4usize))
            .field("ien[5]", &self.ien(5usize))
            .field("ien[6]", &self.ien(6usize))
            .field("ien[7]", &self.ien(7usize))
            .field("ien[8]", &self.ien(8usize))
            .field("ien[9]", &self.ien(9usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Even {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Even {{ ien[0]: {=bool:?}, ien[1]: {=bool:?}, ien[2]: {=bool:?}, ien[3]: {=bool:?}, ien[4]: {=bool:?}, ien[5]: {=bool:?}, ien[6]: {=bool:?}, ien[7]: {=bool:?}, ien[8]: {=bool:?}, ien[9]: {=bool:?} }}" , self . ien (0usize) , self . ien (1usize) , self . ien (2usize) , self . ien (3usize) , self . ien (4usize) , self . ien (5usize) , self . ien (6usize) , self . ien (7usize) , self . ien (8usize) , self . ien (9usize))
    }
}
#[doc = "Event flags."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Evflag(pub u32);
impl Evflag {
    #[doc = "Event n occurred. Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn flag(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Event n occurred. Write 1 to clear."]
    #[inline(always)]
    pub const fn set_flag(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Evflag {
    #[inline(always)]
    fn default() -> Evflag {
        Evflag(0)
    }
}
impl core::fmt::Debug for Evflag {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Evflag")
            .field("flag[0]", &self.flag(0usize))
            .field("flag[1]", &self.flag(1usize))
            .field("flag[2]", &self.flag(2usize))
            .field("flag[3]", &self.flag(3usize))
            .field("flag[4]", &self.flag(4usize))
            .field("flag[5]", &self.flag(5usize))
            .field("flag[6]", &self.flag(6usize))
            .field("flag[7]", &self.flag(7usize))
            .field("flag[8]", &self.flag(8usize))
            .field("flag[9]", &self.flag(9usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Evflag {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Evflag {{ flag[0]: {=bool:?}, flag[1]: {=bool:?}, flag[2]: {=bool:?}, flag[3]: {=bool:?}, flag[4]: {=bool:?}, flag[5]: {=bool:?}, flag[6]: {=bool:?}, flag[7]: {=bool:?}, flag[8]: {=bool:?}, flag[9]: {=bool:?} }}" , self . flag (0usize) , self . flag (1usize) , self . flag (2usize) , self . flag (3usize) , self . flag (4usize) , self . flag (5usize) , self . flag (6usize) , self . flag (7usize) , self . flag (8usize) , self . flag (9usize))
    }
}
#[doc = "Halt events."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Halt(pub u32);
impl Halt {
    #[doc = "Event n halts the L (or unified) counter."]
    #[must_use]
    #[inline(always)]
    pub const fn haltmsk_l(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Event n halts the L (or unified) counter."]
    #[inline(always)]
    pub const fn set_haltmsk_l(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Event n halts the H counter."]
    #[must_use]
    #[inline(always)]
    pub const fn haltmsk_h(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 16usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Event n halts the H counter."]
    #[inline(always)]
    pub const fn set_haltmsk_h(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 16usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Halt {
    #[inline(always)]
    fn default() -> Halt {
        Halt(0)
    }
}
impl core::fmt::Debug for Halt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Halt")
            .field("haltmsk_l[0]", &self.haltmsk_l(0usize))
            .field("haltmsk_l[1]", &self.haltmsk_l(1usize))
            .field("haltmsk_l[2]", &self.haltmsk_l(2usize))
            .field("haltmsk_l[3]", &self.haltmsk_l(3usize))
            .field("haltmsk_l[4]", &self.haltmsk_l(4usize))
            .field("haltmsk_l[5]", &self.haltmsk_l(5usize))
            .field("haltmsk_l[6]", &self.haltmsk_l(6usize))
            .field("haltmsk_l[7]", &self.haltmsk_l(7usize))
            .field("haltmsk_l[8]", &self.haltmsk_l(8usize))
            .field("haltmsk_l[9]", &self.haltmsk_l(9usize))
            .field("haltmsk_h[0]", &self.haltmsk_h(0usize))
            .field("haltmsk_h[1]", &self.haltmsk_h(1usize))
            .field("haltmsk_h[2]", &self.haltmsk_h(2usize))
            .field("haltmsk_h[3]", &self.haltmsk_h(3usize))
            .field("haltmsk_h[4]", &self.haltmsk_h(4usize))
            .field("haltmsk_h[5]", &self.haltmsk_h(5usize))
            .field("haltmsk_h[6]", &self.haltmsk_h(6usize))
            .field("haltmsk_h[7]", &self.haltmsk_h(7usize))
            .field("haltmsk_h[8]", &self.haltmsk_h(8usize))
            .field("haltmsk_h[9]", &self.haltmsk_h(9usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Halt {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Halt {{ haltmsk_l[0]: {=bool:?}, haltmsk_l[1]: {=bool:?}, haltmsk_l[2]: {=bool:?}, haltmsk_l[3]: {=bool:?}, haltmsk_l[4]: {=bool:?}, haltmsk_l[5]: {=bool:?}, haltmsk_l[6]: {=bool:?}, haltmsk_l[7]: {=bool:?}, haltmsk_l[8]: {=bool:?}, haltmsk_l[9]: {=bool:?}, haltmsk_h[0]: {=bool:?}, haltmsk_h[1]: {=bool:?}, haltmsk_h[2]: {=bool:?}, haltmsk_h[3]: {=bool:?}, haltmsk_h[4]: {=bool:?}, haltmsk_h[5]: {=bool:?}, haltmsk_h[6]: {=bool:?}, haltmsk_h[7]: {=bool:?}, haltmsk_h[8]: {=bool:?}, haltmsk_h[9]: {=bool:?} }}" , self . haltmsk_l (0usize) , self . haltmsk_l (1usize) , self . haltmsk_l (2usize) , self . haltmsk_l (3usize) , self . haltmsk_l (4usize) , self . haltmsk_l (5usize) , self . haltmsk_l (6usize) , self . haltmsk_l (7usize) , self . haltmsk_l (8usize) , self . haltmsk_l (9usize) , self . haltmsk_h (0usize) , self . haltmsk_h (1usize) , self . haltmsk_h (2usize) , self . haltmsk_h (3usize) , self . haltmsk_h (4usize) , self . haltmsk_h (5usize) , self . haltmsk_h (6usize) , self . haltmsk_h (7usize) , self . haltmsk_h (8usize) , self . haltmsk_h (9usize))
    }
}
#[doc = "Input states."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Input(pub u32);
impl Input {
    #[doc = "Input n at the last SCT clock edge (unsynchronized)."]
    #[must_use]
    #[inline(always)]
    pub const fn ain(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Input n at the last SCT clock edge (unsynchronized)."]
    #[inline(always)]
    pub const fn set_ain(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Input n as seen by event detection (after config.insync(n))."]
    #[must_use]
    #[inline(always)]
    pub const fn sin(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = 16usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Input n as seen by event detection (after config.insync(n))."]
    #[inline(always)]
    pub const fn set_sin(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 16usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Input {
    #[inline(always)]
    fn default() -> Input {
        Input(0)
    }
}
impl core::fmt::Debug for Input {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Input")
            .field("ain[0]", &self.ain(0usize))
            .field("ain[1]", &self.ain(1usize))
            .field("ain[2]", &self.ain(2usize))
            .field("ain[3]", &self.ain(3usize))
            .field("ain[4]", &self.ain(4usize))
            .field("ain[5]", &self.ain(5usize))
            .field("ain[6]", &self.ain(6usize))
            .field("ain[7]", &self.ain(7usize))
            .field("sin[0]", &self.sin(0usize))
            .field("sin[1]", &self.sin(1usize))
            .field("sin[2]", &self.sin(2usize))
            .field("sin[3]", &self.sin(3usize))
            .field("sin[4]", &self.sin(4usize))
            .field("sin[5]", &self.sin(5usize))
            .field("sin[6]", &self.sin(6usize))
            .field("sin[7]", &self.sin(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Input {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Input {{ ain[0]: {=bool:?}, ain[1]: {=bool:?}, ain[2]: {=bool:?}, ain[3]: {=bool:?}, ain[4]: {=bool:?}, ain[5]: {=bool:?}, ain[6]: {=bool:?}, ain[7]: {=bool:?}, sin[0]: {=bool:?}, sin[1]: {=bool:?}, sin[2]: {=bool:?}, sin[3]: {=bool:?}, sin[4]: {=bool:?}, sin[5]: {=bool:?}, sin[6]: {=bool:?}, sin[7]: {=bool:?} }}" , self . ain (0usize) , self . ain (1usize) , self . ain (2usize) , self . ain (3usize) , self . ain (4usize) , self . ain (5usize) , self . ain (6usize) , self . ain (7usize) , self . sin (0usize) , self . sin (1usize) , self . sin (2usize) , self . sin (3usize) , self . sin (4usize) , self . sin (5usize) , self . sin (6usize) , self . sin (7usize))
    }
}
#[doc = "Limit events."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Limit(pub u32);
impl Limit {
    #[doc = "Event n limits the L (or unified) counter."]
    #[must_use]
    #[inline(always)]
    pub const fn limmsk_l(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Event n limits the L (or unified) counter."]
    #[inline(always)]
    pub const fn set_limmsk_l(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Event n limits the H counter."]
    #[must_use]
    #[inline(always)]
    pub const fn limmsk_h(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 16usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Event n limits the H counter."]
    #[inline(always)]
    pub const fn set_limmsk_h(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 16usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Limit {
    #[inline(always)]
    fn default() -> Limit {
        Limit(0)
    }
}
impl core::fmt::Debug for Limit {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Limit")
            .field("limmsk_l[0]", &self.limmsk_l(0usize))
            .field("limmsk_l[1]", &self.limmsk_l(1usize))
            .field("limmsk_l[2]", &self.limmsk_l(2usize))
            .field("limmsk_l[3]", &self.limmsk_l(3usize))
            .field("limmsk_l[4]", &self.limmsk_l(4usize))
            .field("limmsk_l[5]", &self.limmsk_l(5usize))
            .field("limmsk_l[6]", &self.limmsk_l(6usize))
            .field("limmsk_l[7]", &self.limmsk_l(7usize))
            .field("limmsk_l[8]", &self.limmsk_l(8usize))
            .field("limmsk_l[9]", &self.limmsk_l(9usize))
            .field("limmsk_h[0]", &self.limmsk_h(0usize))
            .field("limmsk_h[1]", &self.limmsk_h(1usize))
            .field("limmsk_h[2]", &self.limmsk_h(2usize))
            .field("limmsk_h[3]", &self.limmsk_h(3usize))
            .field("limmsk_h[4]", &self.limmsk_h(4usize))
            .field("limmsk_h[5]", &self.limmsk_h(5usize))
            .field("limmsk_h[6]", &self.limmsk_h(6usize))
            .field("limmsk_h[7]", &self.limmsk_h(7usize))
            .field("limmsk_h[8]", &self.limmsk_h(8usize))
            .field("limmsk_h[9]", &self.limmsk_h(9usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Limit {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Limit {{ limmsk_l[0]: {=bool:?}, limmsk_l[1]: {=bool:?}, limmsk_l[2]: {=bool:?}, limmsk_l[3]: {=bool:?}, limmsk_l[4]: {=bool:?}, limmsk_l[5]: {=bool:?}, limmsk_l[6]: {=bool:?}, limmsk_l[7]: {=bool:?}, limmsk_l[8]: {=bool:?}, limmsk_l[9]: {=bool:?}, limmsk_h[0]: {=bool:?}, limmsk_h[1]: {=bool:?}, limmsk_h[2]: {=bool:?}, limmsk_h[3]: {=bool:?}, limmsk_h[4]: {=bool:?}, limmsk_h[5]: {=bool:?}, limmsk_h[6]: {=bool:?}, limmsk_h[7]: {=bool:?}, limmsk_h[8]: {=bool:?}, limmsk_h[9]: {=bool:?} }}" , self . limmsk_l (0usize) , self . limmsk_l (1usize) , self . limmsk_l (2usize) , self . limmsk_l (3usize) , self . limmsk_l (4usize) , self . limmsk_l (5usize) , self . limmsk_l (6usize) , self . limmsk_l (7usize) , self . limmsk_l (8usize) , self . limmsk_l (9usize) , self . limmsk_h (0usize) , self . limmsk_h (1usize) , self . limmsk_h (2usize) , self . limmsk_h (3usize) , self . limmsk_h (4usize) , self . limmsk_h (5usize) , self . limmsk_h (6usize) , self . limmsk_h (7usize) , self . limmsk_h (8usize) , self . limmsk_h (9usize))
    }
}
#[doc = "Match value."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Match(pub u32);
impl Match {
    #[doc = "Match value for the L counter, or bits 15:0 for the unified counter."]
    #[must_use]
    #[inline(always)]
    pub const fn match_l(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Match value for the L counter, or bits 15:0 for the unified counter."]
    #[inline(always)]
    pub const fn set_match_l(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Match value for the H counter, or bits 31:16 for the unified counter."]
    #[must_use]
    #[inline(always)]
    pub const fn match_h(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Match value for the H counter, or bits 31:16 for the unified counter."]
    #[inline(always)]
    pub const fn set_match_h(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Match {
    #[inline(always)]
    fn default() -> Match {
        Match(0)
    }
}
impl core::fmt::Debug for Match {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Match")
            .field("match_l", &self.match_l())
            .field("match_h", &self.match_h())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Match {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Match {{ match_l: {=u16:?}, match_h: {=u16:?} }}",
            self.match_l(),
            self.match_h()
        )
    }
}
#[doc = "Match reload value."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Matchrel(pub u32);
impl Matchrel {
    #[doc = "Reload value for match_l (or bits 15:0 for the unified counter)."]
    #[must_use]
    #[inline(always)]
    pub const fn reload_l(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Reload value for match_l (or bits 15:0 for the unified counter)."]
    #[inline(always)]
    pub const fn set_reload_l(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Reload value for match_h (or bits 31:16 for the unified counter)."]
    #[must_use]
    #[inline(always)]
    pub const fn reload_h(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Reload value for match_h (or bits 31:16 for the unified counter)."]
    #[inline(always)]
    pub const fn set_reload_h(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Matchrel {
    #[inline(always)]
    fn default() -> Matchrel {
        Matchrel(0)
    }
}
impl core::fmt::Debug for Matchrel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Matchrel")
            .field("reload_l", &self.reload_l())
            .field("reload_h", &self.reload_h())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Matchrel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Matchrel {{ reload_l: {=u16:?}, reload_h: {=u16:?} }}",
            self.reload_l(),
            self.reload_h()
        )
    }
}
#[doc = "Output clear events."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct OutClr(pub u32);
impl OutClr {
    #[doc = "Event n clears the output."]
    #[must_use]
    #[inline(always)]
    pub const fn clr(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Event n clears the output."]
    #[inline(always)]
    pub const fn set_clr(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for OutClr {
    #[inline(always)]
    fn default() -> OutClr {
        OutClr(0)
    }
}
impl core::fmt::Debug for OutClr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("OutClr")
            .field("clr[0]", &self.clr(0usize))
            .field("clr[1]", &self.clr(1usize))
            .field("clr[2]", &self.clr(2usize))
            .field("clr[3]", &self.clr(3usize))
            .field("clr[4]", &self.clr(4usize))
            .field("clr[5]", &self.clr(5usize))
            .field("clr[6]", &self.clr(6usize))
            .field("clr[7]", &self.clr(7usize))
            .field("clr[8]", &self.clr(8usize))
            .field("clr[9]", &self.clr(9usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for OutClr {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "OutClr {{ clr[0]: {=bool:?}, clr[1]: {=bool:?}, clr[2]: {=bool:?}, clr[3]: {=bool:?}, clr[4]: {=bool:?}, clr[5]: {=bool:?}, clr[6]: {=bool:?}, clr[7]: {=bool:?}, clr[8]: {=bool:?}, clr[9]: {=bool:?} }}" , self . clr (0usize) , self . clr (1usize) , self . clr (2usize) , self . clr (3usize) , self . clr (4usize) , self . clr (5usize) , self . clr (6usize) , self . clr (7usize) , self . clr (8usize) , self . clr (9usize))
    }
}
#[doc = "Output set events."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct OutSet(pub u32);
impl OutSet {
    #[doc = "Event n sets the output."]
    #[must_use]
    #[inline(always)]
    pub const fn set(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Event n sets the output."]
    #[inline(always)]
    pub const fn set_set(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for OutSet {
    #[inline(always)]
    fn default() -> OutSet {
        OutSet(0)
    }
}
impl core::fmt::Debug for OutSet {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("OutSet")
            .field("set[0]", &self.set(0usize))
            .field("set[1]", &self.set(1usize))
            .field("set[2]", &self.set(2usize))
            .field("set[3]", &self.set(3usize))
            .field("set[4]", &self.set(4usize))
            .field("set[5]", &self.set(5usize))
            .field("set[6]", &self.set(6usize))
            .field("set[7]", &self.set(7usize))
            .field("set[8]", &self.set(8usize))
            .field("set[9]", &self.set(9usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for OutSet {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "OutSet {{ set[0]: {=bool:?}, set[1]: {=bool:?}, set[2]: {=bool:?}, set[3]: {=bool:?}, set[4]: {=bool:?}, set[5]: {=bool:?}, set[6]: {=bool:?}, set[7]: {=bool:?}, set[8]: {=bool:?}, set[9]: {=bool:?} }}" , self . set (0usize) , self . set (1usize) , self . set (2usize) , self . set (3usize) , self . set (4usize) , self . set (5usize) , self . set (6usize) , self . set (7usize) , self . set (8usize) , self . set (9usize))
    }
}
#[doc = "Output states."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Output(pub u32);
impl Output {
    #[doc = "Output n level (write: force it, only while all counters are halted)."]
    #[must_use]
    #[inline(always)]
    pub const fn out(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Output n level (write: force it, only while all counters are halted)."]
    #[inline(always)]
    pub const fn set_out(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Output {
    #[inline(always)]
    fn default() -> Output {
        Output(0)
    }
}
impl core::fmt::Debug for Output {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Output")
            .field("out[0]", &self.out(0usize))
            .field("out[1]", &self.out(1usize))
            .field("out[2]", &self.out(2usize))
            .field("out[3]", &self.out(3usize))
            .field("out[4]", &self.out(4usize))
            .field("out[5]", &self.out(5usize))
            .field("out[6]", &self.out(6usize))
            .field("out[7]", &self.out(7usize))
            .field("out[8]", &self.out(8usize))
            .field("out[9]", &self.out(9usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Output {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Output {{ out[0]: {=bool:?}, out[1]: {=bool:?}, out[2]: {=bool:?}, out[3]: {=bool:?}, out[4]: {=bool:?}, out[5]: {=bool:?}, out[6]: {=bool:?}, out[7]: {=bool:?}, out[8]: {=bool:?}, out[9]: {=bool:?} }}" , self . out (0usize) , self . out (1usize) , self . out (2usize) , self . out (3usize) , self . out (4usize) , self . out (5usize) , self . out (6usize) , self . out (7usize) , self . out (8usize) , self . out (9usize))
    }
}
#[doc = "Output direction control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Outputdirctrl(pub u32);
impl Outputdirctrl {
    #[doc = "Set/clear behaviour of output n."]
    #[must_use]
    #[inline(always)]
    pub const fn setclr(&self, n: usize) -> super::vals::Setclr {
        assert!(n < 10usize);
        let offs = 0usize + n * 2usize;
        let val = (self.0 >> offs) & 0x03;
        super::vals::Setclr::from_bits(val as u8)
    }
    #[doc = "Set/clear behaviour of output n."]
    #[inline(always)]
    pub const fn set_setclr(&mut self, n: usize, val: super::vals::Setclr) {
        assert!(n < 10usize);
        let offs = 0usize + n * 2usize;
        self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
    }
}
impl Default for Outputdirctrl {
    #[inline(always)]
    fn default() -> Outputdirctrl {
        Outputdirctrl(0)
    }
}
impl core::fmt::Debug for Outputdirctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Outputdirctrl")
            .field("setclr[0]", &self.setclr(0usize))
            .field("setclr[1]", &self.setclr(1usize))
            .field("setclr[2]", &self.setclr(2usize))
            .field("setclr[3]", &self.setclr(3usize))
            .field("setclr[4]", &self.setclr(4usize))
            .field("setclr[5]", &self.setclr(5usize))
            .field("setclr[6]", &self.setclr(6usize))
            .field("setclr[7]", &self.setclr(7usize))
            .field("setclr[8]", &self.setclr(8usize))
            .field("setclr[9]", &self.setclr(9usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Outputdirctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Outputdirctrl {{ setclr[0]: {:?}, setclr[1]: {:?}, setclr[2]: {:?}, setclr[3]: {:?}, setclr[4]: {:?}, setclr[5]: {:?}, setclr[6]: {:?}, setclr[7]: {:?}, setclr[8]: {:?}, setclr[9]: {:?} }}" , self . setclr (0usize) , self . setclr (1usize) , self . setclr (2usize) , self . setclr (3usize) , self . setclr (4usize) , self . setclr (5usize) , self . setclr (6usize) , self . setclr (7usize) , self . setclr (8usize) , self . setclr (9usize))
    }
}
#[doc = "Match/capture modes."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Regmode(pub u32);
impl Regmode {
    #[doc = "Mode of match/capture register i (L half, or unified)."]
    #[must_use]
    #[inline(always)]
    pub const fn regmod_l(&self, n: usize) -> super::vals::Regmod {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        super::vals::Regmod::from_bits(val as u8)
    }
    #[doc = "Mode of match/capture register i (L half, or unified)."]
    #[inline(always)]
    pub const fn set_regmod_l(&mut self, n: usize, val: super::vals::Regmod) {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
    }
    #[doc = "Mode of match/capture register i, H half."]
    #[must_use]
    #[inline(always)]
    pub const fn regmod_h(&self, n: usize) -> super::vals::Regmod {
        assert!(n < 10usize);
        let offs = 16usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        super::vals::Regmod::from_bits(val as u8)
    }
    #[doc = "Mode of match/capture register i, H half."]
    #[inline(always)]
    pub const fn set_regmod_h(&mut self, n: usize, val: super::vals::Regmod) {
        assert!(n < 10usize);
        let offs = 16usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
    }
}
impl Default for Regmode {
    #[inline(always)]
    fn default() -> Regmode {
        Regmode(0)
    }
}
impl core::fmt::Debug for Regmode {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Regmode")
            .field("regmod_l[0]", &self.regmod_l(0usize))
            .field("regmod_l[1]", &self.regmod_l(1usize))
            .field("regmod_l[2]", &self.regmod_l(2usize))
            .field("regmod_l[3]", &self.regmod_l(3usize))
            .field("regmod_l[4]", &self.regmod_l(4usize))
            .field("regmod_l[5]", &self.regmod_l(5usize))
            .field("regmod_l[6]", &self.regmod_l(6usize))
            .field("regmod_l[7]", &self.regmod_l(7usize))
            .field("regmod_l[8]", &self.regmod_l(8usize))
            .field("regmod_l[9]", &self.regmod_l(9usize))
            .field("regmod_h[0]", &self.regmod_h(0usize))
            .field("regmod_h[1]", &self.regmod_h(1usize))
            .field("regmod_h[2]", &self.regmod_h(2usize))
            .field("regmod_h[3]", &self.regmod_h(3usize))
            .field("regmod_h[4]", &self.regmod_h(4usize))
            .field("regmod_h[5]", &self.regmod_h(5usize))
            .field("regmod_h[6]", &self.regmod_h(6usize))
            .field("regmod_h[7]", &self.regmod_h(7usize))
            .field("regmod_h[8]", &self.regmod_h(8usize))
            .field("regmod_h[9]", &self.regmod_h(9usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Regmode {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Regmode {{ regmod_l[0]: {:?}, regmod_l[1]: {:?}, regmod_l[2]: {:?}, regmod_l[3]: {:?}, regmod_l[4]: {:?}, regmod_l[5]: {:?}, regmod_l[6]: {:?}, regmod_l[7]: {:?}, regmod_l[8]: {:?}, regmod_l[9]: {:?}, regmod_h[0]: {:?}, regmod_h[1]: {:?}, regmod_h[2]: {:?}, regmod_h[3]: {:?}, regmod_h[4]: {:?}, regmod_h[5]: {:?}, regmod_h[6]: {:?}, regmod_h[7]: {:?}, regmod_h[8]: {:?}, regmod_h[9]: {:?} }}" , self . regmod_l (0usize) , self . regmod_l (1usize) , self . regmod_l (2usize) , self . regmod_l (3usize) , self . regmod_l (4usize) , self . regmod_l (5usize) , self . regmod_l (6usize) , self . regmod_l (7usize) , self . regmod_l (8usize) , self . regmod_l (9usize) , self . regmod_h (0usize) , self . regmod_h (1usize) , self . regmod_h (2usize) , self . regmod_h (3usize) , self . regmod_h (4usize) , self . regmod_h (5usize) , self . regmod_h (6usize) , self . regmod_h (7usize) , self . regmod_h (8usize) , self . regmod_h (9usize))
    }
}
#[doc = "Output conflict resolution."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Res(pub u32);
impl Res {
    #[doc = "Effect on output n of a simultaneous set and clear."]
    #[must_use]
    #[inline(always)]
    pub const fn ores(&self, n: usize) -> super::vals::Conflict {
        assert!(n < 10usize);
        let offs = 0usize + n * 2usize;
        let val = (self.0 >> offs) & 0x03;
        super::vals::Conflict::from_bits(val as u8)
    }
    #[doc = "Effect on output n of a simultaneous set and clear."]
    #[inline(always)]
    pub const fn set_ores(&mut self, n: usize, val: super::vals::Conflict) {
        assert!(n < 10usize);
        let offs = 0usize + n * 2usize;
        self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
    }
}
impl Default for Res {
    #[inline(always)]
    fn default() -> Res {
        Res(0)
    }
}
impl core::fmt::Debug for Res {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Res")
            .field("ores[0]", &self.ores(0usize))
            .field("ores[1]", &self.ores(1usize))
            .field("ores[2]", &self.ores(2usize))
            .field("ores[3]", &self.ores(3usize))
            .field("ores[4]", &self.ores(4usize))
            .field("ores[5]", &self.ores(5usize))
            .field("ores[6]", &self.ores(6usize))
            .field("ores[7]", &self.ores(7usize))
            .field("ores[8]", &self.ores(8usize))
            .field("ores[9]", &self.ores(9usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Res {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Res {{ ores[0]: {:?}, ores[1]: {:?}, ores[2]: {:?}, ores[3]: {:?}, ores[4]: {:?}, ores[5]: {:?}, ores[6]: {:?}, ores[7]: {:?}, ores[8]: {:?}, ores[9]: {:?} }}" , self . ores (0usize) , self . ores (1usize) , self . ores (2usize) , self . ores (3usize) , self . ores (4usize) , self . ores (5usize) , self . ores (6usize) , self . ores (7usize) , self . ores (8usize) , self . ores (9usize))
    }
}
#[doc = "Start events."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Start(pub u32);
impl Start {
    #[doc = "Event n restarts the stopped L (or unified) counter."]
    #[must_use]
    #[inline(always)]
    pub const fn startmsk_l(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Event n restarts the stopped L (or unified) counter."]
    #[inline(always)]
    pub const fn set_startmsk_l(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Event n restarts the stopped H counter."]
    #[must_use]
    #[inline(always)]
    pub const fn startmsk_h(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 16usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Event n restarts the stopped H counter."]
    #[inline(always)]
    pub const fn set_startmsk_h(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 16usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Start {
    #[inline(always)]
    fn default() -> Start {
        Start(0)
    }
}
impl core::fmt::Debug for Start {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Start")
            .field("startmsk_l[0]", &self.startmsk_l(0usize))
            .field("startmsk_l[1]", &self.startmsk_l(1usize))
            .field("startmsk_l[2]", &self.startmsk_l(2usize))
            .field("startmsk_l[3]", &self.startmsk_l(3usize))
            .field("startmsk_l[4]", &self.startmsk_l(4usize))
            .field("startmsk_l[5]", &self.startmsk_l(5usize))
            .field("startmsk_l[6]", &self.startmsk_l(6usize))
            .field("startmsk_l[7]", &self.startmsk_l(7usize))
            .field("startmsk_l[8]", &self.startmsk_l(8usize))
            .field("startmsk_l[9]", &self.startmsk_l(9usize))
            .field("startmsk_h[0]", &self.startmsk_h(0usize))
            .field("startmsk_h[1]", &self.startmsk_h(1usize))
            .field("startmsk_h[2]", &self.startmsk_h(2usize))
            .field("startmsk_h[3]", &self.startmsk_h(3usize))
            .field("startmsk_h[4]", &self.startmsk_h(4usize))
            .field("startmsk_h[5]", &self.startmsk_h(5usize))
            .field("startmsk_h[6]", &self.startmsk_h(6usize))
            .field("startmsk_h[7]", &self.startmsk_h(7usize))
            .field("startmsk_h[8]", &self.startmsk_h(8usize))
            .field("startmsk_h[9]", &self.startmsk_h(9usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Start {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Start {{ startmsk_l[0]: {=bool:?}, startmsk_l[1]: {=bool:?}, startmsk_l[2]: {=bool:?}, startmsk_l[3]: {=bool:?}, startmsk_l[4]: {=bool:?}, startmsk_l[5]: {=bool:?}, startmsk_l[6]: {=bool:?}, startmsk_l[7]: {=bool:?}, startmsk_l[8]: {=bool:?}, startmsk_l[9]: {=bool:?}, startmsk_h[0]: {=bool:?}, startmsk_h[1]: {=bool:?}, startmsk_h[2]: {=bool:?}, startmsk_h[3]: {=bool:?}, startmsk_h[4]: {=bool:?}, startmsk_h[5]: {=bool:?}, startmsk_h[6]: {=bool:?}, startmsk_h[7]: {=bool:?}, startmsk_h[8]: {=bool:?}, startmsk_h[9]: {=bool:?} }}" , self . startmsk_l (0usize) , self . startmsk_l (1usize) , self . startmsk_l (2usize) , self . startmsk_l (3usize) , self . startmsk_l (4usize) , self . startmsk_l (5usize) , self . startmsk_l (6usize) , self . startmsk_l (7usize) , self . startmsk_l (8usize) , self . startmsk_l (9usize) , self . startmsk_h (0usize) , self . startmsk_h (1usize) , self . startmsk_h (2usize) , self . startmsk_h (3usize) , self . startmsk_h (4usize) , self . startmsk_h (5usize) , self . startmsk_h (6usize) , self . startmsk_h (7usize) , self . startmsk_h (8usize) , self . startmsk_h (9usize))
    }
}
#[doc = "State variables."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct State(pub u32);
impl State {
    #[doc = "State of the L (or unified) counter (0..=31; this SCT has 10 states, ev(n).state masks 0..=9)."]
    #[must_use]
    #[inline(always)]
    pub const fn state_l(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "State of the L (or unified) counter (0..=31; this SCT has 10 states, ev(n).state masks 0..=9)."]
    #[inline(always)]
    pub const fn set_state_l(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
    #[doc = "State of the H counter."]
    #[must_use]
    #[inline(always)]
    pub const fn state_h(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x1f;
        val as u8
    }
    #[doc = "State of the H counter."]
    #[inline(always)]
    pub const fn set_state_h(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 16usize)) | (((val as u32) & 0x1f) << 16usize);
    }
}
impl Default for State {
    #[inline(always)]
    fn default() -> State {
        State(0)
    }
}
impl core::fmt::Debug for State {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("State")
            .field("state_l", &self.state_l())
            .field("state_h", &self.state_h())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for State {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "State {{ state_l: {=u8:?}, state_h: {=u8:?} }}",
            self.state_l(),
            self.state_h()
        )
    }
}
#[doc = "Stop events."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Stop(pub u32);
impl Stop {
    #[doc = "Event n stops the L (or unified) counter."]
    #[must_use]
    #[inline(always)]
    pub const fn stopmsk_l(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Event n stops the L (or unified) counter."]
    #[inline(always)]
    pub const fn set_stopmsk_l(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Event n stops the H counter."]
    #[must_use]
    #[inline(always)]
    pub const fn stopmsk_h(&self, n: usize) -> bool {
        assert!(n < 10usize);
        let offs = 16usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Event n stops the H counter."]
    #[inline(always)]
    pub const fn set_stopmsk_h(&mut self, n: usize, val: bool) {
        assert!(n < 10usize);
        let offs = 16usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Stop {
    #[inline(always)]
    fn default() -> Stop {
        Stop(0)
    }
}
impl core::fmt::Debug for Stop {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Stop")
            .field("stopmsk_l[0]", &self.stopmsk_l(0usize))
            .field("stopmsk_l[1]", &self.stopmsk_l(1usize))
            .field("stopmsk_l[2]", &self.stopmsk_l(2usize))
            .field("stopmsk_l[3]", &self.stopmsk_l(3usize))
            .field("stopmsk_l[4]", &self.stopmsk_l(4usize))
            .field("stopmsk_l[5]", &self.stopmsk_l(5usize))
            .field("stopmsk_l[6]", &self.stopmsk_l(6usize))
            .field("stopmsk_l[7]", &self.stopmsk_l(7usize))
            .field("stopmsk_l[8]", &self.stopmsk_l(8usize))
            .field("stopmsk_l[9]", &self.stopmsk_l(9usize))
            .field("stopmsk_h[0]", &self.stopmsk_h(0usize))
            .field("stopmsk_h[1]", &self.stopmsk_h(1usize))
            .field("stopmsk_h[2]", &self.stopmsk_h(2usize))
            .field("stopmsk_h[3]", &self.stopmsk_h(3usize))
            .field("stopmsk_h[4]", &self.stopmsk_h(4usize))
            .field("stopmsk_h[5]", &self.stopmsk_h(5usize))
            .field("stopmsk_h[6]", &self.stopmsk_h(6usize))
            .field("stopmsk_h[7]", &self.stopmsk_h(7usize))
            .field("stopmsk_h[8]", &self.stopmsk_h(8usize))
            .field("stopmsk_h[9]", &self.stopmsk_h(9usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Stop {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Stop {{ stopmsk_l[0]: {=bool:?}, stopmsk_l[1]: {=bool:?}, stopmsk_l[2]: {=bool:?}, stopmsk_l[3]: {=bool:?}, stopmsk_l[4]: {=bool:?}, stopmsk_l[5]: {=bool:?}, stopmsk_l[6]: {=bool:?}, stopmsk_l[7]: {=bool:?}, stopmsk_l[8]: {=bool:?}, stopmsk_l[9]: {=bool:?}, stopmsk_h[0]: {=bool:?}, stopmsk_h[1]: {=bool:?}, stopmsk_h[2]: {=bool:?}, stopmsk_h[3]: {=bool:?}, stopmsk_h[4]: {=bool:?}, stopmsk_h[5]: {=bool:?}, stopmsk_h[6]: {=bool:?}, stopmsk_h[7]: {=bool:?}, stopmsk_h[8]: {=bool:?}, stopmsk_h[9]: {=bool:?} }}" , self . stopmsk_l (0usize) , self . stopmsk_l (1usize) , self . stopmsk_l (2usize) , self . stopmsk_l (3usize) , self . stopmsk_l (4usize) , self . stopmsk_l (5usize) , self . stopmsk_l (6usize) , self . stopmsk_l (7usize) , self . stopmsk_l (8usize) , self . stopmsk_l (9usize) , self . stopmsk_h (0usize) , self . stopmsk_h (1usize) , self . stopmsk_h (2usize) , self . stopmsk_h (3usize) , self . stopmsk_h (4usize) , self . stopmsk_h (5usize) , self . stopmsk_h (6usize) , self . stopmsk_h (7usize) , self . stopmsk_h (8usize) , self . stopmsk_h (9usize))
    }
}
