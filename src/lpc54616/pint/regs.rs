#[doc = "Falling edge detect."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fall(pub u32);
impl Fall {
    #[doc = "Falling edge on pin interrupt n since reset or since the bit was cleared. Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn fdet(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Falling edge on pin interrupt n since reset or since the bit was cleared. Write 1 to clear."]
    #[inline(always)]
    pub const fn set_fdet(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Fall {
    #[inline(always)]
    fn default() -> Fall {
        Fall(0)
    }
}
impl core::fmt::Debug for Fall {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fall")
            .field("fdet[0]", &self.fdet(0usize))
            .field("fdet[1]", &self.fdet(1usize))
            .field("fdet[2]", &self.fdet(2usize))
            .field("fdet[3]", &self.fdet(3usize))
            .field("fdet[4]", &self.fdet(4usize))
            .field("fdet[5]", &self.fdet(5usize))
            .field("fdet[6]", &self.fdet(6usize))
            .field("fdet[7]", &self.fdet(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fall {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Fall {{ fdet[0]: {=bool:?}, fdet[1]: {=bool:?}, fdet[2]: {=bool:?}, fdet[3]: {=bool:?}, fdet[4]: {=bool:?}, fdet[5]: {=bool:?}, fdet[6]: {=bool:?}, fdet[7]: {=bool:?} }}" , self . fdet (0usize) , self . fdet (1usize) , self . fdet (2usize) , self . fdet (3usize) , self . fdet (4usize) , self . fdet (5usize) , self . fdet (6usize) , self . fdet (7usize))
    }
}
#[doc = "Falling-edge interrupt enable or active level."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ienf(pub u32);
impl Ienf {
    #[doc = "Pin interrupt n: falling-edge interrupt enabled (edge mode) or active HIGH (level mode; false = active LOW)."]
    #[must_use]
    #[inline(always)]
    pub const fn enaf(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Pin interrupt n: falling-edge interrupt enabled (edge mode) or active HIGH (level mode; false = active LOW)."]
    #[inline(always)]
    pub const fn set_enaf(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Ienf {
    #[inline(always)]
    fn default() -> Ienf {
        Ienf(0)
    }
}
impl core::fmt::Debug for Ienf {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ienf")
            .field("enaf[0]", &self.enaf(0usize))
            .field("enaf[1]", &self.enaf(1usize))
            .field("enaf[2]", &self.enaf(2usize))
            .field("enaf[3]", &self.enaf(3usize))
            .field("enaf[4]", &self.enaf(4usize))
            .field("enaf[5]", &self.enaf(5usize))
            .field("enaf[6]", &self.enaf(6usize))
            .field("enaf[7]", &self.enaf(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ienf {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ienf {{ enaf[0]: {=bool:?}, enaf[1]: {=bool:?}, enaf[2]: {=bool:?}, enaf[3]: {=bool:?}, enaf[4]: {=bool:?}, enaf[5]: {=bool:?}, enaf[6]: {=bool:?}, enaf[7]: {=bool:?} }}" , self . enaf (0usize) , self . enaf (1usize) , self . enaf (2usize) , self . enaf (3usize) , self . enaf (4usize) , self . enaf (5usize) , self . enaf (6usize) , self . enaf (7usize))
    }
}
#[doc = "Rising-edge or level interrupt enable."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ienr(pub u32);
impl Ienr {
    #[doc = "Pin interrupt n: rising-edge interrupt enabled (edge mode) or level interrupt enabled (level mode)."]
    #[must_use]
    #[inline(always)]
    pub const fn enrl(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Pin interrupt n: rising-edge interrupt enabled (edge mode) or level interrupt enabled (level mode)."]
    #[inline(always)]
    pub const fn set_enrl(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Ienr {
    #[inline(always)]
    fn default() -> Ienr {
        Ienr(0)
    }
}
impl core::fmt::Debug for Ienr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ienr")
            .field("enrl[0]", &self.enrl(0usize))
            .field("enrl[1]", &self.enrl(1usize))
            .field("enrl[2]", &self.enrl(2usize))
            .field("enrl[3]", &self.enrl(3usize))
            .field("enrl[4]", &self.enrl(4usize))
            .field("enrl[5]", &self.enrl(5usize))
            .field("enrl[6]", &self.enrl(6usize))
            .field("enrl[7]", &self.enrl(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ienr {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ienr {{ enrl[0]: {=bool:?}, enrl[1]: {=bool:?}, enrl[2]: {=bool:?}, enrl[3]: {=bool:?}, enrl[4]: {=bool:?}, enrl[5]: {=bool:?}, enrl[6]: {=bool:?}, enrl[7]: {=bool:?} }}" , self . enrl (0usize) , self . enrl (1usize) , self . enrl (2usize) , self . enrl (3usize) , self . enrl (4usize) , self . enrl (5usize) , self . enrl (6usize) , self . enrl (7usize))
    }
}
#[doc = "Pin interrupt mode."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Isel(pub u32);
impl Isel {
    #[doc = "Mode of pin interrupt n."]
    #[must_use]
    #[inline(always)]
    pub const fn pmode(&self, n: usize) -> super::vals::Pmode {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        super::vals::Pmode::from_bits(val as u8)
    }
    #[doc = "Mode of pin interrupt n."]
    #[inline(always)]
    pub const fn set_pmode(&mut self, n: usize, val: super::vals::Pmode) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
    }
}
impl Default for Isel {
    #[inline(always)]
    fn default() -> Isel {
        Isel(0)
    }
}
impl core::fmt::Debug for Isel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Isel")
            .field("pmode[0]", &self.pmode(0usize))
            .field("pmode[1]", &self.pmode(1usize))
            .field("pmode[2]", &self.pmode(2usize))
            .field("pmode[3]", &self.pmode(3usize))
            .field("pmode[4]", &self.pmode(4usize))
            .field("pmode[5]", &self.pmode(5usize))
            .field("pmode[6]", &self.pmode(6usize))
            .field("pmode[7]", &self.pmode(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Isel {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Isel {{ pmode[0]: {:?}, pmode[1]: {:?}, pmode[2]: {:?}, pmode[3]: {:?}, pmode[4]: {:?}, pmode[5]: {:?}, pmode[6]: {:?}, pmode[7]: {:?} }}" , self . pmode (0usize) , self . pmode (1usize) , self . pmode (2usize) , self . pmode (3usize) , self . pmode (4usize) , self . pmode (5usize) , self . pmode (6usize) , self . pmode (7usize))
    }
}
#[doc = "Pin interrupt status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ist(pub u32);
impl Ist {
    #[doc = "Pin interrupt n is requesting an interrupt. Write 1: clear the edge detection (edge mode) or toggle the active level (level mode)."]
    #[must_use]
    #[inline(always)]
    pub const fn pstat(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Pin interrupt n is requesting an interrupt. Write 1: clear the edge detection (edge mode) or toggle the active level (level mode)."]
    #[inline(always)]
    pub const fn set_pstat(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Ist {
    #[inline(always)]
    fn default() -> Ist {
        Ist(0)
    }
}
impl core::fmt::Debug for Ist {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ist")
            .field("pstat[0]", &self.pstat(0usize))
            .field("pstat[1]", &self.pstat(1usize))
            .field("pstat[2]", &self.pstat(2usize))
            .field("pstat[3]", &self.pstat(3usize))
            .field("pstat[4]", &self.pstat(4usize))
            .field("pstat[5]", &self.pstat(5usize))
            .field("pstat[6]", &self.pstat(6usize))
            .field("pstat[7]", &self.pstat(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ist {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ist {{ pstat[0]: {=bool:?}, pstat[1]: {=bool:?}, pstat[2]: {=bool:?}, pstat[3]: {=bool:?}, pstat[4]: {=bool:?}, pstat[5]: {=bool:?}, pstat[6]: {=bool:?}, pstat[7]: {=bool:?} }}" , self . pstat (0usize) , self . pstat (1usize) , self . pstat (2usize) , self . pstat (3usize) , self . pstat (4usize) , self . pstat (5usize) , self . pstat (6usize) , self . pstat (7usize))
    }
}
#[doc = "Pattern match bit slice configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pmcfg(pub u32);
impl Pmcfg {
    #[doc = "Slice n ends a product term: pin interrupt n is raised when the term matches, and slice n + 1 starts a new term. Slice 7 is always an endpoint."]
    #[must_use]
    #[inline(always)]
    pub const fn prod_endpts(&self, n: usize) -> bool {
        assert!(n < 7usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Slice n ends a product term: pin interrupt n is raised when the term matches, and slice n + 1 starts a new term. Slice 7 is always an endpoint."]
    #[inline(always)]
    pub const fn set_prod_endpts(&mut self, n: usize, val: bool) {
        assert!(n < 7usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Match condition of bit slice n."]
    #[must_use]
    #[inline(always)]
    pub const fn cfg(&self, n: usize) -> super::vals::Cfg {
        assert!(n < 8usize);
        let offs = 8usize + n * 3usize;
        let val = (self.0 >> offs) & 0x07;
        super::vals::Cfg::from_bits(val as u8)
    }
    #[doc = "Match condition of bit slice n."]
    #[inline(always)]
    pub const fn set_cfg(&mut self, n: usize, val: super::vals::Cfg) {
        assert!(n < 8usize);
        let offs = 8usize + n * 3usize;
        self.0 = (self.0 & !(0x07 << offs)) | (((val.to_bits() as u32) & 0x07) << offs);
    }
}
impl Default for Pmcfg {
    #[inline(always)]
    fn default() -> Pmcfg {
        Pmcfg(0)
    }
}
impl core::fmt::Debug for Pmcfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pmcfg")
            .field("prod_endpts[0]", &self.prod_endpts(0usize))
            .field("prod_endpts[1]", &self.prod_endpts(1usize))
            .field("prod_endpts[2]", &self.prod_endpts(2usize))
            .field("prod_endpts[3]", &self.prod_endpts(3usize))
            .field("prod_endpts[4]", &self.prod_endpts(4usize))
            .field("prod_endpts[5]", &self.prod_endpts(5usize))
            .field("prod_endpts[6]", &self.prod_endpts(6usize))
            .field("cfg[0]", &self.cfg(0usize))
            .field("cfg[1]", &self.cfg(1usize))
            .field("cfg[2]", &self.cfg(2usize))
            .field("cfg[3]", &self.cfg(3usize))
            .field("cfg[4]", &self.cfg(4usize))
            .field("cfg[5]", &self.cfg(5usize))
            .field("cfg[6]", &self.cfg(6usize))
            .field("cfg[7]", &self.cfg(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pmcfg {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pmcfg {{ prod_endpts[0]: {=bool:?}, prod_endpts[1]: {=bool:?}, prod_endpts[2]: {=bool:?}, prod_endpts[3]: {=bool:?}, prod_endpts[4]: {=bool:?}, prod_endpts[5]: {=bool:?}, prod_endpts[6]: {=bool:?}, cfg[0]: {:?}, cfg[1]: {:?}, cfg[2]: {:?}, cfg[3]: {:?}, cfg[4]: {:?}, cfg[5]: {:?}, cfg[6]: {:?}, cfg[7]: {:?} }}" , self . prod_endpts (0usize) , self . prod_endpts (1usize) , self . prod_endpts (2usize) , self . prod_endpts (3usize) , self . prod_endpts (4usize) , self . prod_endpts (5usize) , self . prod_endpts (6usize) , self . cfg (0usize) , self . cfg (1usize) , self . cfg (2usize) , self . cfg (3usize) , self . cfg (4usize) , self . cfg (5usize) , self . cfg (6usize) , self . cfg (7usize))
    }
}
#[doc = "Pattern match control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pmctrl(pub u32);
impl Pmctrl {
    #[doc = "Source of the 8 pin interrupt requests."]
    #[must_use]
    #[inline(always)]
    pub const fn sel_pmatch(&self) -> super::vals::SelPmatch {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::SelPmatch::from_bits(val as u8)
    }
    #[doc = "Source of the 8 pin interrupt requests."]
    #[inline(always)]
    pub const fn set_sel_pmatch(&mut self, val: super::vals::SelPmatch) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
    #[doc = "Assert RXEV to the CPU when any product term matches (also with sel_pmatch = PinInterrupt)."]
    #[must_use]
    #[inline(always)]
    pub const fn ena_rxev(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Assert RXEV to the CPU when any product term matches (also with sel_pmatch = PinInterrupt)."]
    #[inline(always)]
    pub const fn set_ena_rxev(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Product term ending at slice n currently matches. Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn pmat(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = 24usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Product term ending at slice n currently matches. Read-only."]
    #[inline(always)]
    pub const fn set_pmat(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 24usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Pmctrl {
    #[inline(always)]
    fn default() -> Pmctrl {
        Pmctrl(0)
    }
}
impl core::fmt::Debug for Pmctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pmctrl")
            .field("sel_pmatch", &self.sel_pmatch())
            .field("ena_rxev", &self.ena_rxev())
            .field("pmat[0]", &self.pmat(0usize))
            .field("pmat[1]", &self.pmat(1usize))
            .field("pmat[2]", &self.pmat(2usize))
            .field("pmat[3]", &self.pmat(3usize))
            .field("pmat[4]", &self.pmat(4usize))
            .field("pmat[5]", &self.pmat(5usize))
            .field("pmat[6]", &self.pmat(6usize))
            .field("pmat[7]", &self.pmat(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pmctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pmctrl {{ sel_pmatch: {:?}, ena_rxev: {=bool:?}, pmat[0]: {=bool:?}, pmat[1]: {=bool:?}, pmat[2]: {=bool:?}, pmat[3]: {=bool:?}, pmat[4]: {=bool:?}, pmat[5]: {=bool:?}, pmat[6]: {=bool:?}, pmat[7]: {=bool:?} }}" , self . sel_pmatch () , self . ena_rxev () , self . pmat (0usize) , self . pmat (1usize) , self . pmat (2usize) , self . pmat (3usize) , self . pmat (4usize) , self . pmat (5usize) , self . pmat (6usize) , self . pmat (7usize))
    }
}
#[doc = "Pattern match bit slice sources."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pmsrc(pub u32);
impl Pmsrc {
    #[doc = "Input of bit slice n: pin interrupt input 0..7 (the pin chosen by inputmux.pintsel(input))."]
    #[must_use]
    #[inline(always)]
    pub const fn src(&self, n: usize) -> u8 {
        assert!(n < 8usize);
        let offs = 8usize + n * 3usize;
        let val = (self.0 >> offs) & 0x07;
        val as u8
    }
    #[doc = "Input of bit slice n: pin interrupt input 0..7 (the pin chosen by inputmux.pintsel(input))."]
    #[inline(always)]
    pub const fn set_src(&mut self, n: usize, val: u8) {
        assert!(n < 8usize);
        let offs = 8usize + n * 3usize;
        self.0 = (self.0 & !(0x07 << offs)) | (((val as u32) & 0x07) << offs);
    }
}
impl Default for Pmsrc {
    #[inline(always)]
    fn default() -> Pmsrc {
        Pmsrc(0)
    }
}
impl core::fmt::Debug for Pmsrc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pmsrc")
            .field("src[0]", &self.src(0usize))
            .field("src[1]", &self.src(1usize))
            .field("src[2]", &self.src(2usize))
            .field("src[3]", &self.src(3usize))
            .field("src[4]", &self.src(4usize))
            .field("src[5]", &self.src(5usize))
            .field("src[6]", &self.src(6usize))
            .field("src[7]", &self.src(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pmsrc {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pmsrc {{ src[0]: {=u8:?}, src[1]: {=u8:?}, src[2]: {=u8:?}, src[3]: {=u8:?}, src[4]: {=u8:?}, src[5]: {=u8:?}, src[6]: {=u8:?}, src[7]: {=u8:?} }}" , self . src (0usize) , self . src (1usize) , self . src (2usize) , self . src (3usize) , self . src (4usize) , self . src (5usize) , self . src (6usize) , self . src (7usize))
    }
}
#[doc = "Rising edge detect."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rise(pub u32);
impl Rise {
    #[doc = "Rising edge on pin interrupt n since reset or since the bit was cleared. Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn rdet(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Rising edge on pin interrupt n since reset or since the bit was cleared. Write 1 to clear."]
    #[inline(always)]
    pub const fn set_rdet(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Rise {
    #[inline(always)]
    fn default() -> Rise {
        Rise(0)
    }
}
impl core::fmt::Debug for Rise {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rise")
            .field("rdet[0]", &self.rdet(0usize))
            .field("rdet[1]", &self.rdet(1usize))
            .field("rdet[2]", &self.rdet(2usize))
            .field("rdet[3]", &self.rdet(3usize))
            .field("rdet[4]", &self.rdet(4usize))
            .field("rdet[5]", &self.rdet(5usize))
            .field("rdet[6]", &self.rdet(6usize))
            .field("rdet[7]", &self.rdet(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rise {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Rise {{ rdet[0]: {=bool:?}, rdet[1]: {=bool:?}, rdet[2]: {=bool:?}, rdet[3]: {=bool:?}, rdet[4]: {=bool:?}, rdet[5]: {=bool:?}, rdet[6]: {=bool:?}, rdet[7]: {=bool:?} }}" , self . rdet (0usize) , self . rdet (1usize) , self . rdet (2usize) , self . rdet (3usize) , self . rdet (4usize) , self . rdet (5usize) , self . rdet (6usize) , self . rdet (7usize))
    }
}
