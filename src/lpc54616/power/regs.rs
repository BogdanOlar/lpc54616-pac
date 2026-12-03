#[doc = "Voltage domain status, two bits per domain VD(n+1), n = 0..5. The SDK documents only vd_ok_load(2) (VD3) and vd_ok_load(4) (VD5); the pattern for the other domains is inferred from the board."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MregVdok(pub u32);
impl MregVdok {
    #[doc = "Domain VD(n+1) status (meaning undocumented; clears with vd_ok_load(n) when the domain is powered down)."]
    #[must_use]
    #[inline(always)]
    pub const fn vd_ok(&self, n: usize) -> bool {
        assert!(n < 6usize);
        let offs = 0usize + n * 2usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Domain VD(n+1) status (meaning undocumented; clears with vd_ok_load(n) when the domain is powered down)."]
    #[inline(always)]
    pub const fn set_vd_ok(&mut self, n: usize, val: bool) {
        assert!(n < 6usize);
        let offs = 0usize + n * 2usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Domain VD(n+1) powered and ready for load (SDK VDn_OK_LOAD)."]
    #[must_use]
    #[inline(always)]
    pub const fn vd_ok_load(&self, n: usize) -> bool {
        assert!(n < 6usize);
        let offs = 1usize + n * 2usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Domain VD(n+1) powered and ready for load (SDK VDn_OK_LOAD)."]
    #[inline(always)]
    pub const fn set_vd_ok_load(&mut self, n: usize, val: bool) {
        assert!(n < 6usize);
        let offs = 1usize + n * 2usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for MregVdok {
    #[inline(always)]
    fn default() -> MregVdok {
        MregVdok(0)
    }
}
impl core::fmt::Debug for MregVdok {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MregVdok")
            .field("vd_ok[0]", &self.vd_ok(0usize))
            .field("vd_ok[1]", &self.vd_ok(1usize))
            .field("vd_ok[2]", &self.vd_ok(2usize))
            .field("vd_ok[3]", &self.vd_ok(3usize))
            .field("vd_ok[4]", &self.vd_ok(4usize))
            .field("vd_ok[5]", &self.vd_ok(5usize))
            .field("vd_ok_load[0]", &self.vd_ok_load(0usize))
            .field("vd_ok_load[1]", &self.vd_ok_load(1usize))
            .field("vd_ok_load[2]", &self.vd_ok_load(2usize))
            .field("vd_ok_load[3]", &self.vd_ok_load(3usize))
            .field("vd_ok_load[4]", &self.vd_ok_load(4usize))
            .field("vd_ok_load[5]", &self.vd_ok_load(5usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MregVdok {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MregVdok {{ vd_ok[0]: {=bool:?}, vd_ok[1]: {=bool:?}, vd_ok[2]: {=bool:?}, vd_ok[3]: {=bool:?}, vd_ok[4]: {=bool:?}, vd_ok[5]: {=bool:?}, vd_ok_load[0]: {=bool:?}, vd_ok_load[1]: {=bool:?}, vd_ok_load[2]: {=bool:?}, vd_ok_load[3]: {=bool:?}, vd_ok_load[4]: {=bool:?}, vd_ok_load[5]: {=bool:?} }}" , self . vd_ok (0usize) , self . vd_ok (1usize) , self . vd_ok (2usize) , self . vd_ok (3usize) , self . vd_ok (4usize) , self . vd_ok (5usize) , self . vd_ok_load (0usize) , self . vd_ok_load (1usize) , self . vd_ok_load (2usize) , self . vd_ok_load (3usize) , self . vd_ok_load (4usize) , self . vd_ok_load (5usize))
    }
}
#[doc = "Power switch acknowledge, one bit per memory bank (PDRUNCFG0 bit - 10). Other set bits (1, 2, 8, 11 after reset) are undocumented."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pwrswack(pub u32);
impl Pwrswack {
    #[doc = "SRAMX powered (PDRUNCFG0.pden_sramx)."]
    #[must_use]
    #[inline(always)]
    pub const fn sramx(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "SRAMX powered (PDRUNCFG0.pden_sramx)."]
    #[inline(always)]
    pub const fn set_sramx(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "SRAM0 powered (PDRUNCFG0.pden_sram0)."]
    #[must_use]
    #[inline(always)]
    pub const fn sram0(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "SRAM0 powered (PDRUNCFG0.pden_sram0)."]
    #[inline(always)]
    pub const fn set_sram0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "SRAM1/2/3 powered (PDRUNCFG0.pden_sram1_2_3)."]
    #[must_use]
    #[inline(always)]
    pub const fn sram1_2_3(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "SRAM1/2/3 powered (PDRUNCFG0.pden_sram1_2_3)."]
    #[inline(always)]
    pub const fn set_sram1_2_3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "USB RAM powered (PDRUNCFG0.pden_usb_ram)."]
    #[must_use]
    #[inline(always)]
    pub const fn usb_ram(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "USB RAM powered (PDRUNCFG0.pden_usb_ram)."]
    #[inline(always)]
    pub const fn set_usb_ram(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Boot ROM powered (PDRUNCFG0.pden_rom)."]
    #[must_use]
    #[inline(always)]
    pub const fn rom(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Boot ROM powered (PDRUNCFG0.pden_rom)."]
    #[inline(always)]
    pub const fn set_rom(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Pwrswack {
    #[inline(always)]
    fn default() -> Pwrswack {
        Pwrswack(0)
    }
}
impl core::fmt::Debug for Pwrswack {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pwrswack")
            .field("sramx", &self.sramx())
            .field("sram0", &self.sram0())
            .field("sram1_2_3", &self.sram1_2_3())
            .field("usb_ram", &self.usb_ram())
            .field("rom", &self.rom())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pwrswack {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Pwrswack {{ sramx: {=bool:?}, sram0: {=bool:?}, sram1_2_3: {=bool:?}, usb_ram: {=bool:?}, rom: {=bool:?} }}" , self . sramx () , self . sram0 () , self . sram1_2_3 () , self . usb_ram () , self . rom ())
    }
}
#[doc = "Domain voltage."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Vdctrl(pub u32);
impl Vdctrl {
    #[doc = "Normal-mode voltage level."]
    #[must_use]
    #[inline(always)]
    pub const fn level(&self) -> super::vals::VoltageLevel {
        let val = (self.0 >> 0usize) & 0x0f;
        super::vals::VoltageLevel::from_bits(val as u8)
    }
    #[doc = "Normal-mode voltage level."]
    #[inline(always)]
    pub const fn set_level(&mut self, val: super::vals::VoltageLevel) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
    }
}
impl Default for Vdctrl {
    #[inline(always)]
    fn default() -> Vdctrl {
        Vdctrl(0)
    }
}
impl core::fmt::Debug for Vdctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Vdctrl")
            .field("level", &self.level())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Vdctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Vdctrl {{ level: {:?} }}", self.level())
    }
}
