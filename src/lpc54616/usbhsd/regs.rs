#[doc = "Base address of the endpoint data buffers. The buffer addresses in the endpoint list hold address bits 16:6 relative to it."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Databufstart(pub u32);
impl Databufstart {
    #[doc = "Address bits 31:18."]
    #[must_use]
    #[inline(always)]
    pub const fn da_buf(&self) -> u16 {
        let val = (self.0 >> 18usize) & 0x3fff;
        val as u16
    }
    #[doc = "Address bits 31:18."]
    #[inline(always)]
    pub const fn set_da_buf(&mut self, val: u16) {
        self.0 = (self.0 & !(0x3fff << 18usize)) | (((val as u32) & 0x3fff) << 18usize);
    }
}
impl Default for Databufstart {
    #[inline(always)]
    fn default() -> Databufstart {
        Databufstart(0)
    }
}
impl core::fmt::Debug for Databufstart {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Databufstart")
            .field("da_buf", &self.da_buf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Databufstart {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Databufstart {{ da_buf: {=u16:?} }}", self.da_buf())
    }
}
#[doc = "Device command/status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Devcmdstat(pub u32);
impl Devcmdstat {
    #[doc = "USB device address. A bus reset sets it to 0. For SET_ADDRESS, write it before completing the status stage."]
    #[must_use]
    #[inline(always)]
    pub const fn dev_addr(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x7f;
        val as u8
    }
    #[doc = "USB device address. A bus reset sets it to 0. For SET_ADDRESS, write it before completing the status stage."]
    #[inline(always)]
    pub const fn set_dev_addr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
    }
    #[doc = "Device enable: respond to packets for dev_addr."]
    #[must_use]
    #[inline(always)]
    pub const fn dev_en(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Device enable: respond to packets for dev_addr."]
    #[inline(always)]
    pub const fn set_dev_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "SETUP token received. While set, the hardware NAKs all IN and OUT tokens. Write 1 to clear, only after clearing Active and Stall of EP0 OUT and IN in the endpoint list."]
    #[must_use]
    #[inline(always)]
    pub const fn setup(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "SETUP token received. While set, the hardware NAKs all IN and OUT tokens. Write 1 to clear, only after clearing Active and Stall of EP0 OUT and IN in the endpoint list."]
    #[inline(always)]
    pub const fn set_setup(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Keep USB1_NEEDCLK at 1: the clock isn't stopped in suspend."]
    #[must_use]
    #[inline(always)]
    pub const fn force_needclk(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Keep USB1_NEEDCLK at 1: the clock isn't stopped in suspend."]
    #[inline(always)]
    pub const fn set_force_needclk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Ignore the PHY's VBUS detection and treat VBUS as present."]
    #[must_use]
    #[inline(always)]
    pub const fn force_vbus(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Ignore the PHY's VBUS detection and treat VBUS as present."]
    #[inline(always)]
    pub const fn set_force_vbus(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "LPM (Link Power Management) supported. Set at reset."]
    #[must_use]
    #[inline(always)]
    pub const fn lpm_sup(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "LPM (Link Power Management) supported. Set at reset."]
    #[inline(always)]
    pub const fn set_lpm_sup(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Interrupt and bulk OUT endpoints also interrupt on NAKed packets, not only on ACKed ones."]
    #[must_use]
    #[inline(always)]
    pub const fn intonnak_ao(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt and bulk OUT endpoints also interrupt on NAKed packets, not only on ACKed ones."]
    #[inline(always)]
    pub const fn set_intonnak_ao(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Interrupt and bulk IN endpoints also interrupt on NAKed packets, not only on ACKed ones."]
    #[must_use]
    #[inline(always)]
    pub const fn intonnak_ai(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt and bulk IN endpoints also interrupt on NAKed packets, not only on ACKed ones."]
    #[inline(always)]
    pub const fn set_intonnak_ai(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Control OUT endpoint also interrupts on NAKed packets, not only on ACKed ones."]
    #[must_use]
    #[inline(always)]
    pub const fn intonnak_co(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Control OUT endpoint also interrupts on NAKed packets, not only on ACKed ones."]
    #[inline(always)]
    pub const fn set_intonnak_co(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Control IN endpoint also interrupts on NAKed packets, not only on ACKed ones."]
    #[must_use]
    #[inline(always)]
    pub const fn intonnak_ci(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Control IN endpoint also interrupts on NAKed packets, not only on ACKed ones."]
    #[inline(always)]
    pub const fn set_intonnak_ci(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Connect: the D+ pull-up is on while this and vbus_debounced are set."]
    #[must_use]
    #[inline(always)]
    pub const fn dcon(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Connect: the D+ pull-up is on while this and vbus_debounced are set."]
    #[inline(always)]
    pub const fn set_dcon(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Suspended: set by the hardware after 3 ms without bus activity, cleared on any activity. Writing 0 while suspended and connected signals remote wake-up; writing 1 has no effect."]
    #[must_use]
    #[inline(always)]
    pub const fn dsus(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Suspended: set by the hardware after 3 ms without bus activity, cleared on any activity. Writing 0 while suspended and connected signals remote wake-up; writing 1 has no effect."]
    #[inline(always)]
    pub const fn set_dsus(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "LPM suspended: set after the device acknowledged an LPM request. Writing 0 signals remote wake-up (allowed only when lpm_rewp is set)."]
    #[must_use]
    #[inline(always)]
    pub const fn lpm_sus(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "LPM suspended: set after the device acknowledged an LPM request. Writing 0 signals remote wake-up (allowed only when lpm_rewp is set)."]
    #[inline(always)]
    pub const fn set_lpm_sus(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "LPM remote wake-up enabled by the host. Read-only (UM10912 lists bit 20 as reserved; the SVD and SDK have it)."]
    #[must_use]
    #[inline(always)]
    pub const fn lpm_rewp(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "LPM remote wake-up enabled by the host. Read-only (UM10912 lists bit 20 as reserved; the SVD and SDK have it)."]
    #[inline(always)]
    pub const fn set_lpm_rewp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Bus speed of the connection. Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn speed(&self) -> super::vals::Speed {
        let val = (self.0 >> 22usize) & 0x03;
        super::vals::Speed::from_bits(val as u8)
    }
    #[doc = "Bus speed of the connection. Read-only."]
    #[inline(always)]
    pub const fn set_speed(&mut self, val: super::vals::Speed) {
        self.0 = (self.0 & !(0x03 << 22usize)) | (((val.to_bits() as u32) & 0x03) << 22usize);
    }
    #[doc = "Connect change: the pull-up was disconnected because VBUS went away. Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn dcon_c(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Connect change: the pull-up was disconnected because VBUS went away. Write 1 to clear."]
    #[inline(always)]
    pub const fn set_dcon_c(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Suspend change: dsus toggled (suspend, disconnect or resume). Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn dsus_c(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Suspend change: dsus toggled (suspend, disconnect or resume). Write 1 to clear."]
    #[inline(always)]
    pub const fn set_dsus_c(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Reset change: a bus reset was received; the device is back in the default state (address 0, unconfigured). Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn dres_c(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Reset change: a bus reset was received; the device is back in the default state (address 0, unconfigured). Write 1 to clear."]
    #[inline(always)]
    pub const fn set_dres_c(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "VBUS present. Rises at once, falls after VBUS has been low for 3 ms. Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn vbus_debounced(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "VBUS present. Rises at once, falls after VBUS has been low for 3 ms. Read-only."]
    #[inline(always)]
    pub const fn set_vbus_debounced(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "USB 2.0 test mode of the PHY."]
    #[must_use]
    #[inline(always)]
    pub const fn phy_test_mode(&self) -> super::vals::PhyTestMode {
        let val = (self.0 >> 29usize) & 0x07;
        super::vals::PhyTestMode::from_bits(val as u8)
    }
    #[doc = "USB 2.0 test mode of the PHY."]
    #[inline(always)]
    pub const fn set_phy_test_mode(&mut self, val: super::vals::PhyTestMode) {
        self.0 = (self.0 & !(0x07 << 29usize)) | (((val.to_bits() as u32) & 0x07) << 29usize);
    }
}
impl Default for Devcmdstat {
    #[inline(always)]
    fn default() -> Devcmdstat {
        Devcmdstat(0)
    }
}
impl core::fmt::Debug for Devcmdstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Devcmdstat")
            .field("dev_addr", &self.dev_addr())
            .field("dev_en", &self.dev_en())
            .field("setup", &self.setup())
            .field("force_needclk", &self.force_needclk())
            .field("force_vbus", &self.force_vbus())
            .field("lpm_sup", &self.lpm_sup())
            .field("intonnak_ao", &self.intonnak_ao())
            .field("intonnak_ai", &self.intonnak_ai())
            .field("intonnak_co", &self.intonnak_co())
            .field("intonnak_ci", &self.intonnak_ci())
            .field("dcon", &self.dcon())
            .field("dsus", &self.dsus())
            .field("lpm_sus", &self.lpm_sus())
            .field("lpm_rewp", &self.lpm_rewp())
            .field("speed", &self.speed())
            .field("dcon_c", &self.dcon_c())
            .field("dsus_c", &self.dsus_c())
            .field("dres_c", &self.dres_c())
            .field("vbus_debounced", &self.vbus_debounced())
            .field("phy_test_mode", &self.phy_test_mode())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Devcmdstat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Devcmdstat {{ dev_addr: {=u8:?}, dev_en: {=bool:?}, setup: {=bool:?}, force_needclk: {=bool:?}, force_vbus: {=bool:?}, lpm_sup: {=bool:?}, intonnak_ao: {=bool:?}, intonnak_ai: {=bool:?}, intonnak_co: {=bool:?}, intonnak_ci: {=bool:?}, dcon: {=bool:?}, dsus: {=bool:?}, lpm_sus: {=bool:?}, lpm_rewp: {=bool:?}, speed: {:?}, dcon_c: {=bool:?}, dsus_c: {=bool:?}, dres_c: {=bool:?}, vbus_debounced: {=bool:?}, phy_test_mode: {:?} }}" , self . dev_addr () , self . dev_en () , self . setup () , self . force_needclk () , self . force_vbus () , self . lpm_sup () , self . intonnak_ao () , self . intonnak_ai () , self . intonnak_co () , self . intonnak_ci () , self . dcon () , self . dsus () , self . lpm_sus () , self . lpm_rewp () , self . speed () , self . dcon_c () , self . dsus_c () , self . dres_c () , self . vbus_debounced () , self . phy_test_mode ())
    }
}
#[doc = "Buffer configuration, one bit per physical endpoint n (2 * endpoint, +1 for IN). n = 0 and 1 (EP0) are fixed to 0 (single buffered)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Epbufcfg(pub u32);
impl Epbufcfg {
    #[doc = "Double buffering: false = single buffer, true = double buffer. When double buffered, the hardware toggles EPINUSE.buf(n) each time it clears a buffer's Active bit."]
    #[must_use]
    #[inline(always)]
    pub const fn buf_sb(&self, n: usize) -> bool {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Double buffering: false = single buffer, true = double buffer. When double buffered, the hardware toggles EPINUSE.buf(n) each time it clears a buffer's Active bit."]
    #[inline(always)]
    pub const fn set_buf_sb(&mut self, n: usize, val: bool) {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Epbufcfg {
    #[inline(always)]
    fn default() -> Epbufcfg {
        Epbufcfg(0)
    }
}
impl core::fmt::Debug for Epbufcfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Epbufcfg")
            .field("buf_sb[0]", &self.buf_sb(0usize))
            .field("buf_sb[1]", &self.buf_sb(1usize))
            .field("buf_sb[2]", &self.buf_sb(2usize))
            .field("buf_sb[3]", &self.buf_sb(3usize))
            .field("buf_sb[4]", &self.buf_sb(4usize))
            .field("buf_sb[5]", &self.buf_sb(5usize))
            .field("buf_sb[6]", &self.buf_sb(6usize))
            .field("buf_sb[7]", &self.buf_sb(7usize))
            .field("buf_sb[8]", &self.buf_sb(8usize))
            .field("buf_sb[9]", &self.buf_sb(9usize))
            .field("buf_sb[10]", &self.buf_sb(10usize))
            .field("buf_sb[11]", &self.buf_sb(11usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Epbufcfg {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Epbufcfg {{ buf_sb[0]: {=bool:?}, buf_sb[1]: {=bool:?}, buf_sb[2]: {=bool:?}, buf_sb[3]: {=bool:?}, buf_sb[4]: {=bool:?}, buf_sb[5]: {=bool:?}, buf_sb[6]: {=bool:?}, buf_sb[7]: {=bool:?}, buf_sb[8]: {=bool:?}, buf_sb[9]: {=bool:?}, buf_sb[10]: {=bool:?}, buf_sb[11]: {=bool:?} }}" , self . buf_sb (0usize) , self . buf_sb (1usize) , self . buf_sb (2usize) , self . buf_sb (3usize) , self . buf_sb (4usize) , self . buf_sb (5usize) , self . buf_sb (6usize) , self . buf_sb (7usize) , self . buf_sb (8usize) , self . buf_sb (9usize) , self . buf_sb (10usize) , self . buf_sb (11usize))
    }
}
#[doc = "Buffer in use, one bit per physical endpoint n (2 * endpoint, +1 for IN). n = 0 and 1 (EP0) are fixed to 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Epinuse(pub u32);
impl Epinuse {
    #[doc = "Buffer the hardware uses: false = buffer 0, true = buffer 1."]
    #[must_use]
    #[inline(always)]
    pub const fn buf(&self, n: usize) -> bool {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Buffer the hardware uses: false = buffer 0, true = buffer 1."]
    #[inline(always)]
    pub const fn set_buf(&mut self, n: usize, val: bool) {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Epinuse {
    #[inline(always)]
    fn default() -> Epinuse {
        Epinuse(0)
    }
}
impl core::fmt::Debug for Epinuse {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Epinuse")
            .field("buf[0]", &self.buf(0usize))
            .field("buf[1]", &self.buf(1usize))
            .field("buf[2]", &self.buf(2usize))
            .field("buf[3]", &self.buf(3usize))
            .field("buf[4]", &self.buf(4usize))
            .field("buf[5]", &self.buf(5usize))
            .field("buf[6]", &self.buf(6usize))
            .field("buf[7]", &self.buf(7usize))
            .field("buf[8]", &self.buf(8usize))
            .field("buf[9]", &self.buf(9usize))
            .field("buf[10]", &self.buf(10usize))
            .field("buf[11]", &self.buf(11usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Epinuse {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Epinuse {{ buf[0]: {=bool:?}, buf[1]: {=bool:?}, buf[2]: {=bool:?}, buf[3]: {=bool:?}, buf[4]: {=bool:?}, buf[5]: {=bool:?}, buf[6]: {=bool:?}, buf[7]: {=bool:?}, buf[8]: {=bool:?}, buf[9]: {=bool:?}, buf[10]: {=bool:?}, buf[11]: {=bool:?} }}" , self . buf (0usize) , self . buf (1usize) , self . buf (2usize) , self . buf (3usize) , self . buf (4usize) , self . buf (5usize) , self . buf (6usize) , self . buf (7usize) , self . buf (8usize) , self . buf (9usize) , self . buf (10usize) , self . buf (11usize))
    }
}
#[doc = "Address of the endpoint command/status list: 256-byte aligned, in USB RAM (0x4010_0000)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Epliststart(pub u32);
impl Epliststart {
    #[doc = "Address bits 19:8."]
    #[must_use]
    #[inline(always)]
    pub const fn ep_list_prg(&self) -> u16 {
        let val = (self.0 >> 8usize) & 0x0fff;
        val as u16
    }
    #[doc = "Address bits 19:8."]
    #[inline(always)]
    pub const fn set_ep_list_prg(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 8usize)) | (((val as u32) & 0x0fff) << 8usize);
    }
    #[doc = "Address bits 31:20, fixed to 0x401. Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn ep_list_fixed(&self) -> u16 {
        let val = (self.0 >> 20usize) & 0x0fff;
        val as u16
    }
    #[doc = "Address bits 31:20, fixed to 0x401. Read-only."]
    #[inline(always)]
    pub const fn set_ep_list_fixed(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 20usize)) | (((val as u32) & 0x0fff) << 20usize);
    }
}
impl Default for Epliststart {
    #[inline(always)]
    fn default() -> Epliststart {
        Epliststart(0)
    }
}
impl core::fmt::Debug for Epliststart {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Epliststart")
            .field("ep_list_prg", &self.ep_list_prg())
            .field("ep_list_fixed", &self.ep_list_fixed())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Epliststart {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Epliststart {{ ep_list_prg: {=u16:?}, ep_list_fixed: {=u16:?} }}",
            self.ep_list_prg(),
            self.ep_list_fixed()
        )
    }
}
#[doc = "Endpoint skip, one bit per physical endpoint n (2 * endpoint, +1 for IN)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Epskip(pub u32);
impl Epskip {
    #[doc = "Write 1 to deactivate the endpoint's active buffer and give it back to software. The hardware clears the bit when done (but leaves EPINUSE alone) and raises the endpoint interrupt. With double buffering, only the buffer selected by EPINUSE is deactivated."]
    #[must_use]
    #[inline(always)]
    pub const fn skip(&self, n: usize) -> bool {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Write 1 to deactivate the endpoint's active buffer and give it back to software. The hardware clears the bit when done (but leaves EPINUSE alone) and raises the endpoint interrupt. With double buffering, only the buffer selected by EPINUSE is deactivated."]
    #[inline(always)]
    pub const fn set_skip(&mut self, n: usize, val: bool) {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Epskip {
    #[inline(always)]
    fn default() -> Epskip {
        Epskip(0)
    }
}
impl core::fmt::Debug for Epskip {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Epskip")
            .field("skip[0]", &self.skip(0usize))
            .field("skip[1]", &self.skip(1usize))
            .field("skip[2]", &self.skip(2usize))
            .field("skip[3]", &self.skip(3usize))
            .field("skip[4]", &self.skip(4usize))
            .field("skip[5]", &self.skip(5usize))
            .field("skip[6]", &self.skip(6usize))
            .field("skip[7]", &self.skip(7usize))
            .field("skip[8]", &self.skip(8usize))
            .field("skip[9]", &self.skip(9usize))
            .field("skip[10]", &self.skip(10usize))
            .field("skip[11]", &self.skip(11usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Epskip {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Epskip {{ skip[0]: {=bool:?}, skip[1]: {=bool:?}, skip[2]: {=bool:?}, skip[3]: {=bool:?}, skip[4]: {=bool:?}, skip[5]: {=bool:?}, skip[6]: {=bool:?}, skip[7]: {=bool:?}, skip[8]: {=bool:?}, skip[9]: {=bool:?}, skip[10]: {=bool:?}, skip[11]: {=bool:?} }}" , self . skip (0usize) , self . skip (1usize) , self . skip (2usize) , self . skip (3usize) , self . skip (4usize) , self . skip (5usize) , self . skip (6usize) , self . skip (7usize) , self . skip (8usize) , self . skip (9usize) , self . skip (10usize) , self . skip (11usize))
    }
}
#[doc = "Current data toggle, one bit per physical endpoint n (2 * endpoint, +1 for IN). Set it through the TR/TV bits of the endpoint list."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Eptoggle(pub u32);
impl Eptoggle {
    #[doc = "Data toggle (false = DATA0."]
    #[must_use]
    #[inline(always)]
    pub const fn toggle(&self, n: usize) -> bool {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Data toggle (false = DATA0."]
    #[inline(always)]
    pub const fn set_toggle(&mut self, n: usize, val: bool) {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Eptoggle {
    #[inline(always)]
    fn default() -> Eptoggle {
        Eptoggle(0)
    }
}
impl core::fmt::Debug for Eptoggle {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Eptoggle")
            .field("toggle[0]", &self.toggle(0usize))
            .field("toggle[1]", &self.toggle(1usize))
            .field("toggle[2]", &self.toggle(2usize))
            .field("toggle[3]", &self.toggle(3usize))
            .field("toggle[4]", &self.toggle(4usize))
            .field("toggle[5]", &self.toggle(5usize))
            .field("toggle[6]", &self.toggle(6usize))
            .field("toggle[7]", &self.toggle(7usize))
            .field("toggle[8]", &self.toggle(8usize))
            .field("toggle[9]", &self.toggle(9usize))
            .field("toggle[10]", &self.toggle(10usize))
            .field("toggle[11]", &self.toggle(11usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Eptoggle {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Eptoggle {{ toggle[0]: {=bool:?}, toggle[1]: {=bool:?}, toggle[2]: {=bool:?}, toggle[3]: {=bool:?}, toggle[4]: {=bool:?}, toggle[5]: {=bool:?}, toggle[6]: {=bool:?}, toggle[7]: {=bool:?}, toggle[8]: {=bool:?}, toggle[9]: {=bool:?}, toggle[10]: {=bool:?}, toggle[11]: {=bool:?} }}" , self . toggle (0usize) , self . toggle (1usize) , self . toggle (2usize) , self . toggle (3usize) , self . toggle (4usize) , self . toggle (5usize) , self . toggle (6usize) , self . toggle (7usize) , self . toggle (8usize) , self . toggle (9usize) , self . toggle (10usize) , self . toggle (11usize))
    }
}
#[doc = "Frame number, last error and controller revision."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Info(pub u32);
impl Info {
    #[doc = "Frame number of the last SOF received (if the SOF had a CRC error, the corrupted number)."]
    #[must_use]
    #[inline(always)]
    pub const fn frame_nr(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x07ff;
        val as u16
    }
    #[doc = "Frame number of the last SOF received (if the SOF had a CRC error, the corrupted number)."]
    #[inline(always)]
    pub const fn set_frame_nr(&mut self, val: u16) {
        self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
    }
    #[doc = "Last error."]
    #[must_use]
    #[inline(always)]
    pub const fn err_code(&self) -> super::vals::ErrCode {
        let val = (self.0 >> 11usize) & 0x0f;
        super::vals::ErrCode::from_bits(val as u8)
    }
    #[doc = "Last error."]
    #[inline(always)]
    pub const fn set_err_code(&mut self, val: super::vals::ErrCode) {
        self.0 = (self.0 & !(0x0f << 11usize)) | (((val.to_bits() as u32) & 0x0f) << 11usize);
    }
    #[doc = "Minor revision (0)."]
    #[must_use]
    #[inline(always)]
    pub const fn minrev(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0xff;
        val as u8
    }
    #[doc = "Minor revision (0)."]
    #[inline(always)]
    pub const fn set_minrev(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
    }
    #[doc = "Major revision (2)."]
    #[must_use]
    #[inline(always)]
    pub const fn majrev(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0xff;
        val as u8
    }
    #[doc = "Major revision (2)."]
    #[inline(always)]
    pub const fn set_majrev(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
    }
}
impl Default for Info {
    #[inline(always)]
    fn default() -> Info {
        Info(0)
    }
}
impl core::fmt::Debug for Info {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Info")
            .field("frame_nr", &self.frame_nr())
            .field("err_code", &self.err_code())
            .field("minrev", &self.minrev())
            .field("majrev", &self.majrev())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Info {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Info {{ frame_nr: {=u16:?}, err_code: {:?}, minrev: {=u8:?}, majrev: {=u8:?} }}",
            self.frame_nr(),
            self.err_code(),
            self.minrev(),
            self.majrev()
        )
    }
}
#[doc = "Interrupt enable, same layout as INTSTAT."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Inten(pub u32);
impl Inten {
    #[doc = "Endpoint interrupt enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ep_int_en(&self, n: usize) -> bool {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Endpoint interrupt enable."]
    #[inline(always)]
    pub const fn set_ep_int_en(&mut self, n: usize, val: bool) {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Frame interrupt enable."]
    #[must_use]
    #[inline(always)]
    pub const fn frame_int_en(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Frame interrupt enable."]
    #[inline(always)]
    pub const fn set_frame_int_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Device status interrupt enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dev_int_en(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Device status interrupt enable."]
    #[inline(always)]
    pub const fn set_dev_int_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
            .field("ep_int_en[0]", &self.ep_int_en(0usize))
            .field("ep_int_en[1]", &self.ep_int_en(1usize))
            .field("ep_int_en[2]", &self.ep_int_en(2usize))
            .field("ep_int_en[3]", &self.ep_int_en(3usize))
            .field("ep_int_en[4]", &self.ep_int_en(4usize))
            .field("ep_int_en[5]", &self.ep_int_en(5usize))
            .field("ep_int_en[6]", &self.ep_int_en(6usize))
            .field("ep_int_en[7]", &self.ep_int_en(7usize))
            .field("ep_int_en[8]", &self.ep_int_en(8usize))
            .field("ep_int_en[9]", &self.ep_int_en(9usize))
            .field("ep_int_en[10]", &self.ep_int_en(10usize))
            .field("ep_int_en[11]", &self.ep_int_en(11usize))
            .field("frame_int_en", &self.frame_int_en())
            .field("dev_int_en", &self.dev_int_en())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Inten {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Inten {{ ep_int_en[0]: {=bool:?}, ep_int_en[1]: {=bool:?}, ep_int_en[2]: {=bool:?}, ep_int_en[3]: {=bool:?}, ep_int_en[4]: {=bool:?}, ep_int_en[5]: {=bool:?}, ep_int_en[6]: {=bool:?}, ep_int_en[7]: {=bool:?}, ep_int_en[8]: {=bool:?}, ep_int_en[9]: {=bool:?}, ep_int_en[10]: {=bool:?}, ep_int_en[11]: {=bool:?}, frame_int_en: {=bool:?}, dev_int_en: {=bool:?} }}" , self . ep_int_en (0usize) , self . ep_int_en (1usize) , self . ep_int_en (2usize) , self . ep_int_en (3usize) , self . ep_int_en (4usize) , self . ep_int_en (5usize) , self . ep_int_en (6usize) , self . ep_int_en (7usize) , self . ep_int_en (8usize) , self . ep_int_en (9usize) , self . ep_int_en (10usize) , self . ep_int_en (11usize) , self . frame_int_en () , self . dev_int_en ())
    }
}
#[doc = "Set interrupt status, same layout as INTSTAT. Write 1 to set a flag; reads return INTSTAT."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intsetstat(pub u32);
impl Intsetstat {
    #[doc = "Set the endpoint interrupt flag."]
    #[must_use]
    #[inline(always)]
    pub const fn ep_set_int(&self, n: usize) -> bool {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Set the endpoint interrupt flag."]
    #[inline(always)]
    pub const fn set_ep_set_int(&mut self, n: usize, val: bool) {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Set the frame interrupt flag."]
    #[must_use]
    #[inline(always)]
    pub const fn frame_set_int(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Set the frame interrupt flag."]
    #[inline(always)]
    pub const fn set_frame_set_int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Set the device status interrupt flag."]
    #[must_use]
    #[inline(always)]
    pub const fn dev_set_int(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Set the device status interrupt flag."]
    #[inline(always)]
    pub const fn set_dev_set_int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Intsetstat {
    #[inline(always)]
    fn default() -> Intsetstat {
        Intsetstat(0)
    }
}
impl core::fmt::Debug for Intsetstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Intsetstat")
            .field("ep_set_int[0]", &self.ep_set_int(0usize))
            .field("ep_set_int[1]", &self.ep_set_int(1usize))
            .field("ep_set_int[2]", &self.ep_set_int(2usize))
            .field("ep_set_int[3]", &self.ep_set_int(3usize))
            .field("ep_set_int[4]", &self.ep_set_int(4usize))
            .field("ep_set_int[5]", &self.ep_set_int(5usize))
            .field("ep_set_int[6]", &self.ep_set_int(6usize))
            .field("ep_set_int[7]", &self.ep_set_int(7usize))
            .field("ep_set_int[8]", &self.ep_set_int(8usize))
            .field("ep_set_int[9]", &self.ep_set_int(9usize))
            .field("ep_set_int[10]", &self.ep_set_int(10usize))
            .field("ep_set_int[11]", &self.ep_set_int(11usize))
            .field("frame_set_int", &self.frame_set_int())
            .field("dev_set_int", &self.dev_set_int())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Intsetstat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Intsetstat {{ ep_set_int[0]: {=bool:?}, ep_set_int[1]: {=bool:?}, ep_set_int[2]: {=bool:?}, ep_set_int[3]: {=bool:?}, ep_set_int[4]: {=bool:?}, ep_set_int[5]: {=bool:?}, ep_set_int[6]: {=bool:?}, ep_set_int[7]: {=bool:?}, ep_set_int[8]: {=bool:?}, ep_set_int[9]: {=bool:?}, ep_set_int[10]: {=bool:?}, ep_set_int[11]: {=bool:?}, frame_set_int: {=bool:?}, dev_set_int: {=bool:?} }}" , self . ep_set_int (0usize) , self . ep_set_int (1usize) , self . ep_set_int (2usize) , self . ep_set_int (3usize) , self . ep_set_int (4usize) , self . ep_set_int (5usize) , self . ep_set_int (6usize) , self . ep_set_int (7usize) , self . ep_set_int (8usize) , self . ep_set_int (9usize) , self . ep_set_int (10usize) , self . ep_set_int (11usize) , self . frame_set_int () , self . dev_set_int ())
    }
}
#[doc = "Interrupt status. ep_int(n) is per physical endpoint n (2 * endpoint, +1 for IN)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intstat(pub u32);
impl Intstat {
    #[doc = "Endpoint interrupt: the hardware cleared the buffer's Active bit (NBytes reached 0, a short packet or a skip), or, for EP0 OUT, a SETUP packet arrived. With the matching DEVCMDSTAT.intonnak_* bit, also on NAK."]
    #[must_use]
    #[inline(always)]
    pub const fn ep_int(&self, n: usize) -> bool {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Endpoint interrupt: the hardware cleared the buffer's Active bit (NBytes reached 0, a short packet or a skip), or, for EP0 OUT, a SETUP packet arrived. With the matching DEVCMDSTAT.intonnak_* bit, also on NAK."]
    #[inline(always)]
    pub const fn set_ep_int(&mut self, n: usize, val: bool) {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Frame interrupt: set every millisecond while vbus_debounced and dcon are set (for isochronous endpoints)."]
    #[must_use]
    #[inline(always)]
    pub const fn frame_int(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Frame interrupt: set every millisecond while vbus_debounced and dcon are set (for isochronous endpoints)."]
    #[inline(always)]
    pub const fn set_frame_int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Device status interrupt: one of DEVCMDSTAT's change bits (dcon_c, dsus_c, dres_c) is set."]
    #[must_use]
    #[inline(always)]
    pub const fn dev_int(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Device status interrupt: one of DEVCMDSTAT's change bits (dcon_c, dsus_c, dres_c) is set."]
    #[inline(always)]
    pub const fn set_dev_int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
            .field("ep_int[0]", &self.ep_int(0usize))
            .field("ep_int[1]", &self.ep_int(1usize))
            .field("ep_int[2]", &self.ep_int(2usize))
            .field("ep_int[3]", &self.ep_int(3usize))
            .field("ep_int[4]", &self.ep_int(4usize))
            .field("ep_int[5]", &self.ep_int(5usize))
            .field("ep_int[6]", &self.ep_int(6usize))
            .field("ep_int[7]", &self.ep_int(7usize))
            .field("ep_int[8]", &self.ep_int(8usize))
            .field("ep_int[9]", &self.ep_int(9usize))
            .field("ep_int[10]", &self.ep_int(10usize))
            .field("ep_int[11]", &self.ep_int(11usize))
            .field("frame_int", &self.frame_int())
            .field("dev_int", &self.dev_int())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Intstat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Intstat {{ ep_int[0]: {=bool:?}, ep_int[1]: {=bool:?}, ep_int[2]: {=bool:?}, ep_int[3]: {=bool:?}, ep_int[4]: {=bool:?}, ep_int[5]: {=bool:?}, ep_int[6]: {=bool:?}, ep_int[7]: {=bool:?}, ep_int[8]: {=bool:?}, ep_int[9]: {=bool:?}, ep_int[10]: {=bool:?}, ep_int[11]: {=bool:?}, frame_int: {=bool:?}, dev_int: {=bool:?} }}" , self . ep_int (0usize) , self . ep_int (1usize) , self . ep_int (2usize) , self . ep_int (3usize) , self . ep_int (4usize) , self . ep_int (5usize) , self . ep_int (6usize) , self . ep_int (7usize) , self . ep_int (8usize) , self . ep_int (9usize) , self . ep_int (10usize) , self . ep_int (11usize) , self . frame_int () , self . dev_int ())
    }
}
#[doc = "Link Power Management."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lpm(pub u32);
impl Lpm {
    #[doc = "HIRD (Host Initiated Resume Duration) of the last LPM token received. Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn hird_hw(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "HIRD (Host Initiated Resume Duration) of the last LPM token received. Read-only."]
    #[inline(always)]
    pub const fn set_hird_hw(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Time the device needs to come out of LPM suspend after a host-initiated resume."]
    #[must_use]
    #[inline(always)]
    pub const fn hird_sw(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "Time the device needs to come out of LPM suspend after a host-initiated resume."]
    #[inline(always)]
    pub const fn set_hird_sw(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
    }
    #[doc = "While set (and DEVCMDSTAT.lpm_sup), LPM tokens get NYET instead of ACK. Set it while data is pending."]
    #[must_use]
    #[inline(always)]
    pub const fn data_pending(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "While set (and DEVCMDSTAT.lpm_sup), LPM tokens get NYET instead of ACK. Set it while data is pending."]
    #[inline(always)]
    pub const fn set_data_pending(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
}
impl Default for Lpm {
    #[inline(always)]
    fn default() -> Lpm {
        Lpm(0)
    }
}
impl core::fmt::Debug for Lpm {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Lpm")
            .field("hird_hw", &self.hird_hw())
            .field("hird_sw", &self.hird_sw())
            .field("data_pending", &self.data_pending())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Lpm {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Lpm {{ hird_hw: {=u8:?}, hird_sw: {=u8:?}, data_pending: {=bool:?} }}",
            self.hird_hw(),
            self.hird_sw(),
            self.data_pending()
        )
    }
}
