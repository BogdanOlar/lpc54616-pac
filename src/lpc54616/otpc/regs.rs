#[doc = "ECRP options."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ecrp(pub u32);
impl Ecrp {
    #[doc = "Disable or enable CRP mass erase."]
    #[must_use]
    #[inline(always)]
    pub const fn crp_mass_erase_disable(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Disable or enable CRP mass erase."]
    #[inline(always)]
    pub const fn set_crp_mass_erase_disable(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "This bit controls the ability to enable checking for ECRP in IAP functions."]
    #[must_use]
    #[inline(always)]
    pub const fn iap_protection_enable(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "This bit controls the ability to enable checking for ECRP in IAP functions."]
    #[inline(always)]
    pub const fn set_iap_protection_enable(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "This bit controls the ability to enter ISP mode using the ISP pin."]
    #[must_use]
    #[inline(always)]
    pub const fn crp_isp_disable_pin(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "This bit controls the ability to enter ISP mode using the ISP pin."]
    #[inline(always)]
    pub const fn set_crp_isp_disable_pin(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "This bit controls the ability to re-invoke ISP using IAP routines."]
    #[must_use]
    #[inline(always)]
    pub const fn crp_isp_disable_iap(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "This bit controls the ability to re-invoke ISP using IAP routines."]
    #[inline(always)]
    pub const fn set_crp_isp_disable_iap(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "This bit controls how 0 is treated when read as a ECRP value.."]
    #[must_use]
    #[inline(always)]
    pub const fn crp_allow_zero(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "This bit controls how 0 is treated when read as a ECRP value.."]
    #[inline(always)]
    pub const fn set_crp_allow_zero(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "0 => Enable SWD/JTAG; 1 => Disable SWD/JTAG.."]
    #[must_use]
    #[inline(always)]
    pub const fn jtag_disable(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "0 => Enable SWD/JTAG; 1 => Disable SWD/JTAG.."]
    #[inline(always)]
    pub const fn set_jtag_disable(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Ecrp {
    #[inline(always)]
    fn default() -> Ecrp {
        Ecrp(0)
    }
}
impl core::fmt::Debug for Ecrp {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ecrp")
            .field("crp_mass_erase_disable", &self.crp_mass_erase_disable())
            .field("iap_protection_enable", &self.iap_protection_enable())
            .field("crp_isp_disable_pin", &self.crp_isp_disable_pin())
            .field("crp_isp_disable_iap", &self.crp_isp_disable_iap())
            .field("crp_allow_zero", &self.crp_allow_zero())
            .field("jtag_disable", &self.jtag_disable())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ecrp {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ecrp {{ crp_mass_erase_disable: {=bool:?}, iap_protection_enable: {=bool:?}, crp_isp_disable_pin: {=bool:?}, crp_isp_disable_iap: {=bool:?}, crp_allow_zero: {=bool:?}, jtag_disable: {=bool:?} }}" , self . crp_mass_erase_disable () , self . iap_protection_enable () , self . crp_isp_disable_pin () , self . crp_isp_disable_iap () , self . crp_allow_zero () , self . jtag_disable ())
    }
}
