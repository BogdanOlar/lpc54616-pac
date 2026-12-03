#[doc = "Wait state register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fbwst(pub u32);
impl Fbwst {
    #[doc = "Wait states for signature generation."]
    #[must_use]
    #[inline(always)]
    pub const fn waitstates(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Wait states for signature generation."]
    #[inline(always)]
    pub const fn set_waitstates(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Fbwst {
    #[inline(always)]
    fn default() -> Fbwst {
        Fbwst(0)
    }
}
impl core::fmt::Debug for Fbwst {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fbwst")
            .field("waitstates", &self.waitstates())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fbwst {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Fbwst {{ waitstates: {=u8:?} }}", self.waitstates())
    }
}
#[doc = "Control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fctr(pub u32);
impl Fctr {
    #[doc = "Value must be 0 for signature generation."]
    #[must_use]
    #[inline(always)]
    pub const fn fs_rd0(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Value must be 0 for signature generation."]
    #[inline(always)]
    pub const fn set_fs_rd0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Value must be 1 for signature generation."]
    #[must_use]
    #[inline(always)]
    pub const fn fs_rd1(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Value must be 1 for signature generation."]
    #[inline(always)]
    pub const fn set_fs_rd1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
}
impl Default for Fctr {
    #[inline(always)]
    fn default() -> Fctr {
        Fctr(0)
    }
}
impl core::fmt::Debug for Fctr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fctr")
            .field("fs_rd0", &self.fs_rd0())
            .field("fs_rd1", &self.fs_rd1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fctr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Fctr {{ fs_rd0: {=bool:?}, fs_rd1: {=bool:?} }}",
            self.fs_rd0(),
            self.fs_rd1()
        )
    }
}
#[doc = "Signature start address register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fmsstart(pub u32);
impl Fmsstart {
    #[doc = "Signature generation start address (corresponds to AHB byte address bits\\[20:4\\])."]
    #[must_use]
    #[inline(always)]
    pub const fn start(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x0001_ffff;
        val as u32
    }
    #[doc = "Signature generation start address (corresponds to AHB byte address bits\\[20:4\\])."]
    #[inline(always)]
    pub const fn set_start(&mut self, val: u32) {
        self.0 = (self.0 & !(0x0001_ffff << 0usize)) | (((val as u32) & 0x0001_ffff) << 0usize);
    }
}
impl Default for Fmsstart {
    #[inline(always)]
    fn default() -> Fmsstart {
        Fmsstart(0)
    }
}
impl core::fmt::Debug for Fmsstart {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fmsstart")
            .field("start", &self.start())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fmsstart {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Fmsstart {{ start: {=u32:?} }}", self.start())
    }
}
#[doc = "Signature stop address and start."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fmsstop(pub u32);
impl Fmsstop {
    #[doc = "Stop address (byte address / 16), included in the range."]
    #[must_use]
    #[inline(always)]
    pub const fn stop(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x0001_ffff;
        val as u32
    }
    #[doc = "Stop address (byte address / 16), included in the range."]
    #[inline(always)]
    pub const fn set_stop(&mut self, val: u32) {
        self.0 = (self.0 & !(0x0001_ffff << 0usize)) | (((val as u32) & 0x0001_ffff) << 0usize);
    }
    #[doc = "Write 1 to start signature generation; cleared by the hardware when done."]
    #[must_use]
    #[inline(always)]
    pub const fn sig_start(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write 1 to start signature generation; cleared by the hardware when done."]
    #[inline(always)]
    pub const fn set_sig_start(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
}
impl Default for Fmsstop {
    #[inline(always)]
    fn default() -> Fmsstop {
        Fmsstop(0)
    }
}
impl core::fmt::Debug for Fmsstop {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fmsstop")
            .field("stop", &self.stop())
            .field("sig_start", &self.sig_start())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fmsstop {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Fmsstop {{ stop: {=u32:?}, sig_start: {=bool:?} }}",
            self.stop(),
            self.sig_start()
        )
    }
}
#[doc = "Signature generation status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fmstat(pub u32);
impl Fmstat {
    #[doc = "Signature generation finished."]
    #[must_use]
    #[inline(always)]
    pub const fn sig_done(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Signature generation finished."]
    #[inline(always)]
    pub const fn set_sig_done(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Fmstat {
    #[inline(always)]
    fn default() -> Fmstat {
        Fmstat(0)
    }
}
impl core::fmt::Debug for Fmstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fmstat")
            .field("sig_done", &self.sig_done())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fmstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Fmstat {{ sig_done: {=bool:?} }}", self.sig_done())
    }
}
