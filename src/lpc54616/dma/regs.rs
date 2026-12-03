#[doc = "Abort."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Abort(pub u32);
impl Abort {
    #[doc = "Write 1 to abort channel n (disabled and not busy)."]
    #[must_use]
    #[inline(always)]
    pub const fn abortctrl(&self, n: usize) -> bool {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Write 1 to abort channel n (disabled and not busy)."]
    #[inline(always)]
    pub const fn set_abortctrl(&mut self, n: usize, val: bool) {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Abort {
    #[inline(always)]
    fn default() -> Abort {
        Abort(0)
    }
}
impl core::fmt::Debug for Abort {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Abort")
            .field("abortctrl[0]", &self.abortctrl(0usize))
            .field("abortctrl[1]", &self.abortctrl(1usize))
            .field("abortctrl[2]", &self.abortctrl(2usize))
            .field("abortctrl[3]", &self.abortctrl(3usize))
            .field("abortctrl[4]", &self.abortctrl(4usize))
            .field("abortctrl[5]", &self.abortctrl(5usize))
            .field("abortctrl[6]", &self.abortctrl(6usize))
            .field("abortctrl[7]", &self.abortctrl(7usize))
            .field("abortctrl[8]", &self.abortctrl(8usize))
            .field("abortctrl[9]", &self.abortctrl(9usize))
            .field("abortctrl[10]", &self.abortctrl(10usize))
            .field("abortctrl[11]", &self.abortctrl(11usize))
            .field("abortctrl[12]", &self.abortctrl(12usize))
            .field("abortctrl[13]", &self.abortctrl(13usize))
            .field("abortctrl[14]", &self.abortctrl(14usize))
            .field("abortctrl[15]", &self.abortctrl(15usize))
            .field("abortctrl[16]", &self.abortctrl(16usize))
            .field("abortctrl[17]", &self.abortctrl(17usize))
            .field("abortctrl[18]", &self.abortctrl(18usize))
            .field("abortctrl[19]", &self.abortctrl(19usize))
            .field("abortctrl[20]", &self.abortctrl(20usize))
            .field("abortctrl[21]", &self.abortctrl(21usize))
            .field("abortctrl[22]", &self.abortctrl(22usize))
            .field("abortctrl[23]", &self.abortctrl(23usize))
            .field("abortctrl[24]", &self.abortctrl(24usize))
            .field("abortctrl[25]", &self.abortctrl(25usize))
            .field("abortctrl[26]", &self.abortctrl(26usize))
            .field("abortctrl[27]", &self.abortctrl(27usize))
            .field("abortctrl[28]", &self.abortctrl(28usize))
            .field("abortctrl[29]", &self.abortctrl(29usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Abort {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Abort {{ abortctrl[0]: {=bool:?}, abortctrl[1]: {=bool:?}, abortctrl[2]: {=bool:?}, abortctrl[3]: {=bool:?}, abortctrl[4]: {=bool:?}, abortctrl[5]: {=bool:?}, abortctrl[6]: {=bool:?}, abortctrl[7]: {=bool:?}, abortctrl[8]: {=bool:?}, abortctrl[9]: {=bool:?}, abortctrl[10]: {=bool:?}, abortctrl[11]: {=bool:?}, abortctrl[12]: {=bool:?}, abortctrl[13]: {=bool:?}, abortctrl[14]: {=bool:?}, abortctrl[15]: {=bool:?}, abortctrl[16]: {=bool:?}, abortctrl[17]: {=bool:?}, abortctrl[18]: {=bool:?}, abortctrl[19]: {=bool:?}, abortctrl[20]: {=bool:?}, abortctrl[21]: {=bool:?}, abortctrl[22]: {=bool:?}, abortctrl[23]: {=bool:?}, abortctrl[24]: {=bool:?}, abortctrl[25]: {=bool:?}, abortctrl[26]: {=bool:?}, abortctrl[27]: {=bool:?}, abortctrl[28]: {=bool:?}, abortctrl[29]: {=bool:?} }}" , self . abortctrl (0usize) , self . abortctrl (1usize) , self . abortctrl (2usize) , self . abortctrl (3usize) , self . abortctrl (4usize) , self . abortctrl (5usize) , self . abortctrl (6usize) , self . abortctrl (7usize) , self . abortctrl (8usize) , self . abortctrl (9usize) , self . abortctrl (10usize) , self . abortctrl (11usize) , self . abortctrl (12usize) , self . abortctrl (13usize) , self . abortctrl (14usize) , self . abortctrl (15usize) , self . abortctrl (16usize) , self . abortctrl (17usize) , self . abortctrl (18usize) , self . abortctrl (19usize) , self . abortctrl (20usize) , self . abortctrl (21usize) , self . abortctrl (22usize) , self . abortctrl (23usize) , self . abortctrl (24usize) , self . abortctrl (25usize) , self . abortctrl (26usize) , self . abortctrl (27usize) , self . abortctrl (28usize) , self . abortctrl (29usize))
    }
}
#[doc = "Channel active."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Active(pub u32);
impl Active {
    #[doc = "Channel n active."]
    #[must_use]
    #[inline(always)]
    pub const fn act(&self, n: usize) -> bool {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Channel n active."]
    #[inline(always)]
    pub const fn set_act(&mut self, n: usize, val: bool) {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Active {
    #[inline(always)]
    fn default() -> Active {
        Active(0)
    }
}
impl core::fmt::Debug for Active {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Active")
            .field("act[0]", &self.act(0usize))
            .field("act[1]", &self.act(1usize))
            .field("act[2]", &self.act(2usize))
            .field("act[3]", &self.act(3usize))
            .field("act[4]", &self.act(4usize))
            .field("act[5]", &self.act(5usize))
            .field("act[6]", &self.act(6usize))
            .field("act[7]", &self.act(7usize))
            .field("act[8]", &self.act(8usize))
            .field("act[9]", &self.act(9usize))
            .field("act[10]", &self.act(10usize))
            .field("act[11]", &self.act(11usize))
            .field("act[12]", &self.act(12usize))
            .field("act[13]", &self.act(13usize))
            .field("act[14]", &self.act(14usize))
            .field("act[15]", &self.act(15usize))
            .field("act[16]", &self.act(16usize))
            .field("act[17]", &self.act(17usize))
            .field("act[18]", &self.act(18usize))
            .field("act[19]", &self.act(19usize))
            .field("act[20]", &self.act(20usize))
            .field("act[21]", &self.act(21usize))
            .field("act[22]", &self.act(22usize))
            .field("act[23]", &self.act(23usize))
            .field("act[24]", &self.act(24usize))
            .field("act[25]", &self.act(25usize))
            .field("act[26]", &self.act(26usize))
            .field("act[27]", &self.act(27usize))
            .field("act[28]", &self.act(28usize))
            .field("act[29]", &self.act(29usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Active {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Active {{ act[0]: {=bool:?}, act[1]: {=bool:?}, act[2]: {=bool:?}, act[3]: {=bool:?}, act[4]: {=bool:?}, act[5]: {=bool:?}, act[6]: {=bool:?}, act[7]: {=bool:?}, act[8]: {=bool:?}, act[9]: {=bool:?}, act[10]: {=bool:?}, act[11]: {=bool:?}, act[12]: {=bool:?}, act[13]: {=bool:?}, act[14]: {=bool:?}, act[15]: {=bool:?}, act[16]: {=bool:?}, act[17]: {=bool:?}, act[18]: {=bool:?}, act[19]: {=bool:?}, act[20]: {=bool:?}, act[21]: {=bool:?}, act[22]: {=bool:?}, act[23]: {=bool:?}, act[24]: {=bool:?}, act[25]: {=bool:?}, act[26]: {=bool:?}, act[27]: {=bool:?}, act[28]: {=bool:?}, act[29]: {=bool:?} }}" , self . act (0usize) , self . act (1usize) , self . act (2usize) , self . act (3usize) , self . act (4usize) , self . act (5usize) , self . act (6usize) , self . act (7usize) , self . act (8usize) , self . act (9usize) , self . act (10usize) , self . act (11usize) , self . act (12usize) , self . act (13usize) , self . act (14usize) , self . act (15usize) , self . act (16usize) , self . act (17usize) , self . act (18usize) , self . act (19usize) , self . act (20usize) , self . act (21usize) , self . act (22usize) , self . act (23usize) , self . act (24usize) , self . act (25usize) , self . act (26usize) , self . act (27usize) , self . act (28usize) , self . act (29usize))
    }
}
#[doc = "Channel busy."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Busy(pub u32);
impl Busy {
    #[doc = "Channel n busy."]
    #[must_use]
    #[inline(always)]
    pub const fn bsy(&self, n: usize) -> bool {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Channel n busy."]
    #[inline(always)]
    pub const fn set_bsy(&mut self, n: usize, val: bool) {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Busy {
    #[inline(always)]
    fn default() -> Busy {
        Busy(0)
    }
}
impl core::fmt::Debug for Busy {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Busy")
            .field("bsy[0]", &self.bsy(0usize))
            .field("bsy[1]", &self.bsy(1usize))
            .field("bsy[2]", &self.bsy(2usize))
            .field("bsy[3]", &self.bsy(3usize))
            .field("bsy[4]", &self.bsy(4usize))
            .field("bsy[5]", &self.bsy(5usize))
            .field("bsy[6]", &self.bsy(6usize))
            .field("bsy[7]", &self.bsy(7usize))
            .field("bsy[8]", &self.bsy(8usize))
            .field("bsy[9]", &self.bsy(9usize))
            .field("bsy[10]", &self.bsy(10usize))
            .field("bsy[11]", &self.bsy(11usize))
            .field("bsy[12]", &self.bsy(12usize))
            .field("bsy[13]", &self.bsy(13usize))
            .field("bsy[14]", &self.bsy(14usize))
            .field("bsy[15]", &self.bsy(15usize))
            .field("bsy[16]", &self.bsy(16usize))
            .field("bsy[17]", &self.bsy(17usize))
            .field("bsy[18]", &self.bsy(18usize))
            .field("bsy[19]", &self.bsy(19usize))
            .field("bsy[20]", &self.bsy(20usize))
            .field("bsy[21]", &self.bsy(21usize))
            .field("bsy[22]", &self.bsy(22usize))
            .field("bsy[23]", &self.bsy(23usize))
            .field("bsy[24]", &self.bsy(24usize))
            .field("bsy[25]", &self.bsy(25usize))
            .field("bsy[26]", &self.bsy(26usize))
            .field("bsy[27]", &self.bsy(27usize))
            .field("bsy[28]", &self.bsy(28usize))
            .field("bsy[29]", &self.bsy(29usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Busy {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Busy {{ bsy[0]: {=bool:?}, bsy[1]: {=bool:?}, bsy[2]: {=bool:?}, bsy[3]: {=bool:?}, bsy[4]: {=bool:?}, bsy[5]: {=bool:?}, bsy[6]: {=bool:?}, bsy[7]: {=bool:?}, bsy[8]: {=bool:?}, bsy[9]: {=bool:?}, bsy[10]: {=bool:?}, bsy[11]: {=bool:?}, bsy[12]: {=bool:?}, bsy[13]: {=bool:?}, bsy[14]: {=bool:?}, bsy[15]: {=bool:?}, bsy[16]: {=bool:?}, bsy[17]: {=bool:?}, bsy[18]: {=bool:?}, bsy[19]: {=bool:?}, bsy[20]: {=bool:?}, bsy[21]: {=bool:?}, bsy[22]: {=bool:?}, bsy[23]: {=bool:?}, bsy[24]: {=bool:?}, bsy[25]: {=bool:?}, bsy[26]: {=bool:?}, bsy[27]: {=bool:?}, bsy[28]: {=bool:?}, bsy[29]: {=bool:?} }}" , self . bsy (0usize) , self . bsy (1usize) , self . bsy (2usize) , self . bsy (3usize) , self . bsy (4usize) , self . bsy (5usize) , self . bsy (6usize) , self . bsy (7usize) , self . bsy (8usize) , self . bsy (9usize) , self . bsy (10usize) , self . bsy (11usize) , self . bsy (12usize) , self . bsy (13usize) , self . bsy (14usize) , self . bsy (15usize) , self . bsy (16usize) , self . bsy (17usize) , self . bsy (18usize) , self . bsy (19usize) , self . bsy (20usize) , self . bsy (21usize) , self . bsy (22usize) , self . bsy (23usize) , self . bsy (24usize) , self . bsy (25usize) , self . bsy (26usize) , self . bsy (27usize) , self . bsy (28usize) , self . bsy (29usize))
    }
}
#[doc = "Channel configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cfg(pub u32);
impl Cfg {
    #[doc = "Pace transfers by the channel's peripheral DMA request. false: transfers run at full speed once triggered (memory to memory)."]
    #[must_use]
    #[inline(always)]
    pub const fn periphreqen(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Pace transfers by the channel's peripheral DMA request. false: transfers run at full speed once triggered (memory to memory)."]
    #[inline(always)]
    pub const fn set_periphreqen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Use the hardware trigger (inputmux.dma_itrig_inmux(n))."]
    #[must_use]
    #[inline(always)]
    pub const fn hwtrigen(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Use the hardware trigger (inputmux.dma_itrig_inmux(n))."]
    #[inline(always)]
    pub const fn set_hwtrigen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Hardware trigger polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn trigpol(&self) -> super::vals::Trigpol {
        let val = (self.0 >> 4usize) & 0x01;
        super::vals::Trigpol::from_bits(val as u8)
    }
    #[doc = "Hardware trigger polarity."]
    #[inline(always)]
    pub const fn set_trigpol(&mut self, val: super::vals::Trigpol) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val.to_bits() as u32) & 0x01) << 4usize);
    }
    #[doc = "Hardware trigger type. With Level and trigburst = false, use hardware triggers only (no swtrig/settrig)."]
    #[must_use]
    #[inline(always)]
    pub const fn trigtype(&self) -> super::vals::Trigtype {
        let val = (self.0 >> 5usize) & 0x01;
        super::vals::Trigtype::from_bits(val as u8)
    }
    #[doc = "Hardware trigger type. With Level and trigburst = false, use hardware triggers only (no swtrig/settrig)."]
    #[inline(always)]
    pub const fn set_trigtype(&mut self, val: super::vals::Trigtype) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val.to_bits() as u32) & 0x01) << 5usize);
    }
    #[doc = "A hardware trigger starts a burst of 2^burstpower transfers (edge), or transfers continue while the trigger is asserted (level). false: one transfer per trigger."]
    #[must_use]
    #[inline(always)]
    pub const fn trigburst(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "A hardware trigger starts a burst of 2^burstpower transfers (edge), or transfers continue while the trigger is asserted (level). false: one transfer per trigger."]
    #[inline(always)]
    pub const fn set_trigburst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Burst size 2^burstpower (0..=10, 1 to 1024 transfers): transfers per trigger with trigburst, and the address wrap size with srcburstwrap/dstburstwrap. The transfer count (xfercount + 1) must be a multiple of the burst size."]
    #[must_use]
    #[inline(always)]
    pub const fn burstpower(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x0f;
        val as u8
    }
    #[doc = "Burst size 2^burstpower (0..=10, 1 to 1024 transfers): transfers per trigger with trigburst, and the address wrap size with srcburstwrap/dstburstwrap. The transfer count (xfercount + 1) must be a multiple of the burst size."]
    #[inline(always)]
    pub const fn set_burstpower(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
    }
    #[doc = "Source burst wrap: each burst reads the same source address range."]
    #[must_use]
    #[inline(always)]
    pub const fn srcburstwrap(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Source burst wrap: each burst reads the same source address range."]
    #[inline(always)]
    pub const fn set_srcburstwrap(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Destination burst wrap: each burst writes the same destination address range."]
    #[must_use]
    #[inline(always)]
    pub const fn dstburstwrap(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Destination burst wrap: each burst writes the same destination address range."]
    #[inline(always)]
    pub const fn set_dstburstwrap(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Priority among pending channels: 0 = highest, 7 = lowest."]
    #[must_use]
    #[inline(always)]
    pub const fn chpriority(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x07;
        val as u8
    }
    #[doc = "Priority among pending channels: 0 = highest, 7 = lowest."]
    #[inline(always)]
    pub const fn set_chpriority(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 16usize)) | (((val as u32) & 0x07) << 16usize);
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
            .field("periphreqen", &self.periphreqen())
            .field("hwtrigen", &self.hwtrigen())
            .field("trigpol", &self.trigpol())
            .field("trigtype", &self.trigtype())
            .field("trigburst", &self.trigburst())
            .field("burstpower", &self.burstpower())
            .field("srcburstwrap", &self.srcburstwrap())
            .field("dstburstwrap", &self.dstburstwrap())
            .field("chpriority", &self.chpriority())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cfg {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Cfg {{ periphreqen: {=bool:?}, hwtrigen: {=bool:?}, trigpol: {:?}, trigtype: {:?}, trigburst: {=bool:?}, burstpower: {=u8:?}, srcburstwrap: {=bool:?}, dstburstwrap: {=bool:?}, chpriority: {=u8:?} }}" , self . periphreqen () , self . hwtrigen () , self . trigpol () , self . trigtype () , self . trigburst () , self . burstpower () , self . srcburstwrap () , self . dstburstwrap () , self . chpriority ())
    }
}
#[doc = "Channel control and status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctlstat(pub u32);
impl Ctlstat {
    #[doc = "A setvalid is pending for this channel (consumed when the controller reaches a descriptor with cfgvalid = 0)."]
    #[must_use]
    #[inline(always)]
    pub const fn validpending(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "A setvalid is pending for this channel (consumed when the controller reaches a descriptor with cfgvalid = 0)."]
    #[inline(always)]
    pub const fn set_validpending(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "The channel's trigger is set: transfers will be carried out. Cleared at the end of the transfer, or on reload when clrtrig = 1."]
    #[must_use]
    #[inline(always)]
    pub const fn trig(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "The channel's trigger is set: transfers will be carried out. Cleared at the end of the transfer, or on reload when clrtrig = 1."]
    #[inline(always)]
    pub const fn set_trig(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Ctlstat {
    #[inline(always)]
    fn default() -> Ctlstat {
        Ctlstat(0)
    }
}
impl core::fmt::Debug for Ctlstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ctlstat")
            .field("validpending", &self.validpending())
            .field("trig", &self.trig())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctlstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctlstat {{ validpending: {=bool:?}, trig: {=bool:?} }}",
            self.validpending(),
            self.trig()
        )
    }
}
#[doc = "DMA control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "DMA controller master enable."]
    #[must_use]
    #[inline(always)]
    pub const fn enable(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "DMA controller master enable."]
    #[inline(always)]
    pub const fn set_enable(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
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
            .field("enable", &self.enable())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ctrl {{ enable: {=bool:?} }}", self.enable())
    }
}
#[doc = "Channel enable."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Enable(pub u32);
impl Enable {
    #[doc = "Channel n enabled (enableset), or write 1 to disable it (enableclr)."]
    #[must_use]
    #[inline(always)]
    pub const fn ena(&self, n: usize) -> bool {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Channel n enabled (enableset), or write 1 to disable it (enableclr)."]
    #[inline(always)]
    pub const fn set_ena(&mut self, n: usize, val: bool) {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Enable {
    #[inline(always)]
    fn default() -> Enable {
        Enable(0)
    }
}
impl core::fmt::Debug for Enable {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Enable")
            .field("ena[0]", &self.ena(0usize))
            .field("ena[1]", &self.ena(1usize))
            .field("ena[2]", &self.ena(2usize))
            .field("ena[3]", &self.ena(3usize))
            .field("ena[4]", &self.ena(4usize))
            .field("ena[5]", &self.ena(5usize))
            .field("ena[6]", &self.ena(6usize))
            .field("ena[7]", &self.ena(7usize))
            .field("ena[8]", &self.ena(8usize))
            .field("ena[9]", &self.ena(9usize))
            .field("ena[10]", &self.ena(10usize))
            .field("ena[11]", &self.ena(11usize))
            .field("ena[12]", &self.ena(12usize))
            .field("ena[13]", &self.ena(13usize))
            .field("ena[14]", &self.ena(14usize))
            .field("ena[15]", &self.ena(15usize))
            .field("ena[16]", &self.ena(16usize))
            .field("ena[17]", &self.ena(17usize))
            .field("ena[18]", &self.ena(18usize))
            .field("ena[19]", &self.ena(19usize))
            .field("ena[20]", &self.ena(20usize))
            .field("ena[21]", &self.ena(21usize))
            .field("ena[22]", &self.ena(22usize))
            .field("ena[23]", &self.ena(23usize))
            .field("ena[24]", &self.ena(24usize))
            .field("ena[25]", &self.ena(25usize))
            .field("ena[26]", &self.ena(26usize))
            .field("ena[27]", &self.ena(27usize))
            .field("ena[28]", &self.ena(28usize))
            .field("ena[29]", &self.ena(29usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Enable {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Enable {{ ena[0]: {=bool:?}, ena[1]: {=bool:?}, ena[2]: {=bool:?}, ena[3]: {=bool:?}, ena[4]: {=bool:?}, ena[5]: {=bool:?}, ena[6]: {=bool:?}, ena[7]: {=bool:?}, ena[8]: {=bool:?}, ena[9]: {=bool:?}, ena[10]: {=bool:?}, ena[11]: {=bool:?}, ena[12]: {=bool:?}, ena[13]: {=bool:?}, ena[14]: {=bool:?}, ena[15]: {=bool:?}, ena[16]: {=bool:?}, ena[17]: {=bool:?}, ena[18]: {=bool:?}, ena[19]: {=bool:?}, ena[20]: {=bool:?}, ena[21]: {=bool:?}, ena[22]: {=bool:?}, ena[23]: {=bool:?}, ena[24]: {=bool:?}, ena[25]: {=bool:?}, ena[26]: {=bool:?}, ena[27]: {=bool:?}, ena[28]: {=bool:?}, ena[29]: {=bool:?} }}" , self . ena (0usize) , self . ena (1usize) , self . ena (2usize) , self . ena (3usize) , self . ena (4usize) , self . ena (5usize) , self . ena (6usize) , self . ena (7usize) , self . ena (8usize) , self . ena (9usize) , self . ena (10usize) , self . ena (11usize) , self . ena (12usize) , self . ena (13usize) , self . ena (14usize) , self . ena (15usize) , self . ena (16usize) , self . ena (17usize) , self . ena (18usize) , self . ena (19usize) , self . ena (20usize) , self . ena (21usize) , self . ena (22usize) , self . ena (23usize) , self . ena (24usize) , self . ena (25usize) , self . ena (26usize) , self . ena (27usize) , self . ena (28usize) , self . ena (29usize))
    }
}
#[doc = "Error interrupt flags."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Errint(pub u32);
impl Errint {
    #[doc = "Error interrupt of channel n pending. Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn err(&self, n: usize) -> bool {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Error interrupt of channel n pending. Write 1 to clear."]
    #[inline(always)]
    pub const fn set_err(&mut self, n: usize, val: bool) {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Errint {
    #[inline(always)]
    fn default() -> Errint {
        Errint(0)
    }
}
impl core::fmt::Debug for Errint {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Errint")
            .field("err[0]", &self.err(0usize))
            .field("err[1]", &self.err(1usize))
            .field("err[2]", &self.err(2usize))
            .field("err[3]", &self.err(3usize))
            .field("err[4]", &self.err(4usize))
            .field("err[5]", &self.err(5usize))
            .field("err[6]", &self.err(6usize))
            .field("err[7]", &self.err(7usize))
            .field("err[8]", &self.err(8usize))
            .field("err[9]", &self.err(9usize))
            .field("err[10]", &self.err(10usize))
            .field("err[11]", &self.err(11usize))
            .field("err[12]", &self.err(12usize))
            .field("err[13]", &self.err(13usize))
            .field("err[14]", &self.err(14usize))
            .field("err[15]", &self.err(15usize))
            .field("err[16]", &self.err(16usize))
            .field("err[17]", &self.err(17usize))
            .field("err[18]", &self.err(18usize))
            .field("err[19]", &self.err(19usize))
            .field("err[20]", &self.err(20usize))
            .field("err[21]", &self.err(21usize))
            .field("err[22]", &self.err(22usize))
            .field("err[23]", &self.err(23usize))
            .field("err[24]", &self.err(24usize))
            .field("err[25]", &self.err(25usize))
            .field("err[26]", &self.err(26usize))
            .field("err[27]", &self.err(27usize))
            .field("err[28]", &self.err(28usize))
            .field("err[29]", &self.err(29usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Errint {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Errint {{ err[0]: {=bool:?}, err[1]: {=bool:?}, err[2]: {=bool:?}, err[3]: {=bool:?}, err[4]: {=bool:?}, err[5]: {=bool:?}, err[6]: {=bool:?}, err[7]: {=bool:?}, err[8]: {=bool:?}, err[9]: {=bool:?}, err[10]: {=bool:?}, err[11]: {=bool:?}, err[12]: {=bool:?}, err[13]: {=bool:?}, err[14]: {=bool:?}, err[15]: {=bool:?}, err[16]: {=bool:?}, err[17]: {=bool:?}, err[18]: {=bool:?}, err[19]: {=bool:?}, err[20]: {=bool:?}, err[21]: {=bool:?}, err[22]: {=bool:?}, err[23]: {=bool:?}, err[24]: {=bool:?}, err[25]: {=bool:?}, err[26]: {=bool:?}, err[27]: {=bool:?}, err[28]: {=bool:?}, err[29]: {=bool:?} }}" , self . err (0usize) , self . err (1usize) , self . err (2usize) , self . err (3usize) , self . err (4usize) , self . err (5usize) , self . err (6usize) , self . err (7usize) , self . err (8usize) , self . err (9usize) , self . err (10usize) , self . err (11usize) , self . err (12usize) , self . err (13usize) , self . err (14usize) , self . err (15usize) , self . err (16usize) , self . err (17usize) , self . err (18usize) , self . err (19usize) , self . err (20usize) , self . err (21usize) , self . err (22usize) , self . err (23usize) , self . err (24usize) , self . err (25usize) , self . err (26usize) , self . err (27usize) , self . err (28usize) , self . err (29usize))
    }
}
#[doc = "Interrupt A flags."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Inta(pub u32);
impl Inta {
    #[doc = "Interrupt A of channel n pending. Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn ia(&self, n: usize) -> bool {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Interrupt A of channel n pending. Write 1 to clear."]
    #[inline(always)]
    pub const fn set_ia(&mut self, n: usize, val: bool) {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Inta {
    #[inline(always)]
    fn default() -> Inta {
        Inta(0)
    }
}
impl core::fmt::Debug for Inta {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Inta")
            .field("ia[0]", &self.ia(0usize))
            .field("ia[1]", &self.ia(1usize))
            .field("ia[2]", &self.ia(2usize))
            .field("ia[3]", &self.ia(3usize))
            .field("ia[4]", &self.ia(4usize))
            .field("ia[5]", &self.ia(5usize))
            .field("ia[6]", &self.ia(6usize))
            .field("ia[7]", &self.ia(7usize))
            .field("ia[8]", &self.ia(8usize))
            .field("ia[9]", &self.ia(9usize))
            .field("ia[10]", &self.ia(10usize))
            .field("ia[11]", &self.ia(11usize))
            .field("ia[12]", &self.ia(12usize))
            .field("ia[13]", &self.ia(13usize))
            .field("ia[14]", &self.ia(14usize))
            .field("ia[15]", &self.ia(15usize))
            .field("ia[16]", &self.ia(16usize))
            .field("ia[17]", &self.ia(17usize))
            .field("ia[18]", &self.ia(18usize))
            .field("ia[19]", &self.ia(19usize))
            .field("ia[20]", &self.ia(20usize))
            .field("ia[21]", &self.ia(21usize))
            .field("ia[22]", &self.ia(22usize))
            .field("ia[23]", &self.ia(23usize))
            .field("ia[24]", &self.ia(24usize))
            .field("ia[25]", &self.ia(25usize))
            .field("ia[26]", &self.ia(26usize))
            .field("ia[27]", &self.ia(27usize))
            .field("ia[28]", &self.ia(28usize))
            .field("ia[29]", &self.ia(29usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Inta {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Inta {{ ia[0]: {=bool:?}, ia[1]: {=bool:?}, ia[2]: {=bool:?}, ia[3]: {=bool:?}, ia[4]: {=bool:?}, ia[5]: {=bool:?}, ia[6]: {=bool:?}, ia[7]: {=bool:?}, ia[8]: {=bool:?}, ia[9]: {=bool:?}, ia[10]: {=bool:?}, ia[11]: {=bool:?}, ia[12]: {=bool:?}, ia[13]: {=bool:?}, ia[14]: {=bool:?}, ia[15]: {=bool:?}, ia[16]: {=bool:?}, ia[17]: {=bool:?}, ia[18]: {=bool:?}, ia[19]: {=bool:?}, ia[20]: {=bool:?}, ia[21]: {=bool:?}, ia[22]: {=bool:?}, ia[23]: {=bool:?}, ia[24]: {=bool:?}, ia[25]: {=bool:?}, ia[26]: {=bool:?}, ia[27]: {=bool:?}, ia[28]: {=bool:?}, ia[29]: {=bool:?} }}" , self . ia (0usize) , self . ia (1usize) , self . ia (2usize) , self . ia (3usize) , self . ia (4usize) , self . ia (5usize) , self . ia (6usize) , self . ia (7usize) , self . ia (8usize) , self . ia (9usize) , self . ia (10usize) , self . ia (11usize) , self . ia (12usize) , self . ia (13usize) , self . ia (14usize) , self . ia (15usize) , self . ia (16usize) , self . ia (17usize) , self . ia (18usize) , self . ia (19usize) , self . ia (20usize) , self . ia (21usize) , self . ia (22usize) , self . ia (23usize) , self . ia (24usize) , self . ia (25usize) , self . ia (26usize) , self . ia (27usize) , self . ia (28usize) , self . ia (29usize))
    }
}
#[doc = "Interrupt B flags."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intb(pub u32);
impl Intb {
    #[doc = "Interrupt B of channel n pending. Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn ib(&self, n: usize) -> bool {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Interrupt B of channel n pending. Write 1 to clear."]
    #[inline(always)]
    pub const fn set_ib(&mut self, n: usize, val: bool) {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Intb {
    #[inline(always)]
    fn default() -> Intb {
        Intb(0)
    }
}
impl core::fmt::Debug for Intb {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Intb")
            .field("ib[0]", &self.ib(0usize))
            .field("ib[1]", &self.ib(1usize))
            .field("ib[2]", &self.ib(2usize))
            .field("ib[3]", &self.ib(3usize))
            .field("ib[4]", &self.ib(4usize))
            .field("ib[5]", &self.ib(5usize))
            .field("ib[6]", &self.ib(6usize))
            .field("ib[7]", &self.ib(7usize))
            .field("ib[8]", &self.ib(8usize))
            .field("ib[9]", &self.ib(9usize))
            .field("ib[10]", &self.ib(10usize))
            .field("ib[11]", &self.ib(11usize))
            .field("ib[12]", &self.ib(12usize))
            .field("ib[13]", &self.ib(13usize))
            .field("ib[14]", &self.ib(14usize))
            .field("ib[15]", &self.ib(15usize))
            .field("ib[16]", &self.ib(16usize))
            .field("ib[17]", &self.ib(17usize))
            .field("ib[18]", &self.ib(18usize))
            .field("ib[19]", &self.ib(19usize))
            .field("ib[20]", &self.ib(20usize))
            .field("ib[21]", &self.ib(21usize))
            .field("ib[22]", &self.ib(22usize))
            .field("ib[23]", &self.ib(23usize))
            .field("ib[24]", &self.ib(24usize))
            .field("ib[25]", &self.ib(25usize))
            .field("ib[26]", &self.ib(26usize))
            .field("ib[27]", &self.ib(27usize))
            .field("ib[28]", &self.ib(28usize))
            .field("ib[29]", &self.ib(29usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Intb {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Intb {{ ib[0]: {=bool:?}, ib[1]: {=bool:?}, ib[2]: {=bool:?}, ib[3]: {=bool:?}, ib[4]: {=bool:?}, ib[5]: {=bool:?}, ib[6]: {=bool:?}, ib[7]: {=bool:?}, ib[8]: {=bool:?}, ib[9]: {=bool:?}, ib[10]: {=bool:?}, ib[11]: {=bool:?}, ib[12]: {=bool:?}, ib[13]: {=bool:?}, ib[14]: {=bool:?}, ib[15]: {=bool:?}, ib[16]: {=bool:?}, ib[17]: {=bool:?}, ib[18]: {=bool:?}, ib[19]: {=bool:?}, ib[20]: {=bool:?}, ib[21]: {=bool:?}, ib[22]: {=bool:?}, ib[23]: {=bool:?}, ib[24]: {=bool:?}, ib[25]: {=bool:?}, ib[26]: {=bool:?}, ib[27]: {=bool:?}, ib[28]: {=bool:?}, ib[29]: {=bool:?} }}" , self . ib (0usize) , self . ib (1usize) , self . ib (2usize) , self . ib (3usize) , self . ib (4usize) , self . ib (5usize) , self . ib (6usize) , self . ib (7usize) , self . ib (8usize) , self . ib (9usize) , self . ib (10usize) , self . ib (11usize) , self . ib (12usize) , self . ib (13usize) , self . ib (14usize) , self . ib (15usize) , self . ib (16usize) , self . ib (17usize) , self . ib (18usize) , self . ib (19usize) , self . ib (20usize) , self . ib (21usize) , self . ib (22usize) , self . ib (23usize) , self . ib (24usize) , self . ib (25usize) , self . ib (26usize) , self . ib (27usize) , self . ib (28usize) , self . ib (29usize))
    }
}
#[doc = "Interrupt enable."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Inten(pub u32);
impl Inten {
    #[doc = "Interrupts of channel n enabled (intenset), or write 1 to disable them (intenclr)."]
    #[must_use]
    #[inline(always)]
    pub const fn inten(&self, n: usize) -> bool {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Interrupts of channel n enabled (intenset), or write 1 to disable them (intenclr)."]
    #[inline(always)]
    pub const fn set_inten(&mut self, n: usize, val: bool) {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Inten {
    #[inline(always)]
    fn default() -> Inten {
        Inten(0)
    }
}
impl core::fmt::Debug for Inten {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Inten")
            .field("inten[0]", &self.inten(0usize))
            .field("inten[1]", &self.inten(1usize))
            .field("inten[2]", &self.inten(2usize))
            .field("inten[3]", &self.inten(3usize))
            .field("inten[4]", &self.inten(4usize))
            .field("inten[5]", &self.inten(5usize))
            .field("inten[6]", &self.inten(6usize))
            .field("inten[7]", &self.inten(7usize))
            .field("inten[8]", &self.inten(8usize))
            .field("inten[9]", &self.inten(9usize))
            .field("inten[10]", &self.inten(10usize))
            .field("inten[11]", &self.inten(11usize))
            .field("inten[12]", &self.inten(12usize))
            .field("inten[13]", &self.inten(13usize))
            .field("inten[14]", &self.inten(14usize))
            .field("inten[15]", &self.inten(15usize))
            .field("inten[16]", &self.inten(16usize))
            .field("inten[17]", &self.inten(17usize))
            .field("inten[18]", &self.inten(18usize))
            .field("inten[19]", &self.inten(19usize))
            .field("inten[20]", &self.inten(20usize))
            .field("inten[21]", &self.inten(21usize))
            .field("inten[22]", &self.inten(22usize))
            .field("inten[23]", &self.inten(23usize))
            .field("inten[24]", &self.inten(24usize))
            .field("inten[25]", &self.inten(25usize))
            .field("inten[26]", &self.inten(26usize))
            .field("inten[27]", &self.inten(27usize))
            .field("inten[28]", &self.inten(28usize))
            .field("inten[29]", &self.inten(29usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Inten {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Inten {{ inten[0]: {=bool:?}, inten[1]: {=bool:?}, inten[2]: {=bool:?}, inten[3]: {=bool:?}, inten[4]: {=bool:?}, inten[5]: {=bool:?}, inten[6]: {=bool:?}, inten[7]: {=bool:?}, inten[8]: {=bool:?}, inten[9]: {=bool:?}, inten[10]: {=bool:?}, inten[11]: {=bool:?}, inten[12]: {=bool:?}, inten[13]: {=bool:?}, inten[14]: {=bool:?}, inten[15]: {=bool:?}, inten[16]: {=bool:?}, inten[17]: {=bool:?}, inten[18]: {=bool:?}, inten[19]: {=bool:?}, inten[20]: {=bool:?}, inten[21]: {=bool:?}, inten[22]: {=bool:?}, inten[23]: {=bool:?}, inten[24]: {=bool:?}, inten[25]: {=bool:?}, inten[26]: {=bool:?}, inten[27]: {=bool:?}, inten[28]: {=bool:?}, inten[29]: {=bool:?} }}" , self . inten (0usize) , self . inten (1usize) , self . inten (2usize) , self . inten (3usize) , self . inten (4usize) , self . inten (5usize) , self . inten (6usize) , self . inten (7usize) , self . inten (8usize) , self . inten (9usize) , self . inten (10usize) , self . inten (11usize) , self . inten (12usize) , self . inten (13usize) , self . inten (14usize) , self . inten (15usize) , self . inten (16usize) , self . inten (17usize) , self . inten (18usize) , self . inten (19usize) , self . inten (20usize) , self . inten (21usize) , self . inten (22usize) , self . inten (23usize) , self . inten (24usize) , self . inten (25usize) , self . inten (26usize) , self . inten (27usize) , self . inten (28usize) , self . inten (29usize))
    }
}
#[doc = "Interrupt status summary."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intstat(pub u32);
impl Intstat {
    #[doc = "An enabled interrupt (A or B) is pending on some channel."]
    #[must_use]
    #[inline(always)]
    pub const fn activeint(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "An enabled interrupt (A or B) is pending on some channel."]
    #[inline(always)]
    pub const fn set_activeint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "An error interrupt is pending on some channel."]
    #[must_use]
    #[inline(always)]
    pub const fn activeerrint(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "An error interrupt is pending on some channel."]
    #[inline(always)]
    pub const fn set_activeerrint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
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
            .field("activeint", &self.activeint())
            .field("activeerrint", &self.activeerrint())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Intstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Intstat {{ activeint: {=bool:?}, activeerrint: {=bool:?} }}",
            self.activeint(),
            self.activeerrint()
        )
    }
}
#[doc = "Set trigger."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Settrig(pub u32);
impl Settrig {
    #[doc = "Write 1 to set the trigger of channel n."]
    #[must_use]
    #[inline(always)]
    pub const fn trig(&self, n: usize) -> bool {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Write 1 to set the trigger of channel n."]
    #[inline(always)]
    pub const fn set_trig(&mut self, n: usize, val: bool) {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Settrig {
    #[inline(always)]
    fn default() -> Settrig {
        Settrig(0)
    }
}
impl core::fmt::Debug for Settrig {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Settrig")
            .field("trig[0]", &self.trig(0usize))
            .field("trig[1]", &self.trig(1usize))
            .field("trig[2]", &self.trig(2usize))
            .field("trig[3]", &self.trig(3usize))
            .field("trig[4]", &self.trig(4usize))
            .field("trig[5]", &self.trig(5usize))
            .field("trig[6]", &self.trig(6usize))
            .field("trig[7]", &self.trig(7usize))
            .field("trig[8]", &self.trig(8usize))
            .field("trig[9]", &self.trig(9usize))
            .field("trig[10]", &self.trig(10usize))
            .field("trig[11]", &self.trig(11usize))
            .field("trig[12]", &self.trig(12usize))
            .field("trig[13]", &self.trig(13usize))
            .field("trig[14]", &self.trig(14usize))
            .field("trig[15]", &self.trig(15usize))
            .field("trig[16]", &self.trig(16usize))
            .field("trig[17]", &self.trig(17usize))
            .field("trig[18]", &self.trig(18usize))
            .field("trig[19]", &self.trig(19usize))
            .field("trig[20]", &self.trig(20usize))
            .field("trig[21]", &self.trig(21usize))
            .field("trig[22]", &self.trig(22usize))
            .field("trig[23]", &self.trig(23usize))
            .field("trig[24]", &self.trig(24usize))
            .field("trig[25]", &self.trig(25usize))
            .field("trig[26]", &self.trig(26usize))
            .field("trig[27]", &self.trig(27usize))
            .field("trig[28]", &self.trig(28usize))
            .field("trig[29]", &self.trig(29usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Settrig {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Settrig {{ trig[0]: {=bool:?}, trig[1]: {=bool:?}, trig[2]: {=bool:?}, trig[3]: {=bool:?}, trig[4]: {=bool:?}, trig[5]: {=bool:?}, trig[6]: {=bool:?}, trig[7]: {=bool:?}, trig[8]: {=bool:?}, trig[9]: {=bool:?}, trig[10]: {=bool:?}, trig[11]: {=bool:?}, trig[12]: {=bool:?}, trig[13]: {=bool:?}, trig[14]: {=bool:?}, trig[15]: {=bool:?}, trig[16]: {=bool:?}, trig[17]: {=bool:?}, trig[18]: {=bool:?}, trig[19]: {=bool:?}, trig[20]: {=bool:?}, trig[21]: {=bool:?}, trig[22]: {=bool:?}, trig[23]: {=bool:?}, trig[24]: {=bool:?}, trig[25]: {=bool:?}, trig[26]: {=bool:?}, trig[27]: {=bool:?}, trig[28]: {=bool:?}, trig[29]: {=bool:?} }}" , self . trig (0usize) , self . trig (1usize) , self . trig (2usize) , self . trig (3usize) , self . trig (4usize) , self . trig (5usize) , self . trig (6usize) , self . trig (7usize) , self . trig (8usize) , self . trig (9usize) , self . trig (10usize) , self . trig (11usize) , self . trig (12usize) , self . trig (13usize) , self . trig (14usize) , self . trig (15usize) , self . trig (16usize) , self . trig (17usize) , self . trig (18usize) , self . trig (19usize) , self . trig (20usize) , self . trig (21usize) , self . trig (22usize) , self . trig (23usize) , self . trig (24usize) , self . trig (25usize) , self . trig (26usize) , self . trig (27usize) , self . trig (28usize) , self . trig (29usize))
    }
}
#[doc = "Set valid."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Setvalid(pub u32);
impl Setvalid {
    #[doc = "Write 1 to validate the current descriptor of channel n."]
    #[must_use]
    #[inline(always)]
    pub const fn sv(&self, n: usize) -> bool {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Write 1 to validate the current descriptor of channel n."]
    #[inline(always)]
    pub const fn set_sv(&mut self, n: usize, val: bool) {
        assert!(n < 30usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Setvalid {
    #[inline(always)]
    fn default() -> Setvalid {
        Setvalid(0)
    }
}
impl core::fmt::Debug for Setvalid {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Setvalid")
            .field("sv[0]", &self.sv(0usize))
            .field("sv[1]", &self.sv(1usize))
            .field("sv[2]", &self.sv(2usize))
            .field("sv[3]", &self.sv(3usize))
            .field("sv[4]", &self.sv(4usize))
            .field("sv[5]", &self.sv(5usize))
            .field("sv[6]", &self.sv(6usize))
            .field("sv[7]", &self.sv(7usize))
            .field("sv[8]", &self.sv(8usize))
            .field("sv[9]", &self.sv(9usize))
            .field("sv[10]", &self.sv(10usize))
            .field("sv[11]", &self.sv(11usize))
            .field("sv[12]", &self.sv(12usize))
            .field("sv[13]", &self.sv(13usize))
            .field("sv[14]", &self.sv(14usize))
            .field("sv[15]", &self.sv(15usize))
            .field("sv[16]", &self.sv(16usize))
            .field("sv[17]", &self.sv(17usize))
            .field("sv[18]", &self.sv(18usize))
            .field("sv[19]", &self.sv(19usize))
            .field("sv[20]", &self.sv(20usize))
            .field("sv[21]", &self.sv(21usize))
            .field("sv[22]", &self.sv(22usize))
            .field("sv[23]", &self.sv(23usize))
            .field("sv[24]", &self.sv(24usize))
            .field("sv[25]", &self.sv(25usize))
            .field("sv[26]", &self.sv(26usize))
            .field("sv[27]", &self.sv(27usize))
            .field("sv[28]", &self.sv(28usize))
            .field("sv[29]", &self.sv(29usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Setvalid {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Setvalid {{ sv[0]: {=bool:?}, sv[1]: {=bool:?}, sv[2]: {=bool:?}, sv[3]: {=bool:?}, sv[4]: {=bool:?}, sv[5]: {=bool:?}, sv[6]: {=bool:?}, sv[7]: {=bool:?}, sv[8]: {=bool:?}, sv[9]: {=bool:?}, sv[10]: {=bool:?}, sv[11]: {=bool:?}, sv[12]: {=bool:?}, sv[13]: {=bool:?}, sv[14]: {=bool:?}, sv[15]: {=bool:?}, sv[16]: {=bool:?}, sv[17]: {=bool:?}, sv[18]: {=bool:?}, sv[19]: {=bool:?}, sv[20]: {=bool:?}, sv[21]: {=bool:?}, sv[22]: {=bool:?}, sv[23]: {=bool:?}, sv[24]: {=bool:?}, sv[25]: {=bool:?}, sv[26]: {=bool:?}, sv[27]: {=bool:?}, sv[28]: {=bool:?}, sv[29]: {=bool:?} }}" , self . sv (0usize) , self . sv (1usize) , self . sv (2usize) , self . sv (3usize) , self . sv (4usize) , self . sv (5usize) , self . sv (6usize) , self . sv (7usize) , self . sv (8usize) , self . sv (9usize) , self . sv (10usize) , self . sv (11usize) , self . sv (12usize) , self . sv (13usize) , self . sv (14usize) , self . sv (15usize) , self . sv (16usize) , self . sv (17usize) , self . sv (18usize) , self . sv (19usize) , self . sv (20usize) , self . sv (21usize) , self . sv (22usize) , self . sv (23usize) , self . sv (24usize) , self . sv (25usize) , self . sv (26usize) , self . sv (27usize) , self . sv (28usize) , self . sv (29usize))
    }
}
#[doc = "Transfer configuration. Also the layout of the first word of a reload descriptor."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Xfercfg(pub u32);
impl Xfercfg {
    #[doc = "The descriptor is valid. false: the channel waits at this descriptor until setvalid."]
    #[must_use]
    #[inline(always)]
    pub const fn cfgvalid(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "The descriptor is valid. false: the channel waits at this descriptor until setvalid."]
    #[inline(always)]
    pub const fn set_cfgvalid(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "When this descriptor is exhausted, load the next one from the link address (ping-pong, linked lists)."]
    #[must_use]
    #[inline(always)]
    pub const fn reload(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "When this descriptor is exhausted, load the next one from the link address (ping-pong, linked lists)."]
    #[inline(always)]
    pub const fn set_reload(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Set the channel's trigger at once when written (don't use with level triggering and trigburst = false)."]
    #[must_use]
    #[inline(always)]
    pub const fn swtrig(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Set the channel's trigger at once when written (don't use with level triggering and trigburst = false)."]
    #[inline(always)]
    pub const fn set_swtrig(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Clear the trigger when this descriptor is exhausted. false: with reload, the next descriptor starts right away."]
    #[must_use]
    #[inline(always)]
    pub const fn clrtrig(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Clear the trigger when this descriptor is exhausted. false: with reload, the next descriptor starts right away."]
    #[inline(always)]
    pub const fn set_clrtrig(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Set inta for this channel when this descriptor is exhausted."]
    #[must_use]
    #[inline(always)]
    pub const fn setinta(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Set inta for this channel when this descriptor is exhausted."]
    #[inline(always)]
    pub const fn set_setinta(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Set intb for this channel when this descriptor is exhausted."]
    #[must_use]
    #[inline(always)]
    pub const fn setintb(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Set intb for this channel when this descriptor is exhausted."]
    #[inline(always)]
    pub const fn set_setintb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Transfer width (source reads and destination writes). Addresses must be aligned to it."]
    #[must_use]
    #[inline(always)]
    pub const fn width(&self) -> super::vals::Width {
        let val = (self.0 >> 8usize) & 0x03;
        super::vals::Width::from_bits(val as u8)
    }
    #[doc = "Transfer width (source reads and destination writes). Addresses must be aligned to it."]
    #[inline(always)]
    pub const fn set_width(&mut self, val: super::vals::Width) {
        self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
    }
    #[doc = "Source address increment per transfer. The descriptor holds the source end address: start + xfercount * increment."]
    #[must_use]
    #[inline(always)]
    pub const fn srcinc(&self) -> super::vals::Increment {
        let val = (self.0 >> 12usize) & 0x03;
        super::vals::Increment::from_bits(val as u8)
    }
    #[doc = "Source address increment per transfer. The descriptor holds the source end address: start + xfercount * increment."]
    #[inline(always)]
    pub const fn set_srcinc(&mut self, val: super::vals::Increment) {
        self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
    }
    #[doc = "Destination address increment per transfer. The descriptor holds the destination end address: start + xfercount * increment."]
    #[must_use]
    #[inline(always)]
    pub const fn dstinc(&self) -> super::vals::Increment {
        let val = (self.0 >> 14usize) & 0x03;
        super::vals::Increment::from_bits(val as u8)
    }
    #[doc = "Destination address increment per transfer. The descriptor holds the destination end address: start + xfercount * increment."]
    #[inline(always)]
    pub const fn set_dstinc(&mut self, val: super::vals::Increment) {
        self.0 = (self.0 & !(0x03 << 14usize)) | (((val.to_bits() as u32) & 0x03) << 14usize);
    }
    #[doc = "Number of transfers minus 1 (0..=0x3FF, 1 to 1024 transfers). Counts down while running and reads 0x3FF when all transfers are done (indistinguishable from 1024 left while a chain is still active)."]
    #[must_use]
    #[inline(always)]
    pub const fn xfercount(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0x03ff;
        val as u16
    }
    #[doc = "Number of transfers minus 1 (0..=0x3FF, 1 to 1024 transfers). Counts down while running and reads 0x3FF when all transfers are done (indistinguishable from 1024 left while a chain is still active)."]
    #[inline(always)]
    pub const fn set_xfercount(&mut self, val: u16) {
        self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
    }
}
impl Default for Xfercfg {
    #[inline(always)]
    fn default() -> Xfercfg {
        Xfercfg(0)
    }
}
impl core::fmt::Debug for Xfercfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Xfercfg")
            .field("cfgvalid", &self.cfgvalid())
            .field("reload", &self.reload())
            .field("swtrig", &self.swtrig())
            .field("clrtrig", &self.clrtrig())
            .field("setinta", &self.setinta())
            .field("setintb", &self.setintb())
            .field("width", &self.width())
            .field("srcinc", &self.srcinc())
            .field("dstinc", &self.dstinc())
            .field("xfercount", &self.xfercount())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Xfercfg {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Xfercfg {{ cfgvalid: {=bool:?}, reload: {=bool:?}, swtrig: {=bool:?}, clrtrig: {=bool:?}, setinta: {=bool:?}, setintb: {=bool:?}, width: {:?}, srcinc: {:?}, dstinc: {:?}, xfercount: {=u16:?} }}" , self . cfgvalid () , self . reload () , self . swtrig () , self . clrtrig () , self . setinta () , self . setintb () , self . width () , self . srcinc () , self . dstinc () , self . xfercount ())
    }
}
