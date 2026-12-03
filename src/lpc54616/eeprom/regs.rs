#[doc = "Automatic erase/program."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Autoprog(pub u32);
impl Autoprog {
    #[doc = "Automatic erase/program mode."]
    #[must_use]
    #[inline(always)]
    pub const fn autoprog(&self) -> super::vals::Autoprog {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Autoprog::from_bits(val as u8)
    }
    #[doc = "Automatic erase/program mode."]
    #[inline(always)]
    pub const fn set_autoprog(&mut self, val: super::vals::Autoprog) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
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
        defmt::write!(f, "Autoprog {{ autoprog: {:?} }}", self.autoprog())
    }
}
#[doc = "Clock divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clkdiv(pub u32);
impl Clkdiv {
    #[doc = "Divider minus 1: the EEPROM clock is the system clock / (clkdiv + 1)."]
    #[must_use]
    #[inline(always)]
    pub const fn clkdiv(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Divider minus 1: the EEPROM clock is the system clock / (clkdiv + 1)."]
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
#[doc = "Command."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cmd(pub u32);
impl Cmd {
    #[doc = "Command."]
    #[must_use]
    #[inline(always)]
    pub const fn cmd(&self) -> super::vals::Cmd {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::Cmd::from_bits(val as u8)
    }
    #[doc = "Command."]
    #[inline(always)]
    pub const fn set_cmd(&mut self, val: super::vals::Cmd) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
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
        defmt::write!(f, "Cmd {{ cmd: {:?} }}", self.cmd())
    }
}
#[doc = "EEPROM interrupts."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Int(pub u32);
impl Int {
    #[doc = "Erase/program operation finished."]
    #[must_use]
    #[inline(always)]
    pub const fn prog_done(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Erase/program operation finished."]
    #[inline(always)]
    pub const fn set_prog_done(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Int {
    #[inline(always)]
    fn default() -> Int {
        Int(0)
    }
}
impl core::fmt::Debug for Int {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Int")
            .field("prog_done", &self.prog_done())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Int {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Int {{ prog_done: {=bool:?} }}", self.prog_done())
    }
}
#[doc = "Power-down."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pwrdwn(pub u32);
impl Pwrdwn {
    #[doc = "Power down the EEPROM."]
    #[must_use]
    #[inline(always)]
    pub const fn pwrdwn(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Power down the EEPROM."]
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
