#[doc = "Feed."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Feed(pub u32);
impl Feed {
    #[doc = "0xAA, then 0x55."]
    #[must_use]
    #[inline(always)]
    pub const fn feed(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "0xAA, then 0x55."]
    #[inline(always)]
    pub const fn set_feed(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Feed {
    #[inline(always)]
    fn default() -> Feed {
        Feed(0)
    }
}
impl core::fmt::Debug for Feed {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Feed").field("feed", &self.feed()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Feed {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Feed {{ feed: {=u8:?} }}", self.feed())
    }
}
#[doc = "Mode."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mod(pub u32);
impl Mod {
    #[doc = "Enable. The watchdog starts with the next feed and then runs until reset. Set-once."]
    #[must_use]
    #[inline(always)]
    pub const fn wden(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Enable. The watchdog starts with the next feed and then runs until reset. Set-once."]
    #[inline(always)]
    pub const fn set_wden(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "A time-out resets the chip (false: interrupt only). Set-once."]
    #[must_use]
    #[inline(always)]
    pub const fn wdreset(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "A time-out resets the chip (false: interrupt only). Set-once."]
    #[inline(always)]
    pub const fn set_wdreset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Time-out flag: set by a time-out, a feed error or a protected TC write. Cleared by writing 0 (only external and power-on resets clear it otherwise)."]
    #[must_use]
    #[inline(always)]
    pub const fn wdtof(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Time-out flag: set by a time-out, a feed error or a protected TC write. Cleared by writing 0 (only external and power-on resets clear it otherwise)."]
    #[inline(always)]
    pub const fn set_wdtof(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Warning interrupt flag: the counter is at or below warnint. Cleared by writing 1 (not while TV equals warnint)."]
    #[must_use]
    #[inline(always)]
    pub const fn wdint(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Warning interrupt flag: the counter is at or below warnint. Cleared by writing 1 (not while TV equals warnint)."]
    #[inline(always)]
    pub const fn set_wdint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "TC may only be changed once the counter is below warnint and window (false: any time). Set-once."]
    #[must_use]
    #[inline(always)]
    pub const fn wdprotect(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "TC may only be changed once the counter is below warnint and window (false: any time). Set-once."]
    #[inline(always)]
    pub const fn set_wdprotect(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "After the next feed, the watchdog oscillator can't be disabled or powered down. Set-once."]
    #[must_use]
    #[inline(always)]
    pub const fn lock(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "After the next feed, the watchdog oscillator can't be disabled or powered down. Set-once."]
    #[inline(always)]
    pub const fn set_lock(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
}
impl Default for Mod {
    #[inline(always)]
    fn default() -> Mod {
        Mod(0)
    }
}
impl core::fmt::Debug for Mod {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mod")
            .field("wden", &self.wden())
            .field("wdreset", &self.wdreset())
            .field("wdtof", &self.wdtof())
            .field("wdint", &self.wdint())
            .field("wdprotect", &self.wdprotect())
            .field("lock", &self.lock())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mod {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Mod {{ wden: {=bool:?}, wdreset: {=bool:?}, wdtof: {=bool:?}, wdint: {=bool:?}, wdprotect: {=bool:?}, lock: {=bool:?} }}" , self . wden () , self . wdreset () , self . wdtof () , self . wdint () , self . wdprotect () , self . lock ())
    }
}
#[doc = "Time-out value."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tc(pub u32);
impl Tc {
    #[doc = "Time-out in counter ticks (4 WDCLK each). Minimum 0xFF."]
    #[must_use]
    #[inline(always)]
    pub const fn count(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "Time-out in counter ticks (4 WDCLK each). Minimum 0xFF."]
    #[inline(always)]
    pub const fn set_count(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for Tc {
    #[inline(always)]
    fn default() -> Tc {
        Tc(0)
    }
}
impl core::fmt::Debug for Tc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tc").field("count", &self.count()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Tc {{ count: {=u32:?} }}", self.count())
    }
}
#[doc = "Counter value."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tv(pub u32);
impl Tv {
    #[doc = "Counter value."]
    #[must_use]
    #[inline(always)]
    pub const fn count(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "Counter value."]
    #[inline(always)]
    pub const fn set_count(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for Tv {
    #[inline(always)]
    fn default() -> Tv {
        Tv(0)
    }
}
impl core::fmt::Debug for Tv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tv").field("count", &self.count()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Tv {{ count: {=u32:?} }}", self.count())
    }
}
#[doc = "Warning interrupt compare value."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Warnint(pub u32);
impl Warnint {
    #[doc = "Interrupt when the counter's low 10 bits equal this and its upper bits are 0 (at most 1023 ticks before the time-out). 0: interrupt at the time-out."]
    #[must_use]
    #[inline(always)]
    pub const fn warnint(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x03ff;
        val as u16
    }
    #[doc = "Interrupt when the counter's low 10 bits equal this and its upper bits are 0 (at most 1023 ticks before the time-out). 0: interrupt at the time-out."]
    #[inline(always)]
    pub const fn set_warnint(&mut self, val: u16) {
        self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
    }
}
impl Default for Warnint {
    #[inline(always)]
    fn default() -> Warnint {
        Warnint(0)
    }
}
impl core::fmt::Debug for Warnint {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Warnint")
            .field("warnint", &self.warnint())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Warnint {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Warnint {{ warnint: {=u16:?} }}", self.warnint())
    }
}
#[doc = "Feed window."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Window(pub u32);
impl Window {
    #[doc = "Highest counter value at which a feed is allowed."]
    #[must_use]
    #[inline(always)]
    pub const fn window(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "Highest counter value at which a feed is allowed."]
    #[inline(always)]
    pub const fn set_window(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for Window {
    #[inline(always)]
    fn default() -> Window {
        Window(0)
    }
}
impl core::fmt::Debug for Window {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Window")
            .field("window", &self.window())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Window {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Window {{ window: {=u32:?} }}", self.window())
    }
}
