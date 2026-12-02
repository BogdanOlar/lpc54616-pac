#[doc = "CRC mode register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mode(pub u32);
impl Mode {
    #[doc = "CRC polynomial: 1X = CRC-32 polynomial 01 = CRC-16 polynomial 00 = CRC-CCITT polynomial."]
    #[must_use]
    #[inline(always)]
    pub const fn crc_poly(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x03;
        val as u8
    }
    #[doc = "CRC polynomial: 1X = CRC-32 polynomial 01 = CRC-16 polynomial 00 = CRC-CCITT polynomial."]
    #[inline(always)]
    pub const fn set_crc_poly(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
    }
    #[doc = "Data bit order: 1 = Bit order reverse for CRC_WR_DATA (per byte) 0 = No bit order reverse for CRC_WR_DATA (per byte)."]
    #[must_use]
    #[inline(always)]
    pub const fn bit_rvs_wr(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Data bit order: 1 = Bit order reverse for CRC_WR_DATA (per byte) 0 = No bit order reverse for CRC_WR_DATA (per byte)."]
    #[inline(always)]
    pub const fn set_bit_rvs_wr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Data complement: 1 = 1's complement for CRC_WR_DATA 0 = No 1's complement for CRC_WR_DATA."]
    #[must_use]
    #[inline(always)]
    pub const fn cmpl_wr(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Data complement: 1 = 1's complement for CRC_WR_DATA 0 = No 1's complement for CRC_WR_DATA."]
    #[inline(always)]
    pub const fn set_cmpl_wr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "CRC sum bit order: 1 = Bit order reverse for CRC_SUM 0 = No bit order reverse for CRC_SUM."]
    #[must_use]
    #[inline(always)]
    pub const fn bit_rvs_sum(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "CRC sum bit order: 1 = Bit order reverse for CRC_SUM 0 = No bit order reverse for CRC_SUM."]
    #[inline(always)]
    pub const fn set_bit_rvs_sum(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "CRC sum complement: 1 = 1's complement for CRC_SUM 0 = No 1's complement for CRC_SUM."]
    #[must_use]
    #[inline(always)]
    pub const fn cmpl_sum(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "CRC sum complement: 1 = 1's complement for CRC_SUM 0 = No 1's complement for CRC_SUM."]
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
        defmt :: write ! (f , "Mode {{ crc_poly: {=u8:?}, bit_rvs_wr: {=bool:?}, cmpl_wr: {=bool:?}, bit_rvs_sum: {=bool:?}, cmpl_sum: {=bool:?} }}" , self . crc_poly () , self . bit_rvs_wr () , self . cmpl_wr () , self . bit_rvs_sum () , self . cmpl_sum ())
    }
}
