#[doc = "EEPROM auto programming register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Autoprog(pub u32);
impl Autoprog {
    #[doc = "Auto programming mode: 00 = auto programming off 01 = erase/program cycle is triggered after 1 word is written 10 = erase/program cycle is triggered after a write to AHB address ending with."]
    #[must_use]
    #[inline(always)]
    pub const fn autoprog(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x03;
        val as u8
    }
    #[doc = "Auto programming mode: 00 = auto programming off 01 = erase/program cycle is triggered after 1 word is written 10 = erase/program cycle is triggered after a write to AHB address ending with."]
    #[inline(always)]
    pub const fn set_autoprog(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
    }
}
impl Default for Autoprog {
    #[inline(always)]
    fn default() -> Autoprog {
        Autoprog(0)
    }
}
impl core::fmt::Debug for Autoprog {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Autoprog")
            .field("autoprog", &self.autoprog())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Autoprog {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Autoprog {{ autoprog: {=u8:?} }}", self.autoprog())
    }
}
#[doc = "EEPROM clock divider register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clkdiv(pub u32);
impl Clkdiv {
    #[doc = "Division factor (minus 1 encoded)."]
    #[must_use]
    #[inline(always)]
    pub const fn clkdiv(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Division factor (minus 1 encoded)."]
    #[inline(always)]
    pub const fn set_clkdiv(&mut self, val: u16) {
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
            .field("clkdiv", &self.clkdiv())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clkdiv {{ clkdiv: {=u16:?} }}", self.clkdiv())
    }
}
#[doc = "EEPROM command register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cmd(pub u32);
impl Cmd {
    #[doc = "Command."]
    #[must_use]
    #[inline(always)]
    pub const fn cmd(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x07;
        val as u8
    }
    #[doc = "Command."]
    #[inline(always)]
    pub const fn set_cmd(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
    }
}
impl Default for Cmd {
    #[inline(always)]
    fn default() -> Cmd {
        Cmd(0)
    }
}
impl core::fmt::Debug for Cmd {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cmd").field("cmd", &self.cmd()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cmd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Cmd {{ cmd: {=u8:?} }}", self.cmd())
    }
}
#[doc = "EEPROM interrupt enable."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Inten(pub u32);
impl Inten {
    #[doc = "EEPROM program operation finished interrupt enable bit."]
    #[must_use]
    #[inline(always)]
    pub const fn ee_prog_done(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "EEPROM program operation finished interrupt enable bit."]
    #[inline(always)]
    pub const fn set_ee_prog_done(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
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
            .field("ee_prog_done", &self.ee_prog_done())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Inten {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Inten {{ ee_prog_done: {=bool:?} }}",
            self.ee_prog_done()
        )
    }
}
#[doc = "EEPROM interrupt enable clear."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intenclr(pub u32);
impl Intenclr {
    #[doc = "Clear program operation finished interrupt enable bit for EEPROM."]
    #[must_use]
    #[inline(always)]
    pub const fn prog_clr_en(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Clear program operation finished interrupt enable bit for EEPROM."]
    #[inline(always)]
    pub const fn set_prog_clr_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Intenclr {
    #[inline(always)]
    fn default() -> Intenclr {
        Intenclr(0)
    }
}
impl core::fmt::Debug for Intenclr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Intenclr")
            .field("prog_clr_en", &self.prog_clr_en())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Intenclr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Intenclr {{ prog_clr_en: {=bool:?} }}",
            self.prog_clr_en()
        )
    }
}
#[doc = "EEPROM interrupt enable set."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intenset(pub u32);
impl Intenset {
    #[doc = "Set program operation finished interrupt enable bit for EEPROM device 1."]
    #[must_use]
    #[inline(always)]
    pub const fn prog_set_en(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Set program operation finished interrupt enable bit for EEPROM device 1."]
    #[inline(always)]
    pub const fn set_prog_set_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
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
            .field("prog_set_en", &self.prog_set_en())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Intenset {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Intenset {{ prog_set_en: {=bool:?} }}",
            self.prog_set_en()
        )
    }
}
#[doc = "EEPROM interrupt status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intstat(pub u32);
impl Intstat {
    #[doc = "EEPROM program operation finished interrupt status bit."]
    #[must_use]
    #[inline(always)]
    pub const fn end_of_prog(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "EEPROM program operation finished interrupt status bit."]
    #[inline(always)]
    pub const fn set_end_of_prog(&mut self, val: bool) {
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
            .field("end_of_prog", &self.end_of_prog())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Intstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Intstat {{ end_of_prog: {=bool:?} }}",
            self.end_of_prog()
        )
    }
}
#[doc = "EEPROM interrupt status clear."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intstatclr(pub u32);
impl Intstatclr {
    #[doc = "Clear program operation finished interrupt status bit for EEPROM device."]
    #[must_use]
    #[inline(always)]
    pub const fn prog_clr_st(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Clear program operation finished interrupt status bit for EEPROM device."]
    #[inline(always)]
    pub const fn set_prog_clr_st(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Intstatclr {
    #[inline(always)]
    fn default() -> Intstatclr {
        Intstatclr(0)
    }
}
impl core::fmt::Debug for Intstatclr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Intstatclr")
            .field("prog_clr_st", &self.prog_clr_st())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Intstatclr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Intstatclr {{ prog_clr_st: {=bool:?} }}",
            self.prog_clr_st()
        )
    }
}
#[doc = "EEPROM interrupt status set."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intstatset(pub u32);
impl Intstatset {
    #[doc = "Set program operation finished interrupt status bit for EEPROM device."]
    #[must_use]
    #[inline(always)]
    pub const fn prog_set_st(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Set program operation finished interrupt status bit for EEPROM device."]
    #[inline(always)]
    pub const fn set_prog_set_st(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Intstatset {
    #[inline(always)]
    fn default() -> Intstatset {
        Intstatset(0)
    }
}
impl core::fmt::Debug for Intstatset {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Intstatset")
            .field("prog_set_st", &self.prog_set_st())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Intstatset {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Intstatset {{ prog_set_st: {=bool:?} }}",
            self.prog_set_st()
        )
    }
}
#[doc = "EEPROM power-down register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pwrdwn(pub u32);
impl Pwrdwn {
    #[doc = "Power down mode bit."]
    #[must_use]
    #[inline(always)]
    pub const fn pwrdwn(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Power down mode bit."]
    #[inline(always)]
    pub const fn set_pwrdwn(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
}
impl Default for Pwrdwn {
    #[inline(always)]
    fn default() -> Pwrdwn {
        Pwrdwn(0)
    }
}
impl core::fmt::Debug for Pwrdwn {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pwrdwn")
            .field("pwrdwn", &self.pwrdwn())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pwrdwn {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Pwrdwn {{ pwrdwn: {=bool:?} }}", self.pwrdwn())
    }
}
#[doc = "EEPROM read wait state register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rwstate(pub u32);
impl Rwstate {
    #[doc = "Wait states 2 (minus 1 encoded)."]
    #[must_use]
    #[inline(always)]
    pub const fn rphase2(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Wait states 2 (minus 1 encoded)."]
    #[inline(always)]
    pub const fn set_rphase2(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Wait states 1 (minus 1 encoded)."]
    #[must_use]
    #[inline(always)]
    pub const fn rphase1(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0xff;
        val as u8
    }
    #[doc = "Wait states 1 (minus 1 encoded)."]
    #[inline(always)]
    pub const fn set_rphase1(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
    }
}
impl Default for Rwstate {
    #[inline(always)]
    fn default() -> Rwstate {
        Rwstate(0)
    }
}
impl core::fmt::Debug for Rwstate {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rwstate")
            .field("rphase2", &self.rphase2())
            .field("rphase1", &self.rphase1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rwstate {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Rwstate {{ rphase2: {=u8:?}, rphase1: {=u8:?} }}",
            self.rphase2(),
            self.rphase1()
        )
    }
}
#[doc = "EEPROM wait state register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Wstate(pub u32);
impl Wstate {
    #[doc = "Wait states for phase 3 (minus 1 encoded)."]
    #[must_use]
    #[inline(always)]
    pub const fn phase3(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Wait states for phase 3 (minus 1 encoded)."]
    #[inline(always)]
    pub const fn set_phase3(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Wait states for phase 2 (minus 1 encoded)."]
    #[must_use]
    #[inline(always)]
    pub const fn phase2(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0xff;
        val as u8
    }
    #[doc = "Wait states for phase 2 (minus 1 encoded)."]
    #[inline(always)]
    pub const fn set_phase2(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
    }
    #[doc = "Wait states for phase 1 (minus 1 encoded)."]
    #[must_use]
    #[inline(always)]
    pub const fn phase1(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0xff;
        val as u8
    }
    #[doc = "Wait states for phase 1 (minus 1 encoded)."]
    #[inline(always)]
    pub const fn set_phase1(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
    }
    #[doc = "Lock timing parameters for write, erase and program operation 0 = WSTATE and CLKDIV registers have R/W access 1 = WSTATE and CLKDIV registers have R only access."]
    #[must_use]
    #[inline(always)]
    pub const fn lck_parwep(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Lock timing parameters for write, erase and program operation 0 = WSTATE and CLKDIV registers have R/W access 1 = WSTATE and CLKDIV registers have R only access."]
    #[inline(always)]
    pub const fn set_lck_parwep(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Wstate {
    #[inline(always)]
    fn default() -> Wstate {
        Wstate(0)
    }
}
impl core::fmt::Debug for Wstate {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Wstate")
            .field("phase3", &self.phase3())
            .field("phase2", &self.phase2())
            .field("phase1", &self.phase1())
            .field("lck_parwep", &self.lck_parwep())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Wstate {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Wstate {{ phase3: {=u8:?}, phase2: {=u8:?}, phase1: {=u8:?}, lck_parwep: {=bool:?} }}",
            self.phase3(),
            self.phase2(),
            self.phase1(),
            self.lck_parwep()
        )
    }
}
