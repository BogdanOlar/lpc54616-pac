#[doc = "Configures operation of the memory controller."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Config(pub u32);
impl Config {
    #[doc = "Endian mode."]
    #[must_use]
    #[inline(always)]
    pub const fn em(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Endian mode."]
    #[inline(always)]
    pub const fn set_em(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "This bit must contain 0 for proper operation of the EMC."]
    #[must_use]
    #[inline(always)]
    pub const fn clkr(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "This bit must contain 0 for proper operation of the EMC."]
    #[inline(always)]
    pub const fn set_clkr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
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
            .field("em", &self.em())
            .field("clkr", &self.clkr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Config {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Config {{ em: {=bool:?}, clkr: {=bool:?} }}",
            self.em(),
            self.clkr()
        )
    }
}
#[doc = "Controls operation of the memory controller."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Control(pub u32);
impl Control {
    #[doc = "EMC Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn e(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "EMC Enable."]
    #[inline(always)]
    pub const fn set_e(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Address mirror."]
    #[must_use]
    #[inline(always)]
    pub const fn m(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Address mirror."]
    #[inline(always)]
    pub const fn set_m(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Low-power mode."]
    #[must_use]
    #[inline(always)]
    pub const fn l(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Low-power mode."]
    #[inline(always)]
    pub const fn set_l(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Control {
    #[inline(always)]
    fn default() -> Control {
        Control(0)
    }
}
impl core::fmt::Debug for Control {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Control")
            .field("e", &self.e())
            .field("m", &self.m())
            .field("l", &self.l())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Control {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Control {{ e: {=bool:?}, m: {=bool:?}, l: {=bool:?} }}",
            self.e(),
            self.m(),
            self.l()
        )
    }
}
#[doc = "Last-data-out to active command time."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamicapr(pub u32);
impl Dynamicapr {
    #[doc = "Last-data-out to active command time."]
    #[must_use]
    #[inline(always)]
    pub const fn tapr(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Last-data-out to active command time."]
    #[inline(always)]
    pub const fn set_tapr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Dynamicapr {
    #[inline(always)]
    fn default() -> Dynamicapr {
        Dynamicapr(0)
    }
}
impl core::fmt::Debug for Dynamicapr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dynamicapr")
            .field("tapr", &self.tapr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dynamicapr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dynamicapr {{ tapr: {=u8:?} }}", self.tapr())
    }
}
#[doc = "Configuration information for EMC_DYCSx."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamicconfig(pub u32);
impl Dynamicconfig {
    #[doc = "Memory device."]
    #[must_use]
    #[inline(always)]
    pub const fn md(&self) -> u8 {
        let val = (self.0 >> 3usize) & 0x03;
        val as u8
    }
    #[doc = "Memory device."]
    #[inline(always)]
    pub const fn set_md(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val as u32) & 0x03) << 3usize);
    }
    #[doc = "See Table 933."]
    #[must_use]
    #[inline(always)]
    pub const fn am0(&self) -> u8 {
        let val = (self.0 >> 7usize) & 0x3f;
        val as u8
    }
    #[doc = "See Table 933."]
    #[inline(always)]
    pub const fn set_am0(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 7usize)) | (((val as u32) & 0x3f) << 7usize);
    }
    #[doc = "See Table 933."]
    #[must_use]
    #[inline(always)]
    pub const fn am1(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "See Table 933."]
    #[inline(always)]
    pub const fn set_am1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Buffer enable."]
    #[must_use]
    #[inline(always)]
    pub const fn b(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Buffer enable."]
    #[inline(always)]
    pub const fn set_b(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Write protect."]
    #[must_use]
    #[inline(always)]
    pub const fn p(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Write protect."]
    #[inline(always)]
    pub const fn set_p(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
}
impl Default for Dynamicconfig {
    #[inline(always)]
    fn default() -> Dynamicconfig {
        Dynamicconfig(0)
    }
}
impl core::fmt::Debug for Dynamicconfig {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dynamicconfig")
            .field("md", &self.md())
            .field("am0", &self.am0())
            .field("am1", &self.am1())
            .field("b", &self.b())
            .field("p", &self.p())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dynamicconfig {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Dynamicconfig {{ md: {=u8:?}, am0: {=u8:?}, am1: {=bool:?}, b: {=bool:?}, p: {=bool:?} }}" , self . md () , self . am0 () , self . am1 () , self . b () , self . p ())
    }
}
#[doc = "Controls dynamic memory operation."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamiccontrol(pub u32);
impl Dynamiccontrol {
    #[doc = "Dynamic memory clock enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ce(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Dynamic memory clock enable."]
    #[inline(always)]
    pub const fn set_ce(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Dynamic memory clock control."]
    #[must_use]
    #[inline(always)]
    pub const fn cs(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Dynamic memory clock control."]
    #[inline(always)]
    pub const fn set_cs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Self-refresh request, EMCSREFREQ."]
    #[must_use]
    #[inline(always)]
    pub const fn sr(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Self-refresh request, EMCSREFREQ."]
    #[inline(always)]
    pub const fn set_sr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Memory clock control."]
    #[must_use]
    #[inline(always)]
    pub const fn mmc(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Memory clock control."]
    #[inline(always)]
    pub const fn set_mmc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "SDRAM initialization."]
    #[must_use]
    #[inline(always)]
    pub const fn i(&self) -> u8 {
        let val = (self.0 >> 7usize) & 0x03;
        val as u8
    }
    #[doc = "SDRAM initialization."]
    #[inline(always)]
    pub const fn set_i(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 7usize)) | (((val as u32) & 0x03) << 7usize);
    }
}
impl Default for Dynamiccontrol {
    #[inline(always)]
    fn default() -> Dynamiccontrol {
        Dynamiccontrol(0)
    }
}
impl core::fmt::Debug for Dynamiccontrol {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dynamiccontrol")
            .field("ce", &self.ce())
            .field("cs", &self.cs())
            .field("sr", &self.sr())
            .field("mmc", &self.mmc())
            .field("i", &self.i())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dynamiccontrol {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Dynamiccontrol {{ ce: {=bool:?}, cs: {=bool:?}, sr: {=bool:?}, mmc: {=bool:?}, i: {=u8:?} }}" , self . ce () , self . cs () , self . sr () , self . mmc () , self . i ())
    }
}
#[doc = "Data-in to active command time."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamicdal(pub u32);
impl Dynamicdal {
    #[doc = "Data-in to active command."]
    #[must_use]
    #[inline(always)]
    pub const fn tdal(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Data-in to active command."]
    #[inline(always)]
    pub const fn set_tdal(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Dynamicdal {
    #[inline(always)]
    fn default() -> Dynamicdal {
        Dynamicdal(0)
    }
}
impl core::fmt::Debug for Dynamicdal {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dynamicdal")
            .field("tdal", &self.tdal())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dynamicdal {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dynamicdal {{ tdal: {=u8:?} }}", self.tdal())
    }
}
#[doc = "Time for load mode register to active command."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamicmrd(pub u32);
impl Dynamicmrd {
    #[doc = "Load mode register to active command time."]
    #[must_use]
    #[inline(always)]
    pub const fn tmrd(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Load mode register to active command time."]
    #[inline(always)]
    pub const fn set_tmrd(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Dynamicmrd {
    #[inline(always)]
    fn default() -> Dynamicmrd {
        Dynamicmrd(0)
    }
}
impl core::fmt::Debug for Dynamicmrd {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dynamicmrd")
            .field("tmrd", &self.tmrd())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dynamicmrd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dynamicmrd {{ tmrd: {=u8:?} }}", self.tmrd())
    }
}
#[doc = "Active to precharge command period."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamicras(pub u32);
impl Dynamicras {
    #[doc = "Active to precharge command period."]
    #[must_use]
    #[inline(always)]
    pub const fn tras(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Active to precharge command period."]
    #[inline(always)]
    pub const fn set_tras(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Dynamicras {
    #[inline(always)]
    fn default() -> Dynamicras {
        Dynamicras(0)
    }
}
impl core::fmt::Debug for Dynamicras {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dynamicras")
            .field("tras", &self.tras())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dynamicras {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dynamicras {{ tras: {=u8:?} }}", self.tras())
    }
}
#[doc = "RAS and CAS latencies for EMC_DYCSx."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamicrascas(pub u32);
impl Dynamicrascas {
    #[doc = "RAS latency (active to read/write delay)."]
    #[must_use]
    #[inline(always)]
    pub const fn ras(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x03;
        val as u8
    }
    #[doc = "RAS latency (active to read/write delay)."]
    #[inline(always)]
    pub const fn set_ras(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
    }
    #[doc = "CAS latency."]
    #[must_use]
    #[inline(always)]
    pub const fn cas(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x03;
        val as u8
    }
    #[doc = "CAS latency."]
    #[inline(always)]
    pub const fn set_cas(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 8usize)) | (((val as u32) & 0x03) << 8usize);
    }
}
impl Default for Dynamicrascas {
    #[inline(always)]
    fn default() -> Dynamicrascas {
        Dynamicrascas(0)
    }
}
impl core::fmt::Debug for Dynamicrascas {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dynamicrascas")
            .field("ras", &self.ras())
            .field("cas", &self.cas())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dynamicrascas {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Dynamicrascas {{ ras: {=u8:?}, cas: {=u8:?} }}",
            self.ras(),
            self.cas()
        )
    }
}
#[doc = "Selects the active to active command period."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamicrc(pub u32);
impl Dynamicrc {
    #[doc = "Active to active command period."]
    #[must_use]
    #[inline(always)]
    pub const fn trc(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Active to active command period."]
    #[inline(always)]
    pub const fn set_trc(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
}
impl Default for Dynamicrc {
    #[inline(always)]
    fn default() -> Dynamicrc {
        Dynamicrc(0)
    }
}
impl core::fmt::Debug for Dynamicrc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dynamicrc")
            .field("trc", &self.trc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dynamicrc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dynamicrc {{ trc: {=u8:?} }}", self.trc())
    }
}
#[doc = "Configures dynamic memory read strategy."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamicreadconfig(pub u32);
impl Dynamicreadconfig {
    #[doc = "Read data strategy."]
    #[must_use]
    #[inline(always)]
    pub const fn rd(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x03;
        val as u8
    }
    #[doc = "Read data strategy."]
    #[inline(always)]
    pub const fn set_rd(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
    }
}
impl Default for Dynamicreadconfig {
    #[inline(always)]
    fn default() -> Dynamicreadconfig {
        Dynamicreadconfig(0)
    }
}
impl core::fmt::Debug for Dynamicreadconfig {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dynamicreadconfig")
            .field("rd", &self.rd())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dynamicreadconfig {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dynamicreadconfig {{ rd: {=u8:?} }}", self.rd())
    }
}
#[doc = "Configures dynamic memory refresh."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamicrefresh(pub u32);
impl Dynamicrefresh {
    #[doc = "Refresh timer."]
    #[must_use]
    #[inline(always)]
    pub const fn refresh(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x07ff;
        val as u16
    }
    #[doc = "Refresh timer."]
    #[inline(always)]
    pub const fn set_refresh(&mut self, val: u16) {
        self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
    }
}
impl Default for Dynamicrefresh {
    #[inline(always)]
    fn default() -> Dynamicrefresh {
        Dynamicrefresh(0)
    }
}
impl core::fmt::Debug for Dynamicrefresh {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dynamicrefresh")
            .field("refresh", &self.refresh())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dynamicrefresh {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dynamicrefresh {{ refresh: {=u16:?} }}", self.refresh())
    }
}
#[doc = "Selects the auto-refresh period."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamicrfc(pub u32);
impl Dynamicrfc {
    #[doc = "Auto-refresh period and auto-refresh to active command period."]
    #[must_use]
    #[inline(always)]
    pub const fn trfc(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Auto-refresh period and auto-refresh to active command period."]
    #[inline(always)]
    pub const fn set_trfc(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
}
impl Default for Dynamicrfc {
    #[inline(always)]
    fn default() -> Dynamicrfc {
        Dynamicrfc(0)
    }
}
impl core::fmt::Debug for Dynamicrfc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dynamicrfc")
            .field("trfc", &self.trfc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dynamicrfc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dynamicrfc {{ trfc: {=u8:?} }}", self.trfc())
    }
}
#[doc = "Precharge command period."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamicrp(pub u32);
impl Dynamicrp {
    #[doc = "Precharge command period."]
    #[must_use]
    #[inline(always)]
    pub const fn trp(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Precharge command period."]
    #[inline(always)]
    pub const fn set_trp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Dynamicrp {
    #[inline(always)]
    fn default() -> Dynamicrp {
        Dynamicrp(0)
    }
}
impl core::fmt::Debug for Dynamicrp {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dynamicrp")
            .field("trp", &self.trp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dynamicrp {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dynamicrp {{ trp: {=u8:?} }}", self.trp())
    }
}
#[doc = "Latency for active bank A to active bank B."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamicrrd(pub u32);
impl Dynamicrrd {
    #[doc = "Active bank A to active bank B latency 0x0 - 0xE = n + 1 clock cycles."]
    #[must_use]
    #[inline(always)]
    pub const fn trrd(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Active bank A to active bank B latency 0x0 - 0xE = n + 1 clock cycles."]
    #[inline(always)]
    pub const fn set_trrd(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Dynamicrrd {
    #[inline(always)]
    fn default() -> Dynamicrrd {
        Dynamicrrd(0)
    }
}
impl core::fmt::Debug for Dynamicrrd {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dynamicrrd")
            .field("trrd", &self.trrd())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dynamicrrd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dynamicrrd {{ trrd: {=u8:?} }}", self.trrd())
    }
}
#[doc = "Self-refresh exit time."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamicsrex(pub u32);
impl Dynamicsrex {
    #[doc = "Self-refresh exit time."]
    #[must_use]
    #[inline(always)]
    pub const fn tsrex(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Self-refresh exit time."]
    #[inline(always)]
    pub const fn set_tsrex(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Dynamicsrex {
    #[inline(always)]
    fn default() -> Dynamicsrex {
        Dynamicsrex(0)
    }
}
impl core::fmt::Debug for Dynamicsrex {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dynamicsrex")
            .field("tsrex", &self.tsrex())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dynamicsrex {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dynamicsrex {{ tsrex: {=u8:?} }}", self.tsrex())
    }
}
#[doc = "Write recovery time."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamicwr(pub u32);
impl Dynamicwr {
    #[doc = "Write recovery time."]
    #[must_use]
    #[inline(always)]
    pub const fn twr(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Write recovery time."]
    #[inline(always)]
    pub const fn set_twr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Dynamicwr {
    #[inline(always)]
    fn default() -> Dynamicwr {
        Dynamicwr(0)
    }
}
impl core::fmt::Debug for Dynamicwr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dynamicwr")
            .field("twr", &self.twr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dynamicwr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dynamicwr {{ twr: {=u8:?} }}", self.twr())
    }
}
#[doc = "Time for exit self-refresh to active command."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamicxsr(pub u32);
impl Dynamicxsr {
    #[doc = "Exit self-refresh to active command time."]
    #[must_use]
    #[inline(always)]
    pub const fn txsr(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Exit self-refresh to active command time."]
    #[inline(always)]
    pub const fn set_txsr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
}
impl Default for Dynamicxsr {
    #[inline(always)]
    fn default() -> Dynamicxsr {
        Dynamicxsr(0)
    }
}
impl core::fmt::Debug for Dynamicxsr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dynamicxsr")
            .field("txsr", &self.txsr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dynamicxsr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dynamicxsr {{ txsr: {=u8:?} }}", self.txsr())
    }
}
#[doc = "Configuration for EMC_CSx."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Staticconfig(pub u32);
impl Staticconfig {
    #[doc = "Memory width."]
    #[must_use]
    #[inline(always)]
    pub const fn mw(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x03;
        val as u8
    }
    #[doc = "Memory width."]
    #[inline(always)]
    pub const fn set_mw(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
    }
    #[doc = "Page mode."]
    #[must_use]
    #[inline(always)]
    pub const fn pm(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Page mode."]
    #[inline(always)]
    pub const fn set_pm(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Chip select polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn pc(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Chip select polarity."]
    #[inline(always)]
    pub const fn set_pc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Byte lane state."]
    #[must_use]
    #[inline(always)]
    pub const fn pb(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Byte lane state."]
    #[inline(always)]
    pub const fn set_pb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Extended wait (EW) uses the EMCStaticExtendedWait register to time both the read and write transfers rather than the EMCStaticWaitRd and EMCStaticWaitWr registers."]
    #[must_use]
    #[inline(always)]
    pub const fn ew(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Extended wait (EW) uses the EMCStaticExtendedWait register to time both the read and write transfers rather than the EMCStaticWaitRd and EMCStaticWaitWr registers."]
    #[inline(always)]
    pub const fn set_ew(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Buffer enable \\[2\\]."]
    #[must_use]
    #[inline(always)]
    pub const fn b(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Buffer enable \\[2\\]."]
    #[inline(always)]
    pub const fn set_b(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Write protect."]
    #[must_use]
    #[inline(always)]
    pub const fn p(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Write protect."]
    #[inline(always)]
    pub const fn set_p(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
}
impl Default for Staticconfig {
    #[inline(always)]
    fn default() -> Staticconfig {
        Staticconfig(0)
    }
}
impl core::fmt::Debug for Staticconfig {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Staticconfig")
            .field("mw", &self.mw())
            .field("pm", &self.pm())
            .field("pc", &self.pc())
            .field("pb", &self.pb())
            .field("ew", &self.ew())
            .field("b", &self.b())
            .field("p", &self.p())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Staticconfig {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Staticconfig {{ mw: {=u8:?}, pm: {=bool:?}, pc: {=bool:?}, pb: {=bool:?}, ew: {=bool:?}, b: {=bool:?}, p: {=bool:?} }}" , self . mw () , self . pm () , self . pc () , self . pb () , self . ew () , self . b () , self . p ())
    }
}
#[doc = "Time for long static memory read and write transfers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Staticextendedwait(pub u32);
impl Staticextendedwait {
    #[doc = "Extended wait time out."]
    #[must_use]
    #[inline(always)]
    pub const fn extendedwait(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x03ff;
        val as u16
    }
    #[doc = "Extended wait time out."]
    #[inline(always)]
    pub const fn set_extendedwait(&mut self, val: u16) {
        self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
    }
}
impl Default for Staticextendedwait {
    #[inline(always)]
    fn default() -> Staticextendedwait {
        Staticextendedwait(0)
    }
}
impl core::fmt::Debug for Staticextendedwait {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Staticextendedwait")
            .field("extendedwait", &self.extendedwait())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Staticextendedwait {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Staticextendedwait {{ extendedwait: {=u16:?} }}",
            self.extendedwait()
        )
    }
}
#[doc = "Delay from EMC_CSx or address change, whichever is later, to output enable."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Staticwaitoen(pub u32);
impl Staticwaitoen {
    #[doc = "Wait output enable."]
    #[must_use]
    #[inline(always)]
    pub const fn waitoen(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Wait output enable."]
    #[inline(always)]
    pub const fn set_waitoen(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Staticwaitoen {
    #[inline(always)]
    fn default() -> Staticwaitoen {
        Staticwaitoen(0)
    }
}
impl core::fmt::Debug for Staticwaitoen {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Staticwaitoen")
            .field("waitoen", &self.waitoen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Staticwaitoen {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Staticwaitoen {{ waitoen: {=u8:?} }}", self.waitoen())
    }
}
#[doc = "Delay for asynchronous page mode sequential accesses for EMC_CSx."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Staticwaitpage(pub u32);
impl Staticwaitpage {
    #[doc = "Asynchronous page mode read after the first read wait states."]
    #[must_use]
    #[inline(always)]
    pub const fn waitpage(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Asynchronous page mode read after the first read wait states."]
    #[inline(always)]
    pub const fn set_waitpage(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
}
impl Default for Staticwaitpage {
    #[inline(always)]
    fn default() -> Staticwaitpage {
        Staticwaitpage(0)
    }
}
impl core::fmt::Debug for Staticwaitpage {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Staticwaitpage")
            .field("waitpage", &self.waitpage())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Staticwaitpage {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Staticwaitpage {{ waitpage: {=u8:?} }}", self.waitpage())
    }
}
#[doc = "Delay from EMC_CSx to a read access."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Staticwaitrd(pub u32);
impl Staticwaitrd {
    #[doc = "."]
    #[must_use]
    #[inline(always)]
    pub const fn waitrd(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "."]
    #[inline(always)]
    pub const fn set_waitrd(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
}
impl Default for Staticwaitrd {
    #[inline(always)]
    fn default() -> Staticwaitrd {
        Staticwaitrd(0)
    }
}
impl core::fmt::Debug for Staticwaitrd {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Staticwaitrd")
            .field("waitrd", &self.waitrd())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Staticwaitrd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Staticwaitrd {{ waitrd: {=u8:?} }}", self.waitrd())
    }
}
#[doc = "Number of bus turnaround cycles EMC_CSx."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Staticwaitturn(pub u32);
impl Staticwaitturn {
    #[doc = "Bus turn-around cycles."]
    #[must_use]
    #[inline(always)]
    pub const fn waitturn(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Bus turn-around cycles."]
    #[inline(always)]
    pub const fn set_waitturn(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Staticwaitturn {
    #[inline(always)]
    fn default() -> Staticwaitturn {
        Staticwaitturn(0)
    }
}
impl core::fmt::Debug for Staticwaitturn {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Staticwaitturn")
            .field("waitturn", &self.waitturn())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Staticwaitturn {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Staticwaitturn {{ waitturn: {=u8:?} }}", self.waitturn())
    }
}
#[doc = "Delay from EMC_CSx to write enable."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Staticwaitwen(pub u32);
impl Staticwaitwen {
    #[doc = "Wait write enable."]
    #[must_use]
    #[inline(always)]
    pub const fn waitwen(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Wait write enable."]
    #[inline(always)]
    pub const fn set_waitwen(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Staticwaitwen {
    #[inline(always)]
    fn default() -> Staticwaitwen {
        Staticwaitwen(0)
    }
}
impl core::fmt::Debug for Staticwaitwen {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Staticwaitwen")
            .field("waitwen", &self.waitwen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Staticwaitwen {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Staticwaitwen {{ waitwen: {=u8:?} }}", self.waitwen())
    }
}
#[doc = "Delay from EMC_CSx to a write access."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Staticwaitwr(pub u32);
impl Staticwaitwr {
    #[doc = "Write wait states."]
    #[must_use]
    #[inline(always)]
    pub const fn waitwr(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Write wait states."]
    #[inline(always)]
    pub const fn set_waitwr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
}
impl Default for Staticwaitwr {
    #[inline(always)]
    fn default() -> Staticwaitwr {
        Staticwaitwr(0)
    }
}
impl core::fmt::Debug for Staticwaitwr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Staticwaitwr")
            .field("waitwr", &self.waitwr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Staticwaitwr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Staticwaitwr {{ waitwr: {=u8:?} }}", self.waitwr())
    }
}
#[doc = "Provides EMC status information."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status(pub u32);
impl Status {
    #[doc = "Busy."]
    #[must_use]
    #[inline(always)]
    pub const fn b(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Busy."]
    #[inline(always)]
    pub const fn set_b(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Write buffer status."]
    #[must_use]
    #[inline(always)]
    pub const fn s(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Write buffer status."]
    #[inline(always)]
    pub const fn set_s(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Self-refresh acknowledge."]
    #[must_use]
    #[inline(always)]
    pub const fn sa(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Self-refresh acknowledge."]
    #[inline(always)]
    pub const fn set_sa(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Status {
    #[inline(always)]
    fn default() -> Status {
        Status(0)
    }
}
impl core::fmt::Debug for Status {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Status")
            .field("b", &self.b())
            .field("s", &self.s())
            .field("sa", &self.sa())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Status {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Status {{ b: {=bool:?}, s: {=bool:?}, sa: {=bool:?} }}",
            self.b(),
            self.s(),
            self.sa()
        )
    }
}
