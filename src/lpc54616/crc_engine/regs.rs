#[doc = "CRC mode."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mode(pub u32);
impl Mode {
    #[doc = "Polynomial."]
    #[must_use]
    #[inline(always)]
    pub const fn crc_poly(&self) -> super::vals::CrcPoly {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::CrcPoly::from_bits(val as u8)
    }
    #[doc = "Polynomial."]
    #[inline(always)]
    pub const fn set_crc_poly(&mut self, val: super::vals::CrcPoly) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "Reverse the bit order of each data byte."]
    #[must_use]
    #[inline(always)]
    pub const fn bit_rvs_wr(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Reverse the bit order of each data byte."]
    #[inline(always)]
    pub const fn set_bit_rvs_wr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Complement the data."]
    #[must_use]
    #[inline(always)]
    pub const fn cmpl_wr(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Complement the data."]
    #[inline(always)]
    pub const fn set_cmpl_wr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Reverse the bit order of the sum."]
    #[must_use]
    #[inline(always)]
    pub const fn bit_rvs_sum(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Reverse the bit order of the sum."]
    #[inline(always)]
    pub const fn set_bit_rvs_sum(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Complement the sum."]
    #[must_use]
    #[inline(always)]
    pub const fn cmpl_sum(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Complement the sum."]
    #[inline(always)]
    pub const fn set_cmpl_sum(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
}
impl Default for Mode {
    #[inline(always)]
    fn default() -> Mode {
        Mode(0)
    }
}
impl core::fmt::Debug for Mode {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mode")
            .field("crc_poly", &self.crc_poly())
            .field("bit_rvs_wr", &self.bit_rvs_wr())
            .field("cmpl_wr", &self.cmpl_wr())
            .field("bit_rvs_sum", &self.bit_rvs_sum())
            .field("cmpl_sum", &self.cmpl_sum())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mode {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Mode {{ crc_poly: {:?}, bit_rvs_wr: {=bool:?}, cmpl_wr: {=bool:?}, bit_rvs_sum: {=bool:?}, cmpl_sum: {=bool:?} }}" , self . crc_poly () , self . bit_rvs_wr () , self . cmpl_wr () , self . bit_rvs_sum () , self . cmpl_sum ())
    }
}
