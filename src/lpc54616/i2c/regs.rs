#[doc = "Configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cfg(pub u32);
impl Cfg {
    #[doc = "Master enable. 0 resets the master function; its configuration is kept."]
    #[must_use]
    #[inline(always)]
    pub const fn msten(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Master enable. 0 resets the master function; its configuration is kept."]
    #[inline(always)]
    pub const fn set_msten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Slave enable. 0 resets the slave function; its configuration is kept."]
    #[must_use]
    #[inline(always)]
    pub const fn slven(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Slave enable. 0 resets the slave function; its configuration is kept."]
    #[inline(always)]
    pub const fn set_slven(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Monitor enable. 0 resets the monitor function; its configuration is kept."]
    #[must_use]
    #[inline(always)]
    pub const fn monen(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Monitor enable. 0 resets the monitor function; its configuration is kept."]
    #[inline(always)]
    pub const fn set_monen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Time-out enable (both time-outs). 0 resets the time-out function."]
    #[must_use]
    #[inline(always)]
    pub const fn timeouten(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Time-out enable (both time-outs). 0 resets the time-out function."]
    #[inline(always)]
    pub const fn set_timeouten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "The monitor stretches SCL until monrxdat is read, so no data is lost (but the monitor becomes intrusive)."]
    #[must_use]
    #[inline(always)]
    pub const fn monclkstr(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "The monitor stretches SCL until monrxdat is read, so no data is lost (but the monitor becomes intrusive)."]
    #[inline(always)]
    pub const fn set_monclkstr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Supported bus modes (applies to master, slave and monitor)."]
    #[must_use]
    #[inline(always)]
    pub const fn hscapable(&self) -> super::vals::Hscapable {
        let val = (self.0 >> 5usize) & 0x01;
        super::vals::Hscapable::from_bits(val as u8)
    }
    #[doc = "Supported bus modes (applies to master, slave and monitor)."]
    #[inline(always)]
    pub const fn set_hscapable(&mut self, val: super::vals::Hscapable) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val.to_bits() as u32) & 0x01) << 5usize);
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
            .field("msten", &self.msten())
            .field("slven", &self.slven())
            .field("monen", &self.monen())
            .field("timeouten", &self.timeouten())
            .field("monclkstr", &self.monclkstr())
            .field("hscapable", &self.hscapable())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cfg {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Cfg {{ msten: {=bool:?}, slven: {=bool:?}, monen: {=bool:?}, timeouten: {=bool:?}, monclkstr: {=bool:?}, hscapable: {:?} }}" , self . msten () , self . slven () , self . monen () , self . timeouten () , self . monclkstr () , self . hscapable ())
    }
}
#[doc = "Clock pre-divider for the entire I2C interface. This determines what time increments are used for the MSTTIME register, and controls some timing of the Slave function."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clkdiv(pub u32);
impl Clkdiv {
    #[doc = "This field controls how the Flexcomm clock (FCLK) is used by the I2C functions that need an internal clock in order to operate. 0x0000 = FCLK is used directly by the I2C. 0x0001 = FCLK is divided by 2 before use. 0x0002 = FCLK is divided by 3 before use. 0xFFFF = FCLK is divided by 65,536 before use."]
    #[must_use]
    #[inline(always)]
    pub const fn divval(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "This field controls how the Flexcomm clock (FCLK) is used by the I2C functions that need an internal clock in order to operate. 0x0000 = FCLK is used directly by the I2C. 0x0001 = FCLK is divided by 2 before use. 0x0002 = FCLK is divided by 3 before use. 0xFFFF = FCLK is divided by 65,536 before use."]
    #[inline(always)]
    pub const fn set_divval(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Clkdiv {
    #[inline(always)]
    fn default() -> Clkdiv {
        Clkdiv(0)
    }
}
impl core::fmt::Debug for Clkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clkdiv")
            .field("divval", &self.divval())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clkdiv {{ divval: {=u16:?} }}", self.divval())
    }
}
#[doc = "Peripheral identification register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Id(pub u32);
impl Id {
    #[doc = "Aperture: encoded as (aperture size/4K) -1, so 0x00 means a 4K aperture."]
    #[must_use]
    #[inline(always)]
    pub const fn aperture(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Aperture: encoded as (aperture size/4K) -1, so 0x00 means a 4K aperture."]
    #[inline(always)]
    pub const fn set_aperture(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Minor revision of module implementation."]
    #[must_use]
    #[inline(always)]
    pub const fn minor_rev(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x0f;
        val as u8
    }
    #[doc = "Minor revision of module implementation."]
    #[inline(always)]
    pub const fn set_minor_rev(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
    }
    #[doc = "Major revision of module implementation."]
    #[must_use]
    #[inline(always)]
    pub const fn major_rev(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x0f;
        val as u8
    }
    #[doc = "Major revision of module implementation."]
    #[inline(always)]
    pub const fn set_major_rev(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
    }
    #[doc = "Module identifier for the selected function."]
    #[must_use]
    #[inline(always)]
    pub const fn id(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Module identifier for the selected function."]
    #[inline(always)]
    pub const fn set_id(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Id {
    #[inline(always)]
    fn default() -> Id {
        Id(0)
    }
}
impl core::fmt::Debug for Id {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Id")
            .field("aperture", &self.aperture())
            .field("minor_rev", &self.minor_rev())
            .field("major_rev", &self.major_rev())
            .field("id", &self.id())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Id {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Id {{ aperture: {=u8:?}, minor_rev: {=u8:?}, major_rev: {=u8:?}, id: {=u16:?} }}",
            self.aperture(),
            self.minor_rev(),
            self.major_rev(),
            self.id()
        )
    }
}
#[doc = "Interrupt enables, at the positions of the STAT flags."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intenset(pub u32);
impl Intenset {
    #[doc = "Master pending."]
    #[must_use]
    #[inline(always)]
    pub const fn mstpendingen(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Master pending."]
    #[inline(always)]
    pub const fn set_mstpendingen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Master arbitration loss."]
    #[must_use]
    #[inline(always)]
    pub const fn mstarblossen(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Master arbitration loss."]
    #[inline(always)]
    pub const fn set_mstarblossen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Master Start/Stop error."]
    #[must_use]
    #[inline(always)]
    pub const fn mstststperren(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Master Start/Stop error."]
    #[inline(always)]
    pub const fn set_mstststperren(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Slave pending."]
    #[must_use]
    #[inline(always)]
    pub const fn slvpendingen(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Slave pending."]
    #[inline(always)]
    pub const fn set_slvpendingen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Slave not stretching."]
    #[must_use]
    #[inline(always)]
    pub const fn slvnotstren(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Slave not stretching."]
    #[inline(always)]
    pub const fn set_slvnotstren(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Slave deselected."]
    #[must_use]
    #[inline(always)]
    pub const fn slvdeselen(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Slave deselected."]
    #[inline(always)]
    pub const fn set_slvdeselen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Monitor data ready."]
    #[must_use]
    #[inline(always)]
    pub const fn monrdyen(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Monitor data ready."]
    #[inline(always)]
    pub const fn set_monrdyen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Monitor overrun."]
    #[must_use]
    #[inline(always)]
    pub const fn monoven(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Monitor overrun."]
    #[inline(always)]
    pub const fn set_monoven(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Monitor idle."]
    #[must_use]
    #[inline(always)]
    pub const fn monidleen(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Monitor idle."]
    #[inline(always)]
    pub const fn set_monidleen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Event time-out."]
    #[must_use]
    #[inline(always)]
    pub const fn eventtimeouten(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Event time-out."]
    #[inline(always)]
    pub const fn set_eventtimeouten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "SCL time-out."]
    #[must_use]
    #[inline(always)]
    pub const fn scltimeouten(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "SCL time-out."]
    #[inline(always)]
    pub const fn set_scltimeouten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
}
impl Default for Intenset {
    #[inline(always)]
    fn default() -> Intenset {
        Intenset(0)
    }
}
impl core::fmt::Debug for Intenset {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Intenset")
            .field("mstpendingen", &self.mstpendingen())
            .field("mstarblossen", &self.mstarblossen())
            .field("mstststperren", &self.mstststperren())
            .field("slvpendingen", &self.slvpendingen())
            .field("slvnotstren", &self.slvnotstren())
            .field("slvdeselen", &self.slvdeselen())
            .field("monrdyen", &self.monrdyen())
            .field("monoven", &self.monoven())
            .field("monidleen", &self.monidleen())
            .field("eventtimeouten", &self.eventtimeouten())
            .field("scltimeouten", &self.scltimeouten())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Intenset {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Intenset {{ mstpendingen: {=bool:?}, mstarblossen: {=bool:?}, mstststperren: {=bool:?}, slvpendingen: {=bool:?}, slvnotstren: {=bool:?}, slvdeselen: {=bool:?}, monrdyen: {=bool:?}, monoven: {=bool:?}, monidleen: {=bool:?}, eventtimeouten: {=bool:?}, scltimeouten: {=bool:?} }}" , self . mstpendingen () , self . mstarblossen () , self . mstststperren () , self . slvpendingen () , self . slvnotstren () , self . slvdeselen () , self . monrdyen () , self . monoven () , self . monidleen () , self . eventtimeouten () , self . scltimeouten ())
    }
}
#[doc = "Pending and enabled interrupts, at the positions of the STAT flags."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intstat(pub u32);
impl Intstat {
    #[doc = "Master pending."]
    #[must_use]
    #[inline(always)]
    pub const fn mstpending(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Master pending."]
    #[inline(always)]
    pub const fn set_mstpending(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Master arbitration loss."]
    #[must_use]
    #[inline(always)]
    pub const fn mstarbloss(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Master arbitration loss."]
    #[inline(always)]
    pub const fn set_mstarbloss(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Master Start/Stop error."]
    #[must_use]
    #[inline(always)]
    pub const fn mstststperr(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Master Start/Stop error."]
    #[inline(always)]
    pub const fn set_mstststperr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Slave pending."]
    #[must_use]
    #[inline(always)]
    pub const fn slvpending(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Slave pending."]
    #[inline(always)]
    pub const fn set_slvpending(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Slave not stretching."]
    #[must_use]
    #[inline(always)]
    pub const fn slvnotstr(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Slave not stretching."]
    #[inline(always)]
    pub const fn set_slvnotstr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Slave deselected."]
    #[must_use]
    #[inline(always)]
    pub const fn slvdesel(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Slave deselected."]
    #[inline(always)]
    pub const fn set_slvdesel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Monitor data ready."]
    #[must_use]
    #[inline(always)]
    pub const fn monrdy(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Monitor data ready."]
    #[inline(always)]
    pub const fn set_monrdy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Monitor overrun."]
    #[must_use]
    #[inline(always)]
    pub const fn monov(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Monitor overrun."]
    #[inline(always)]
    pub const fn set_monov(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Monitor idle."]
    #[must_use]
    #[inline(always)]
    pub const fn monidle(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Monitor idle."]
    #[inline(always)]
    pub const fn set_monidle(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Event time-out."]
    #[must_use]
    #[inline(always)]
    pub const fn eventtimeout(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Event time-out."]
    #[inline(always)]
    pub const fn set_eventtimeout(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "SCL time-out."]
    #[must_use]
    #[inline(always)]
    pub const fn scltimeout(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "SCL time-out."]
    #[inline(always)]
    pub const fn set_scltimeout(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
}
impl Default for Intstat {
    #[inline(always)]
    fn default() -> Intstat {
        Intstat(0)
    }
}
impl core::fmt::Debug for Intstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Intstat")
            .field("mstpending", &self.mstpending())
            .field("mstarbloss", &self.mstarbloss())
            .field("mstststperr", &self.mstststperr())
            .field("slvpending", &self.slvpending())
            .field("slvnotstr", &self.slvnotstr())
            .field("slvdesel", &self.slvdesel())
            .field("monrdy", &self.monrdy())
            .field("monov", &self.monov())
            .field("monidle", &self.monidle())
            .field("eventtimeout", &self.eventtimeout())
            .field("scltimeout", &self.scltimeout())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Intstat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Intstat {{ mstpending: {=bool:?}, mstarbloss: {=bool:?}, mstststperr: {=bool:?}, slvpending: {=bool:?}, slvnotstr: {=bool:?}, slvdesel: {=bool:?}, monrdy: {=bool:?}, monov: {=bool:?}, monidle: {=bool:?}, eventtimeout: {=bool:?}, scltimeout: {=bool:?} }}" , self . mstpending () , self . mstarbloss () , self . mstststperr () , self . slvpending () , self . slvnotstr () , self . slvdesel () , self . monrdy () , self . monov () , self . monidle () , self . eventtimeout () , self . scltimeout ())
    }
}
#[doc = "Monitor data."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Monrxdat(pub u32);
impl Monrxdat {
    #[doc = "Byte seen on the bus."]
    #[must_use]
    #[inline(always)]
    pub const fn monrxdat(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Byte seen on the bus."]
    #[inline(always)]
    pub const fn set_monrxdat(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "A Start preceded it."]
    #[must_use]
    #[inline(always)]
    pub const fn monstart(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "A Start preceded it."]
    #[inline(always)]
    pub const fn set_monstart(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "A repeated Start preceded it."]
    #[must_use]
    #[inline(always)]
    pub const fn monrestart(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "A repeated Start preceded it."]
    #[inline(always)]
    pub const fn set_monrestart(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "No receiver acknowledged it."]
    #[must_use]
    #[inline(always)]
    pub const fn monnack(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "No receiver acknowledged it."]
    #[inline(always)]
    pub const fn set_monnack(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
}
impl Default for Monrxdat {
    #[inline(always)]
    fn default() -> Monrxdat {
        Monrxdat(0)
    }
}
impl core::fmt::Debug for Monrxdat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Monrxdat")
            .field("monrxdat", &self.monrxdat())
            .field("monstart", &self.monstart())
            .field("monrestart", &self.monrestart())
            .field("monnack", &self.monnack())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Monrxdat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Monrxdat {{ monrxdat: {=u8:?}, monstart: {=bool:?}, monrestart: {=bool:?}, monnack: {=bool:?} }}" , self . monrxdat () , self . monstart () , self . monrestart () , self . monnack ())
    }
}
#[doc = "Master control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mstctl(pub u32);
impl Mstctl {
    #[doc = "Write 1 to continue with the next operation (after writing or reading data, etc.). Write-only."]
    #[must_use]
    #[inline(always)]
    pub const fn mstcontinue(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Write 1 to continue with the next operation (after writing or reading data, etc.). Write-only."]
    #[inline(always)]
    pub const fn set_mstcontinue(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write 1 to send a Start (or repeated Start) at the next allowed time."]
    #[must_use]
    #[inline(always)]
    pub const fn mststart(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write 1 to send a Start (or repeated Start) at the next allowed time."]
    #[inline(always)]
    pub const fn set_mststart(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Write 1 to send a Stop at the next allowed time (after a NACK when receiving)."]
    #[must_use]
    #[inline(always)]
    pub const fn mststop(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Write 1 to send a Stop at the next allowed time (after a NACK when receiving)."]
    #[inline(always)]
    pub const fn set_mststop(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "DMA handles master data (and the ACKs when receiving); Start, address and Stop stay with software. Clear it after a DMA transfer, before the next Start or Stop."]
    #[must_use]
    #[inline(always)]
    pub const fn mstdma(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "DMA handles master data (and the ACKs when receiving); Start, address and Stop stay with software. Clear it after a DMA transfer, before the next Start or Stop."]
    #[inline(always)]
    pub const fn set_mstdma(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
}
impl Default for Mstctl {
    #[inline(always)]
    fn default() -> Mstctl {
        Mstctl(0)
    }
}
impl core::fmt::Debug for Mstctl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mstctl")
            .field("mstcontinue", &self.mstcontinue())
            .field("mststart", &self.mststart())
            .field("mststop", &self.mststop())
            .field("mstdma", &self.mstdma())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mstctl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Mstctl {{ mstcontinue: {=bool:?}, mststart: {=bool:?}, mststop: {=bool:?}, mstdma: {=bool:?} }}" , self . mstcontinue () , self . mststart () , self . mststop () , self . mstdma ())
    }
}
#[doc = "Combined Master receiver and transmitter data register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mstdat(pub u32);
impl Mstdat {
    #[doc = "Master function data register. Read: read the most recently received data for the Master function. Write: transmit data using the Master function."]
    #[must_use]
    #[inline(always)]
    pub const fn data(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Master function data register. Read: read the most recently received data for the Master function. Write: transmit data using the Master function."]
    #[inline(always)]
    pub const fn set_data(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Mstdat {
    #[inline(always)]
    fn default() -> Mstdat {
        Mstdat(0)
    }
}
impl core::fmt::Debug for Mstdat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mstdat")
            .field("data", &self.data())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mstdat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Mstdat {{ data: {=u8:?} }}", self.data())
    }
}
#[doc = "Master timing."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Msttime(pub u32);
impl Msttime {
    #[doc = "Minimum SCL low time (tLOW; also tBUF and tSU;STA)."]
    #[must_use]
    #[inline(always)]
    pub const fn mstscllow(&self) -> super::vals::Clocks {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::Clocks::from_bits(val as u8)
    }
    #[doc = "Minimum SCL low time (tLOW; also tBUF and tSU;STA)."]
    #[inline(always)]
    pub const fn set_mstscllow(&mut self, val: super::vals::Clocks) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Minimum SCL high time (tHIGH; also tSU;STO and tHD;STA)."]
    #[must_use]
    #[inline(always)]
    pub const fn mstsclhigh(&self) -> super::vals::Clocks {
        let val = (self.0 >> 4usize) & 0x07;
        super::vals::Clocks::from_bits(val as u8)
    }
    #[doc = "Minimum SCL high time (tHIGH; also tSU;STO and tHD;STA)."]
    #[inline(always)]
    pub const fn set_mstsclhigh(&mut self, val: super::vals::Clocks) {
        self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
    }
}
impl Default for Msttime {
    #[inline(always)]
    fn default() -> Msttime {
        Msttime(0)
    }
}
impl core::fmt::Debug for Msttime {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Msttime")
            .field("mstscllow", &self.mstscllow())
            .field("mstsclhigh", &self.mstsclhigh())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Msttime {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Msttime {{ mstscllow: {:?}, mstsclhigh: {:?} }}",
            self.mstscllow(),
            self.mstsclhigh()
        )
    }
}
#[doc = "Slave address."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Slvadr(pub u32);
impl Slvadr {
    #[doc = "Address disabled (reset value): the address is ignored."]
    #[must_use]
    #[inline(always)]
    pub const fn sadisable(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Address disabled (reset value): the address is ignored."]
    #[inline(always)]
    pub const fn set_sadisable(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "7-bit slave address."]
    #[must_use]
    #[inline(always)]
    pub const fn slvadr(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x7f;
        val as u8
    }
    #[doc = "7-bit slave address."]
    #[inline(always)]
    pub const fn set_slvadr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 1usize)) | (((val as u32) & 0x7f) << 1usize);
    }
    #[doc = "slvadr(0) only: NACK all addresses unless autoack is set and the header matches slvadr(0) and automatchread."]
    #[must_use]
    #[inline(always)]
    pub const fn autonack(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "slvadr(0) only: NACK all addresses unless autoack is set and the header matches slvadr(0) and automatchread."]
    #[inline(always)]
    pub const fn set_autonack(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
}
impl Default for Slvadr {
    #[inline(always)]
    fn default() -> Slvadr {
        Slvadr(0)
    }
}
impl core::fmt::Debug for Slvadr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Slvadr")
            .field("sadisable", &self.sadisable())
            .field("slvadr", &self.slvadr())
            .field("autonack", &self.autonack())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Slvadr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Slvadr {{ sadisable: {=bool:?}, slvadr: {=u8:?}, autonack: {=bool:?} }}",
            self.sadisable(),
            self.slvadr(),
            self.autonack()
        )
    }
}
#[doc = "Slave control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Slvctl(pub u32);
impl Slvctl {
    #[doc = "Write 1 to continue (clears stat.slvpending): ACKs an address or received data. Only while slvpending is set."]
    #[must_use]
    #[inline(always)]
    pub const fn slvcontinue(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Write 1 to continue (clears stat.slvpending): ACKs an address or received data. Only while slvpending is set."]
    #[inline(always)]
    pub const fn set_slvcontinue(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write 1 to NACK the address or the received data."]
    #[must_use]
    #[inline(always)]
    pub const fn slvnack(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write 1 to NACK the address or the received data."]
    #[inline(always)]
    pub const fn set_slvnack(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "DMA handles slave data."]
    #[must_use]
    #[inline(always)]
    pub const fn slvdma(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "DMA handles slave data."]
    #[inline(always)]
    pub const fn set_slvdma(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Automatically ACK the next header that matches slvadr(0) in the direction automatchread, so DMA can take over (cleared by that ACK). Otherwise slvadr(0).autonack decides. See erratum I2C.1."]
    #[must_use]
    #[inline(always)]
    pub const fn autoack(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Automatically ACK the next header that matches slvadr(0) in the direction automatchread, so DMA can take over (cleared by that ACK). Otherwise slvadr(0).autonack decides. See erratum I2C.1."]
    #[inline(always)]
    pub const fn set_autoack(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Direction autoack expects."]
    #[must_use]
    #[inline(always)]
    pub const fn automatchread(&self) -> super::vals::Automatchread {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Automatchread::from_bits(val as u8)
    }
    #[doc = "Direction autoack expects."]
    #[inline(always)]
    pub const fn set_automatchread(&mut self, val: super::vals::Automatchread) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
}
impl Default for Slvctl {
    #[inline(always)]
    fn default() -> Slvctl {
        Slvctl(0)
    }
}
impl core::fmt::Debug for Slvctl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Slvctl")
            .field("slvcontinue", &self.slvcontinue())
            .field("slvnack", &self.slvnack())
            .field("slvdma", &self.slvdma())
            .field("autoack", &self.autoack())
            .field("automatchread", &self.automatchread())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Slvctl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Slvctl {{ slvcontinue: {=bool:?}, slvnack: {=bool:?}, slvdma: {=bool:?}, autoack: {=bool:?}, automatchread: {:?} }}" , self . slvcontinue () , self . slvnack () , self . slvdma () , self . autoack () , self . automatchread ())
    }
}
#[doc = "Combined Slave receiver and transmitter data register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Slvdat(pub u32);
impl Slvdat {
    #[doc = "Slave function data register. Read: read the most recently received data for the Slave function. Write: transmit data using the Slave function."]
    #[must_use]
    #[inline(always)]
    pub const fn data(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Slave function data register. Read: read the most recently received data for the Slave function. Write: transmit data using the Slave function."]
    #[inline(always)]
    pub const fn set_data(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Slvdat {
    #[inline(always)]
    fn default() -> Slvdat {
        Slvdat(0)
    }
}
impl core::fmt::Debug for Slvdat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Slvdat")
            .field("data", &self.data())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Slvdat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Slvdat {{ data: {=u8:?} }}", self.data())
    }
}
#[doc = "Qualifier for slave address 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Slvqual0(pub u32);
impl Slvqual0 {
    #[doc = "How slvqual0 qualifies slvadr(0)."]
    #[must_use]
    #[inline(always)]
    pub const fn qualmode0(&self) -> super::vals::Qualmode {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::Qualmode::from_bits(val as u8)
    }
    #[doc = "How slvqual0 qualifies slvadr(0)."]
    #[inline(always)]
    pub const fn set_qualmode0(&mut self, val: super::vals::Qualmode) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
    #[doc = "Mask or upper address (0: slvadr(0) is used as is)."]
    #[must_use]
    #[inline(always)]
    pub const fn slvqual0(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x7f;
        val as u8
    }
    #[doc = "Mask or upper address (0: slvadr(0) is used as is)."]
    #[inline(always)]
    pub const fn set_slvqual0(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 1usize)) | (((val as u32) & 0x7f) << 1usize);
    }
}
impl Default for Slvqual0 {
    #[inline(always)]
    fn default() -> Slvqual0 {
        Slvqual0(0)
    }
}
impl core::fmt::Debug for Slvqual0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Slvqual0")
            .field("qualmode0", &self.qualmode0())
            .field("slvqual0", &self.slvqual0())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Slvqual0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Slvqual0 {{ qualmode0: {:?}, slvqual0: {=u8:?} }}",
            self.qualmode0(),
            self.slvqual0()
        )
    }
}
#[doc = "Status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Stat(pub u32);
impl Stat {
    #[doc = "Master pending: the master is idle or waits for software (see mststate). Not set for events handled by DMA (mstctl.mstdma). Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn mstpending(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Master pending: the master is idle or waits for software (see mststate). Not set for events handled by DMA (mstctl.mstdma). Read-only."]
    #[inline(always)]
    pub const fn set_mstpending(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Master state, valid while mstpending is set. Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn mststate(&self) -> super::vals::Mststate {
        let val = (self.0 >> 1usize) & 0x07;
        super::vals::Mststate::from_bits(val as u8)
    }
    #[doc = "Master state, valid while mstpending is set. Read-only."]
    #[inline(always)]
    pub const fn set_mststate(&mut self, val: super::vals::Mststate) {
        self.0 = (self.0 & !(0x07 << 1usize)) | (((val.to_bits() as u32) & 0x07) << 1usize);
    }
    #[doc = "Master lost arbitration (and went idle). Write 1 to clear; mstctl.mstcontinue clears it too."]
    #[must_use]
    #[inline(always)]
    pub const fn mstarbloss(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Master lost arbitration (and went idle). Write 1 to clear; mstctl.mstcontinue clears it too."]
    #[inline(always)]
    pub const fn set_mstarbloss(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Master saw a Start or Stop where the I2C specification doesn't allow one (and went idle). Write 1 to clear; mstctl.mstcontinue clears it too."]
    #[must_use]
    #[inline(always)]
    pub const fn mstststperr(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Master saw a Start or Stop where the I2C specification doesn't allow one (and went idle). Write 1 to clear; mstctl.mstcontinue clears it too."]
    #[inline(always)]
    pub const fn set_mstststperr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Slave pending: the slave waits for software (see slvstate). Not set for events handled by DMA (slvctl.slvdma). Cleared by slvctl.slvcontinue. Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn slvpending(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Slave pending: the slave waits for software (see slvstate). Not set for events handled by DMA (slvctl.slvdma). Cleared by slvctl.slvcontinue. Read-only."]
    #[inline(always)]
    pub const fn set_slvpending(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Slave state, valid while slvpending is set. Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn slvstate(&self) -> super::vals::Slvstate {
        let val = (self.0 >> 9usize) & 0x03;
        super::vals::Slvstate::from_bits(val as u8)
    }
    #[doc = "Slave state, valid while slvpending is set. Read-only."]
    #[inline(always)]
    pub const fn set_slvstate(&mut self, val: super::vals::Slvstate) {
        self.0 = (self.0 & !(0x03 << 9usize)) | (((val.to_bits() as u32) & 0x03) << 9usize);
    }
    #[doc = "The slave isn't stretching SCL (deep-sleep may be entered). Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn slvnotstr(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "The slave isn't stretching SCL (deep-sleep may be entered). Read-only."]
    #[inline(always)]
    pub const fn set_slvnotstr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Slave address (0..=3, slvadr(n)) that matched. Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn slvidx(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x03;
        val as u8
    }
    #[doc = "Slave address (0..=3, slvadr(n)) that matched. Read-only."]
    #[inline(always)]
    pub const fn set_slvidx(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 12usize)) | (((val as u32) & 0x03) << 12usize);
    }
    #[doc = "Slave selected: set after an address match is acknowledged; cleared by a non-matching address, a NACKed address, a Stop, or the master NACKing slave data. Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn slvsel(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Slave selected: set after an address match is acknowledged; cleared by a non-matching address, a NACKed address, a Stop, or the master NACKing slave data. Read-only."]
    #[inline(always)]
    pub const fn set_slvsel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Slave deselected: slvsel went from 1 to 0. Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn slvdesel(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Slave deselected: slvsel went from 1 to 0. Write 1 to clear."]
    #[inline(always)]
    pub const fn set_slvdesel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Monitor data waiting in monrxdat; cleared by reading it. Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn monrdy(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Monitor data waiting in monrxdat; cleared by reading it. Read-only."]
    #[inline(always)]
    pub const fn set_monrdy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Monitor overrun (only without cfg.monclkstr). Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn monov(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Monitor overrun (only without cfg.monclkstr). Write 1 to clear."]
    #[inline(always)]
    pub const fn set_monov(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "The monitor sees the bus active (a Start more recent than a Stop). Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn monactive(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "The monitor sees the bus active (a Start more recent than a Stop). Read-only."]
    #[inline(always)]
    pub const fn set_monactive(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "The bus went from active to idle. Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn monidle(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "The bus went from active to idle. Write 1 to clear."]
    #[inline(always)]
    pub const fn set_monidle(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Time between bus events (Start, SCL edges, Stop) exceeded timeout, while the bus wasn't idle. Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn eventtimeout(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Time between bus events (Start, SCL edges, Stop) exceeded timeout, while the bus wasn't idle. Write 1 to clear."]
    #[inline(always)]
    pub const fn set_eventtimeout(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "SCL stayed low longer than timeout (SMBus). Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn scltimeout(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "SCL stayed low longer than timeout (SMBus). Write 1 to clear."]
    #[inline(always)]
    pub const fn set_scltimeout(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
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
            .field("mstpending", &self.mstpending())
            .field("mststate", &self.mststate())
            .field("mstarbloss", &self.mstarbloss())
            .field("mstststperr", &self.mstststperr())
            .field("slvpending", &self.slvpending())
            .field("slvstate", &self.slvstate())
            .field("slvnotstr", &self.slvnotstr())
            .field("slvidx", &self.slvidx())
            .field("slvsel", &self.slvsel())
            .field("slvdesel", &self.slvdesel())
            .field("monrdy", &self.monrdy())
            .field("monov", &self.monov())
            .field("monactive", &self.monactive())
            .field("monidle", &self.monidle())
            .field("eventtimeout", &self.eventtimeout())
            .field("scltimeout", &self.scltimeout())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Stat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Stat {{ mstpending: {=bool:?}, mststate: {:?}, mstarbloss: {=bool:?}, mstststperr: {=bool:?}, slvpending: {=bool:?}, slvstate: {:?}, slvnotstr: {=bool:?}, slvidx: {=u8:?}, slvsel: {=bool:?}, slvdesel: {=bool:?}, monrdy: {=bool:?}, monov: {=bool:?}, monactive: {=bool:?}, monidle: {=bool:?}, eventtimeout: {=bool:?}, scltimeout: {=bool:?} }}" , self . mstpending () , self . mststate () , self . mstarbloss () , self . mstststperr () , self . slvpending () , self . slvstate () , self . slvnotstr () , self . slvidx () , self . slvsel () , self . slvdesel () , self . monrdy () , self . monov () , self . monactive () , self . monidle () , self . eventtimeout () , self . scltimeout ())
    }
}
#[doc = "Time-out value."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Timeout(pub u32);
impl Timeout {
    #[doc = "Bits 3:0 of the time-out, fixed to 0xF. Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn tomin(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Bits 3:0 of the time-out, fixed to 0xF. Read-only."]
    #[inline(always)]
    pub const fn set_tomin(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Time-out after 16 * (to + 1) I2C function clocks (0xFFF at reset: 65536)."]
    #[must_use]
    #[inline(always)]
    pub const fn to(&self) -> u16 {
        let val = (self.0 >> 4usize) & 0x0fff;
        val as u16
    }
    #[doc = "Time-out after 16 * (to + 1) I2C function clocks (0xFFF at reset: 65536)."]
    #[inline(always)]
    pub const fn set_to(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 4usize)) | (((val as u32) & 0x0fff) << 4usize);
    }
}
impl Default for Timeout {
    #[inline(always)]
    fn default() -> Timeout {
        Timeout(0)
    }
}
impl core::fmt::Debug for Timeout {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Timeout")
            .field("tomin", &self.tomin())
            .field("to", &self.to())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Timeout {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Timeout {{ tomin: {=u8:?}, to: {=u16:?} }}",
            self.tomin(),
            self.to()
        )
    }
}
