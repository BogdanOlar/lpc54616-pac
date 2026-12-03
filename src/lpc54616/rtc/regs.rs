#[doc = "RTC control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "Hold the RTC in reset (reset value 1): all RTC registers but rtc_osc_pd at their reset values. Clear it, alone, before any other RTC write."]
    #[must_use]
    #[inline(always)]
    pub const fn swreset(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Hold the RTC in reset (reset value 1): all RTC registers but rtc_osc_pd at their reset values. Clear it, alone, before any other RTC write."]
    #[inline(always)]
    pub const fn set_swreset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "The 1 Hz counter matched match_ (RTC_ALARM interrupt and wake-up). Write 1 to clear."]
    #[must_use]
    #[inline(always)]
    pub const fn alarm1hz(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "The 1 Hz counter matched match_ (RTC_ALARM interrupt and wake-up). Write 1 to clear."]
    #[inline(always)]
    pub const fn set_alarm1hz(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "The 1 kHz wake-up timer reached 0 (RTC_WAKE interrupt and wake-up). Write 1 to clear; clearing rtc1khz_en clears it too."]
    #[must_use]
    #[inline(always)]
    pub const fn wake1khz(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "The 1 kHz wake-up timer reached 0 (RTC_WAKE interrupt and wake-up). Write 1 to clear; clearing rtc1khz_en clears it too."]
    #[inline(always)]
    pub const fn set_wake1khz(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "An alarm wakes the part from deep power-down."]
    #[must_use]
    #[inline(always)]
    pub const fn alarmdpd_en(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "An alarm wakes the part from deep power-down."]
    #[inline(always)]
    pub const fn set_alarmdpd_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "A wake-up timer time-out wakes the part from deep power-down."]
    #[must_use]
    #[inline(always)]
    pub const fn wakedpd_en(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "A wake-up timer time-out wakes the part from deep power-down."]
    #[inline(always)]
    pub const fn set_wakedpd_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Enable the 1 kHz clock of the wake-up timer (no effect while rtc_en = 0)."]
    #[must_use]
    #[inline(always)]
    pub const fn rtc1khz_en(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Enable the 1 kHz clock of the wake-up timer (no effect while rtc_en = 0)."]
    #[inline(always)]
    pub const fn set_rtc1khz_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Enable the RTC (1 Hz clock and operation)."]
    #[must_use]
    #[inline(always)]
    pub const fn rtc_en(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Enable the RTC (1 Hz clock and operation)."]
    #[inline(always)]
    pub const fn set_rtc_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Power down the 32 kHz RTC oscillator."]
    #[must_use]
    #[inline(always)]
    pub const fn rtc_osc_pd(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Power down the 32 kHz RTC oscillator."]
    #[inline(always)]
    pub const fn set_rtc_osc_pd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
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
        defmt :: write ! (f , "Ctrl {{ swreset: {=bool:?}, alarm1hz: {=bool:?}, wake1khz: {=bool:?}, alarmdpd_en: {=bool:?}, wakedpd_en: {=bool:?}, rtc1khz_en: {=bool:?}, rtc_en: {=bool:?}, rtc_osc_pd: {=bool:?} }}" , self . swreset () , self . alarm1hz () , self . wake1khz () , self . alarmdpd_en () , self . wakedpd_en () , self . rtc1khz_en () , self . rtc_en () , self . rtc_osc_pd ())
    }
}
#[doc = "Wake-up timer."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Wake(pub u32);
impl Wake {
    #[doc = "Remaining milliseconds (read), start value (write)."]
    #[must_use]
    #[inline(always)]
    pub const fn val(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Remaining milliseconds (read), start value (write)."]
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
