#[doc = "RTC control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "Software reset control."]
    #[must_use]
    #[inline(always)]
    pub const fn swreset(&self) -> super::vals::Swreset {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::Swreset::from_bits(val as u8)
    }
    #[doc = "Software reset control."]
    #[inline(always)]
    pub const fn set_swreset(&mut self, val: super::vals::Swreset) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
    #[doc = "RTC 1 Hz timer alarm flag status."]
    #[must_use]
    #[inline(always)]
    pub const fn alarm1hz(&self) -> super::vals::Alarm1hz {
        let val = (self.0 >> 2usize) & 0x01;
        super::vals::Alarm1hz::from_bits(val as u8)
    }
    #[doc = "RTC 1 Hz timer alarm flag status."]
    #[inline(always)]
    pub const fn set_alarm1hz(&mut self, val: super::vals::Alarm1hz) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
    }
    #[doc = "RTC 1 kHz timer wake-up flag status."]
    #[must_use]
    #[inline(always)]
    pub const fn wake1khz(&self) -> super::vals::Wake1khz {
        let val = (self.0 >> 3usize) & 0x01;
        super::vals::Wake1khz::from_bits(val as u8)
    }
    #[doc = "RTC 1 kHz timer wake-up flag status."]
    #[inline(always)]
    pub const fn set_wake1khz(&mut self, val: super::vals::Wake1khz) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val.to_bits() as u32) & 0x01) << 3usize);
    }
    #[doc = "RTC 1 Hz timer alarm enable for Deep power-down."]
    #[must_use]
    #[inline(always)]
    pub const fn alarmdpd_en(&self) -> super::vals::AlarmdpdEn {
        let val = (self.0 >> 4usize) & 0x01;
        super::vals::AlarmdpdEn::from_bits(val as u8)
    }
    #[doc = "RTC 1 Hz timer alarm enable for Deep power-down."]
    #[inline(always)]
    pub const fn set_alarmdpd_en(&mut self, val: super::vals::AlarmdpdEn) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val.to_bits() as u32) & 0x01) << 4usize);
    }
    #[doc = "RTC 1 kHz timer wake-up enable for Deep power-down."]
    #[must_use]
    #[inline(always)]
    pub const fn wakedpd_en(&self) -> super::vals::WakedpdEn {
        let val = (self.0 >> 5usize) & 0x01;
        super::vals::WakedpdEn::from_bits(val as u8)
    }
    #[doc = "RTC 1 kHz timer wake-up enable for Deep power-down."]
    #[inline(always)]
    pub const fn set_wakedpd_en(&mut self, val: super::vals::WakedpdEn) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val.to_bits() as u32) & 0x01) << 5usize);
    }
    #[doc = "RTC 1 kHz clock enable. This bit can be set to 0 to conserve power if the 1 kHz timer is not used. This bit has no effect when the RTC is disabled (bit 7 of this register is 0)."]
    #[must_use]
    #[inline(always)]
    pub const fn rtc1khz_en(&self) -> super::vals::Rtc1khzEn {
        let val = (self.0 >> 6usize) & 0x01;
        super::vals::Rtc1khzEn::from_bits(val as u8)
    }
    #[doc = "RTC 1 kHz clock enable. This bit can be set to 0 to conserve power if the 1 kHz timer is not used. This bit has no effect when the RTC is disabled (bit 7 of this register is 0)."]
    #[inline(always)]
    pub const fn set_rtc1khz_en(&mut self, val: super::vals::Rtc1khzEn) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val.to_bits() as u32) & 0x01) << 6usize);
    }
    #[doc = "RTC enable."]
    #[must_use]
    #[inline(always)]
    pub const fn rtc_en(&self) -> super::vals::RtcEn {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::RtcEn::from_bits(val as u8)
    }
    #[doc = "RTC enable."]
    #[inline(always)]
    pub const fn set_rtc_en(&mut self, val: super::vals::RtcEn) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "RTC oscillator power-down control."]
    #[must_use]
    #[inline(always)]
    pub const fn rtc_osc_pd(&self) -> super::vals::RtcOscPd {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::RtcOscPd::from_bits(val as u8)
    }
    #[doc = "RTC oscillator power-down control."]
    #[inline(always)]
    pub const fn set_rtc_osc_pd(&mut self, val: super::vals::RtcOscPd) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
}
impl Default for Ctrl {
    #[inline(always)]
    fn default() -> Ctrl {
        Ctrl(0)
    }
}
impl core::fmt::Debug for Ctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ctrl")
            .field("swreset", &self.swreset())
            .field("alarm1hz", &self.alarm1hz())
            .field("wake1khz", &self.wake1khz())
            .field("alarmdpd_en", &self.alarmdpd_en())
            .field("wakedpd_en", &self.wakedpd_en())
            .field("rtc1khz_en", &self.rtc1khz_en())
            .field("rtc_en", &self.rtc_en())
            .field("rtc_osc_pd", &self.rtc_osc_pd())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ctrl {{ swreset: {:?}, alarm1hz: {:?}, wake1khz: {:?}, alarmdpd_en: {:?}, wakedpd_en: {:?}, rtc1khz_en: {:?}, rtc_en: {:?}, rtc_osc_pd: {:?} }}" , self . swreset () , self . alarm1hz () , self . wake1khz () , self . alarmdpd_en () , self . wakedpd_en () , self . rtc1khz_en () , self . rtc_en () , self . rtc_osc_pd ())
    }
}
#[doc = "High-resolution/wake-up timer control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Wake(pub u32);
impl Wake {
    #[doc = "A read reflects the current value of the high-resolution/wake-up timer. A write pre-loads a start count value into the wake-up timer and initializes a count-down sequence. Do not write to this register while counting is in progress."]
    #[must_use]
    #[inline(always)]
    pub const fn val(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "A read reflects the current value of the high-resolution/wake-up timer. A write pre-loads a start count value into the wake-up timer and initializes a count-down sequence. Do not write to this register while counting is in progress."]
    #[inline(always)]
    pub const fn set_val(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Wake {
    #[inline(always)]
    fn default() -> Wake {
        Wake(0)
    }
}
impl core::fmt::Debug for Wake {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Wake").field("val", &self.val()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Wake {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Wake {{ val: {=u16:?} }}", self.val())
    }
}
