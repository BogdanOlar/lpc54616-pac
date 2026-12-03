#[doc = "Control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "Enable the channel interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn inten(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Enable the channel interrupt."]
    #[inline(always)]
    pub const fn set_inten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Timer mode."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 1usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Timer mode."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 1usize)) | (((val.to_bits() as u32) & 0x03) << 1usize);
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
            .field("inten", &self.inten())
            .field("mode", &self.mode())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctrl {{ inten: {=bool:?}, mode: {:?} }}",
            self.inten(),
            self.mode()
        )
    }
}
#[doc = "Idle channel."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IdleCh(pub u32);
impl IdleCh {
    #[doc = "Lowest idle channel, 0xF if none. Shifted by 4, so the raw register value is the channel's offset from the MRT base."]
    #[must_use]
    #[inline(always)]
    pub const fn chan(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "Lowest idle channel, 0xF if none. Shifted by 4, so the raw register value is the channel's offset from the MRT base."]
    #[inline(always)]
    pub const fn set_chan(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
    }
}
impl Default for IdleCh {
    #[inline(always)]
    fn default() -> IdleCh {
        IdleCh(0)
    }
}
impl core::fmt::Debug for IdleCh {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("IdleCh")
            .field("chan", &self.chan())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for IdleCh {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "IdleCh {{ chan: {=u8:?} }}", self.chan())
    }
}
#[doc = "Interval."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intval(pub u32);
impl Intval {
    #[doc = "Interval: the channel counts down from ivalue - 1. Writing it to an idle channel starts it. Writing 0 to a running channel stops it (at once with load, otherwise at the end of the interval)."]
    #[must_use]
    #[inline(always)]
    pub const fn ivalue(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "Interval: the channel counts down from ivalue - 1. Writing it to an idle channel starts it. Writing 0 to a running channel stops it (at once with load, otherwise at the end of the interval)."]
    #[inline(always)]
    pub const fn set_ivalue(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
    #[doc = "Force load: load ivalue - 1 into the timer at once, also while running. Otherwise a running channel takes the new value at the end of the interval (repeat mode). Write-only, reads 0."]
    #[must_use]
    #[inline(always)]
    pub const fn load(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Force load: load ivalue - 1 into the timer at once, also while running. Otherwise a running channel takes the new value at the end of the interval (repeat mode). Write-only, reads 0."]
    #[inline(always)]
    pub const fn set_load(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Intval {
    #[inline(always)]
    fn default() -> Intval {
        Intval(0)
    }
}
impl core::fmt::Debug for Intval {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Intval")
            .field("ivalue", &self.ivalue())
            .field("load", &self.load())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Intval {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Intval {{ ivalue: {=u32:?}, load: {=bool:?} }}",
            self.ivalue(),
            self.load()
        )
    }
}
#[doc = "Global interrupt flags."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IrqFlag(pub u32);
impl IrqFlag {
    #[doc = "Channel n interrupt pending. Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn gflag(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Channel n interrupt pending. Write 1 to clear."]
    #[inline(always)]
    pub const fn set_gflag(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for IrqFlag {
    #[inline(always)]
    fn default() -> IrqFlag {
        IrqFlag(0)
    }
}
impl core::fmt::Debug for IrqFlag {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("IrqFlag")
            .field("gflag[0]", &self.gflag(0usize))
            .field("gflag[1]", &self.gflag(1usize))
            .field("gflag[2]", &self.gflag(2usize))
            .field("gflag[3]", &self.gflag(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for IrqFlag {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "IrqFlag {{ gflag[0]: {=bool:?}, gflag[1]: {=bool:?}, gflag[2]: {=bool:?}, gflag[3]: {=bool:?} }}" , self . gflag (0usize) , self . gflag (1usize) , self . gflag (2usize) , self . gflag (3usize))
    }
}
#[doc = "Module configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Modcfg(pub u32);
impl Modcfg {
    #[doc = "Number of channels: 4. Read-only. (UM10912 gives reset value 3; the board reads 4.)."]
    #[must_use]
    #[inline(always)]
    pub const fn noc(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Number of channels: 4. Read-only. (UM10912 gives reset value 3; the board reads 4.)."]
    #[inline(always)]
    pub const fn set_noc(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Timer width in bits: 24. Read-only. (UM10912 gives reset value 0x17; the board reads 24.)."]
    #[must_use]
    #[inline(always)]
    pub const fn nob(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x1f;
        val as u8
    }
    #[doc = "Timer width in bits: 24. Read-only. (UM10912 gives reset value 0x17; the board reads 24.)."]
    #[inline(always)]
    pub const fn set_nob(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 4usize)) | (((val as u32) & 0x1f) << 4usize);
    }
    #[doc = "Multi-task mode: reading idle_ch reserves the channel (stat.inuse), and a channel is idle only when not running, no interrupt pending and not in use. false: hardware status mode, inuse flags held at 0."]
    #[must_use]
    #[inline(always)]
    pub const fn multitask(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Multi-task mode: reading idle_ch reserves the channel (stat.inuse), and a channel is idle only when not running, no interrupt pending and not in use. false: hardware status mode, inuse flags held at 0."]
    #[inline(always)]
    pub const fn set_multitask(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Modcfg {
    #[inline(always)]
    fn default() -> Modcfg {
        Modcfg(0)
    }
}
impl core::fmt::Debug for Modcfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Modcfg")
            .field("noc", &self.noc())
            .field("nob", &self.nob())
            .field("multitask", &self.multitask())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Modcfg {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Modcfg {{ noc: {=u8:?}, nob: {=u8:?}, multitask: {=bool:?} }}",
            self.noc(),
            self.nob(),
            self.multitask()
        )
    }
}
#[doc = "Status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Stat(pub u32);
impl Stat {
    #[doc = "Interrupt pending: the interval ended. Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn intflag(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt pending: the interval ended. Write 1 to clear."]
    #[inline(always)]
    pub const fn set_intflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Running. Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn run(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Running. Read-only."]
    #[inline(always)]
    pub const fn set_run(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "In use (only with modcfg.multitask): set when idle_ch returns this channel. Write 1 to release the channel."]
    #[must_use]
    #[inline(always)]
    pub const fn inuse(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "In use (only with modcfg.multitask): set when idle_ch returns this channel. Write 1 to release the channel."]
    #[inline(always)]
    pub const fn set_inuse(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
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
            .field("intflag", &self.intflag())
            .field("run", &self.run())
            .field("inuse", &self.inuse())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Stat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Stat {{ intflag: {=bool:?}, run: {=bool:?}, inuse: {=bool:?} }}",
            self.intflag(),
            self.run(),
            self.inuse()
        )
    }
}
#[doc = "Timer value."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Timer(pub u32);
impl Timer {
    #[doc = "Current down-counter value. 0xFF_FFFF while idle."]
    #[must_use]
    #[inline(always)]
    pub const fn value(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "Current down-counter value. 0xFF_FFFF while idle."]
    #[inline(always)]
    pub const fn set_value(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for Timer {
    #[inline(always)]
    fn default() -> Timer {
        Timer(0)
    }
}
impl core::fmt::Debug for Timer {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Timer")
            .field("value", &self.value())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Timer {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Timer {{ value: {=u32:?} }}", self.value())
    }
}
