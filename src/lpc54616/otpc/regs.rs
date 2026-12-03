#[doc = "ECRP options (fuses start at 0; a 1 is permanent)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ecrp(pub u32);
impl Ecrp {
    #[doc = "SWD disable, low bit; it has no effect: SWD is disabled when swd_disable_h is set (UM10912 table 1049)."]
    #[must_use]
    #[inline(always)]
    pub const fn swd_disable_l(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "SWD disable, low bit; it has no effect: SWD is disabled when swd_disable_h is set (UM10912 table 1049)."]
    #[inline(always)]
    pub const fn set_swd_disable_l(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Disable mass erase from ISP and the debug mailbox."]
    #[must_use]
    #[inline(always)]
    pub const fn crp_mass_erase_disable(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Disable mass erase from ISP and the debug mailbox."]
    #[inline(always)]
    pub const fn set_crp_mass_erase_disable(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Check ECRP in the IAP functions."]
    #[must_use]
    #[inline(always)]
    pub const fn iap_protection_enable(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Check ECRP in the IAP functions."]
    #[inline(always)]
    pub const fn set_iap_protection_enable(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Disable ISP entry with the ISP pin."]
    #[must_use]
    #[inline(always)]
    pub const fn crp_isp_disable_pin(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Disable ISP entry with the ISP pin."]
    #[inline(always)]
    pub const fn set_crp_isp_disable_pin(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Disable re-invoking ISP through IAP."]
    #[must_use]
    #[inline(always)]
    pub const fn crp_isp_disable_iap(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Disable re-invoking ISP through IAP."]
    #[inline(always)]
    pub const fn set_crp_isp_disable_iap(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "How a flash ECRP field of 0 is read: false = lowest protection (everything allowed), true = highest (SWD, ISP, IAP, write and erase restricted)."]
    #[must_use]
    #[inline(always)]
    pub const fn crp_allow_zero(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "How a flash ECRP field of 0 is read: false = lowest protection (everything allowed), true = highest (SWD, ISP, IAP, write and erase restricted)."]
    #[inline(always)]
    pub const fn set_crp_allow_zero(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Disable SWD."]
    #[must_use]
    #[inline(always)]
    pub const fn swd_disable_h(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Disable SWD."]
    #[inline(always)]
    pub const fn set_swd_disable_h(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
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
            .field("swd_disable_l", &self.swd_disable_l())
            .field("crp_mass_erase_disable", &self.crp_mass_erase_disable())
            .field("iap_protection_enable", &self.iap_protection_enable())
            .field("crp_isp_disable_pin", &self.crp_isp_disable_pin())
            .field("crp_isp_disable_iap", &self.crp_isp_disable_iap())
            .field("crp_allow_zero", &self.crp_allow_zero())
            .field("swd_disable_h", &self.swd_disable_h())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ecrp {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ecrp {{ swd_disable_l: {=bool:?}, crp_mass_erase_disable: {=bool:?}, iap_protection_enable: {=bool:?}, crp_isp_disable_pin: {=bool:?}, crp_isp_disable_iap: {=bool:?}, crp_allow_zero: {=bool:?}, swd_disable_h: {=bool:?} }}" , self . swd_disable_l () , self . crp_mass_erase_disable () , self . iap_protection_enable () , self . crp_isp_disable_pin () , self . crp_isp_disable_iap () , self . crp_allow_zero () , self . swd_disable_h ())
    }
}
