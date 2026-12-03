#[doc = "ADC Calibration register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Calib(pub u32);
impl Calib {
    #[doc = "Calibration request. Setting this bit will launch an ADC calibration cycle. This bit can only be set to a '1' by software. It is cleared automatically when the calibration cycle completes."]
    #[must_use]
    #[inline(always)]
    pub const fn calib(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Calibration request. Setting this bit will launch an ADC calibration cycle. This bit can only be set to a '1' by software. It is cleared automatically when the calibration cycle completes."]
    #[inline(always)]
    pub const fn set_calib(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Calibration required. This read-only bit indicates if calibration is required when enabling the ADC. CALREQD will be '1' if no calibration has been run since the chip was powered-up and if the BYPASSCAL bit in the CTRL register is low. Software will test this bit to determine whether to initiate a calibration cycle or whether to set the ADC_INIT bit (in the STARTUP register) to launch the ADC initialization process which includes a 'dummy' conversion cycle. Note: A 'dummy' conversion cycle requires approximately 6 ADC clocks as opposed to 81 clocks required for calibration."]
    #[must_use]
    #[inline(always)]
    pub const fn calreqd(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Calibration required. This read-only bit indicates if calibration is required when enabling the ADC. CALREQD will be '1' if no calibration has been run since the chip was powered-up and if the BYPASSCAL bit in the CTRL register is low. Software will test this bit to determine whether to initiate a calibration cycle or whether to set the ADC_INIT bit (in the STARTUP register) to launch the ADC initialization process which includes a 'dummy' conversion cycle. Note: A 'dummy' conversion cycle requires approximately 6 ADC clocks as opposed to 81 clocks required for calibration."]
    #[inline(always)]
    pub const fn set_calreqd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Calibration Value. This read-only field displays the calibration value established during last calibration cycle. This value is not typically of any use to the user."]
    #[must_use]
    #[inline(always)]
    pub const fn calvalue(&self) -> u8 {
        let val = (self.0 >> 2usize) & 0x7f;
        val as u8
    }
    #[doc = "Calibration Value. This read-only field displays the calibration value established during last calibration cycle. This value is not typically of any use to the user."]
    #[inline(always)]
    pub const fn set_calvalue(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 2usize)) | (((val as u32) & 0x7f) << 2usize);
    }
}
impl Default for Calib {
    #[inline(always)]
    fn default() -> Calib {
        Calib(0)
    }
}
impl core::fmt::Debug for Calib {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Calib")
            .field("calib", &self.calib())
            .field("calreqd", &self.calreqd())
            .field("calvalue", &self.calvalue())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Calib {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Calib {{ calib: {=bool:?}, calreqd: {=bool:?}, calvalue: {=u8:?} }}",
            self.calib(),
            self.calreqd(),
            self.calvalue()
        )
    }
}
#[doc = "ADC Channel-Threshold Select register. Specifies which set of threshold compare registers are to be used for each channel."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ChanThrsel(pub u32);
impl ChanThrsel {
    #[doc = "Threshold select for channel 0."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_thrsel(&self, n: usize) -> super::vals::Thrsel {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        super::vals::Thrsel::from_bits(val as u8)
    }
    #[doc = "Threshold select for channel 0."]
    #[inline(always)]
    pub const fn set_ch_thrsel(&mut self, n: usize, val: super::vals::Thrsel) {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
    }
}
impl Default for ChanThrsel {
    #[inline(always)]
    fn default() -> ChanThrsel {
        ChanThrsel(0)
    }
}
impl core::fmt::Debug for ChanThrsel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ChanThrsel")
            .field("ch_thrsel[0]", &self.ch_thrsel(0usize))
            .field("ch_thrsel[1]", &self.ch_thrsel(1usize))
            .field("ch_thrsel[2]", &self.ch_thrsel(2usize))
            .field("ch_thrsel[3]", &self.ch_thrsel(3usize))
            .field("ch_thrsel[4]", &self.ch_thrsel(4usize))
            .field("ch_thrsel[5]", &self.ch_thrsel(5usize))
            .field("ch_thrsel[6]", &self.ch_thrsel(6usize))
            .field("ch_thrsel[7]", &self.ch_thrsel(7usize))
            .field("ch_thrsel[8]", &self.ch_thrsel(8usize))
            .field("ch_thrsel[9]", &self.ch_thrsel(9usize))
            .field("ch_thrsel[10]", &self.ch_thrsel(10usize))
            .field("ch_thrsel[11]", &self.ch_thrsel(11usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ChanThrsel {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "ChanThrsel {{ ch_thrsel[0]: {:?}, ch_thrsel[1]: {:?}, ch_thrsel[2]: {:?}, ch_thrsel[3]: {:?}, ch_thrsel[4]: {:?}, ch_thrsel[5]: {:?}, ch_thrsel[6]: {:?}, ch_thrsel[7]: {:?}, ch_thrsel[8]: {:?}, ch_thrsel[9]: {:?}, ch_thrsel[10]: {:?}, ch_thrsel[11]: {:?} }}" , self . ch_thrsel (0usize) , self . ch_thrsel (1usize) , self . ch_thrsel (2usize) , self . ch_thrsel (3usize) , self . ch_thrsel (4usize) , self . ch_thrsel (5usize) , self . ch_thrsel (6usize) , self . ch_thrsel (7usize) , self . ch_thrsel (8usize) , self . ch_thrsel (9usize) , self . ch_thrsel (10usize) , self . ch_thrsel (11usize))
    }
}
#[doc = "ADC Control register. Contains the clock divide value, resolution selection, sampling time selection, and mode controls."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "In synchronous mode only, the system clock is divided by this value plus one to produce the clock for the ADC converter, which should be less than or equal to 72 MHz. Typically, software should program the smallest value in this field that yields this maximum clock rate or slightly less, but in certain cases (such as a high-impedance analog source) a slower clock may be desirable. This field is ignored in the asynchronous operating mode."]
    #[must_use]
    #[inline(always)]
    pub const fn clkdiv(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "In synchronous mode only, the system clock is divided by this value plus one to produce the clock for the ADC converter, which should be less than or equal to 72 MHz. Typically, software should program the smallest value in this field that yields this maximum clock rate or slightly less, but in certain cases (such as a high-impedance analog source) a slower clock may be desirable. This field is ignored in the asynchronous operating mode."]
    #[inline(always)]
    pub const fn set_clkdiv(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Select clock mode."]
    #[must_use]
    #[inline(always)]
    pub const fn asynmode(&self) -> super::vals::Asynmode {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Asynmode::from_bits(val as u8)
    }
    #[doc = "Select clock mode."]
    #[inline(always)]
    pub const fn set_asynmode(&mut self, val: super::vals::Asynmode) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "The number of bits of ADC resolution. Accuracy can be reduced to achieve higher conversion rates. A single conversion (including one conversion in a burst or sequence) requires the selected number of bits of resolution plus 3 ADC clocks. This field must only be altered when the ADC is fully idle. Changing it during any kind of ADC operation may have unpredictable results. ADC clock frequencies for various resolutions must not exceed: - 5x the system clock rate for 12-bit resolution - 4.3x the system clock rate for 10-bit resolution - 3.6x the system clock for 8-bit resolution - 3x the bus clock rate for 6-bit resolution."]
    #[must_use]
    #[inline(always)]
    pub const fn resol(&self) -> super::vals::Resol {
        let val = (self.0 >> 9usize) & 0x03;
        super::vals::Resol::from_bits(val as u8)
    }
    #[doc = "The number of bits of ADC resolution. Accuracy can be reduced to achieve higher conversion rates. A single conversion (including one conversion in a burst or sequence) requires the selected number of bits of resolution plus 3 ADC clocks. This field must only be altered when the ADC is fully idle. Changing it during any kind of ADC operation may have unpredictable results. ADC clock frequencies for various resolutions must not exceed: - 5x the system clock rate for 12-bit resolution - 4.3x the system clock rate for 10-bit resolution - 3.6x the system clock for 8-bit resolution - 3x the bus clock rate for 6-bit resolution."]
    #[inline(always)]
    pub const fn set_resol(&mut self, val: super::vals::Resol) {
        self.0 = (self.0 & !(0x03 << 9usize)) | (((val.to_bits() as u32) & 0x03) << 9usize);
    }
    #[doc = "Bypass Calibration. This bit may be set to avoid the need to calibrate if offset error is not a concern in the application."]
    #[must_use]
    #[inline(always)]
    pub const fn bypasscal(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Bypass Calibration. This bit may be set to avoid the need to calibrate if offset error is not a concern in the application."]
    #[inline(always)]
    pub const fn set_bypasscal(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Sample Time. The default sampling period (TSAMP = '000') at the start of each conversion is 2.5 ADC clock periods. Depending on a variety of factors, including operating conditions and the output impedance of the analog source, longer sampling times may be required. See Section 28.7.10. The TSAMP field specifies the number of additional ADC clock cycles, from zero to seven, by which the sample period will be extended. The total conversion time will increase by the same number of clocks. 000 - The sample period will be the default 2.5 ADC clocks. A complete conversion with 12-bits of accuracy will require 15 clocks. 001- The sample period will be extended by one ADC clock to a total of 3.5 clock periods. A complete 12-bit conversion will require 16 clocks. 010 - The sample period will be extended by two clocks to 4.5 ADC clock cycles. A complete 12-bit conversion will require 17 ADC clocks. 111 - The sample period will be extended by seven clocks to 9.5 ADC clock cycles. A complete 12-bit conversion will require 22 ADC clocks."]
    #[must_use]
    #[inline(always)]
    pub const fn tsamp(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x07;
        val as u8
    }
    #[doc = "Sample Time. The default sampling period (TSAMP = '000') at the start of each conversion is 2.5 ADC clock periods. Depending on a variety of factors, including operating conditions and the output impedance of the analog source, longer sampling times may be required. See Section 28.7.10. The TSAMP field specifies the number of additional ADC clock cycles, from zero to seven, by which the sample period will be extended. The total conversion time will increase by the same number of clocks. 000 - The sample period will be the default 2.5 ADC clocks. A complete conversion with 12-bits of accuracy will require 15 clocks. 001- The sample period will be extended by one ADC clock to a total of 3.5 clock periods. A complete 12-bit conversion will require 16 clocks. 010 - The sample period will be extended by two clocks to 4.5 ADC clock cycles. A complete 12-bit conversion will require 17 ADC clocks. 111 - The sample period will be extended by seven clocks to 9.5 ADC clock cycles. A complete 12-bit conversion will require 22 ADC clocks."]
    #[inline(always)]
    pub const fn set_tsamp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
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
            .field("clkdiv", &self.clkdiv())
            .field("asynmode", &self.asynmode())
            .field("resol", &self.resol())
            .field("bypasscal", &self.bypasscal())
            .field("tsamp", &self.tsamp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ctrl {{ clkdiv: {=u8:?}, asynmode: {:?}, resol: {:?}, bypasscal: {=bool:?}, tsamp: {=u8:?} }}" , self . clkdiv () , self . asynmode () , self . resol () , self . bypasscal () , self . tsamp ())
    }
}
#[doc = "ADC Channel 0 Data register. This register contains the result of the most recent conversion completed on channel 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dat(pub u32);
impl Dat {
    #[doc = "This field contains the 12-bit ADC conversion result from the last conversion performed on this channel. This will be a binary fraction representing the voltage on the AD0\\[n\\] pin, as it falls within the range of VREFP to VREFN. Zero in the field indicates that the voltage on the input pin was less than, equal to, or close to that on VREFN, while 0xFFF indicates that the voltage on the input was close to, equal to, or greater than that on VREFP."]
    #[must_use]
    #[inline(always)]
    pub const fn result(&self) -> u16 {
        let val = (self.0 >> 4usize) & 0x0fff;
        val as u16
    }
    #[doc = "This field contains the 12-bit ADC conversion result from the last conversion performed on this channel. This will be a binary fraction representing the voltage on the AD0\\[n\\] pin, as it falls within the range of VREFP to VREFN. Zero in the field indicates that the voltage on the input pin was less than, equal to, or close to that on VREFN, while 0xFFF indicates that the voltage on the input was close to, equal to, or greater than that on VREFP."]
    #[inline(always)]
    pub const fn set_result(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 4usize)) | (((val as u32) & 0x0fff) << 4usize);
    }
    #[doc = "Threshold Range Comparison result. 0x0 = In Range: The last completed conversion was greater than or equal to the value programmed into the designated LOW threshold register (THRn_LOW) but less than or equal to the value programmed into the designated HIGH threshold register (THRn_HIGH). 0x1 = Below Range: The last completed conversion on was less than the value programmed into the designated LOW threshold register (THRn_LOW). 0x2 = Above Range: The last completed conversion was greater than the value programmed into the designated HIGH threshold register (THRn_HIGH). 0x3 = Reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn thcmprange(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x03;
        val as u8
    }
    #[doc = "Threshold Range Comparison result. 0x0 = In Range: The last completed conversion was greater than or equal to the value programmed into the designated LOW threshold register (THRn_LOW) but less than or equal to the value programmed into the designated HIGH threshold register (THRn_HIGH). 0x1 = Below Range: The last completed conversion on was less than the value programmed into the designated LOW threshold register (THRn_LOW). 0x2 = Above Range: The last completed conversion was greater than the value programmed into the designated HIGH threshold register (THRn_HIGH). 0x3 = Reserved."]
    #[inline(always)]
    pub const fn set_thcmprange(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 16usize)) | (((val as u32) & 0x03) << 16usize);
    }
    #[doc = "Threshold Crossing Comparison result. 0x0 = No threshold Crossing detected: The most recent completed conversion on this channel had the same relationship (above or below) to the threshold value established by the designated LOW threshold register (THRn_LOW) as did the previous conversion on this channel. 0x1 = Reserved. 0x2 = Downward Threshold Crossing Detected. Indicates that a threshold crossing in the downward direction has occurred - i.e. the previous sample on this channel was above the threshold value established by the designated LOW threshold register (THRn_LOW) and the current sample is below that threshold. 0x3 = Upward Threshold Crossing Detected. Indicates that a threshold crossing in the upward direction has occurred - i.e. the previous sample on this channel was below the threshold value established by the designated LOW threshold register (THRn_LOW) and the current sample is above that threshold."]
    #[must_use]
    #[inline(always)]
    pub const fn thcmpcross(&self) -> u8 {
        let val = (self.0 >> 18usize) & 0x03;
        val as u8
    }
    #[doc = "Threshold Crossing Comparison result. 0x0 = No threshold Crossing detected: The most recent completed conversion on this channel had the same relationship (above or below) to the threshold value established by the designated LOW threshold register (THRn_LOW) as did the previous conversion on this channel. 0x1 = Reserved. 0x2 = Downward Threshold Crossing Detected. Indicates that a threshold crossing in the downward direction has occurred - i.e. the previous sample on this channel was above the threshold value established by the designated LOW threshold register (THRn_LOW) and the current sample is below that threshold. 0x3 = Upward Threshold Crossing Detected. Indicates that a threshold crossing in the upward direction has occurred - i.e. the previous sample on this channel was below the threshold value established by the designated LOW threshold register (THRn_LOW) and the current sample is above that threshold."]
    #[inline(always)]
    pub const fn set_thcmpcross(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 18usize)) | (((val as u32) & 0x03) << 18usize);
    }
    #[doc = "This field is hard-coded to contain the channel number that this particular register relates to (i.e. this field will contain 0b0000 for the DAT0 register, 0b0001 for the DAT1 register, etc)."]
    #[must_use]
    #[inline(always)]
    pub const fn channel(&self) -> u8 {
        let val = (self.0 >> 26usize) & 0x0f;
        val as u8
    }
    #[doc = "This field is hard-coded to contain the channel number that this particular register relates to (i.e. this field will contain 0b0000 for the DAT0 register, 0b0001 for the DAT1 register, etc)."]
    #[inline(always)]
    pub const fn set_channel(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 26usize)) | (((val as u32) & 0x0f) << 26usize);
    }
    #[doc = "This bit will be set to a 1 if a new conversion on this channel completes and overwrites the previous contents of the RESULT field before it has been read - i.e. while the DONE bit is set. This bit is cleared, along with the DONE bit, whenever this register is read or when the data related to this channel is read from either of the global SEQn_GDAT registers. This bit (in any of the 12 registers) will cause an overrun interrupt/DMA trigger to be asserted if the overrun interrupt is enabled. While it is allowed to include the same channels in both conversion sequences, doing so may cause erratic behavior of the DONE and OVERRUN bits in the data registers associated with any of the channels that are shared between the two sequences. Any erratic OVERRUN behavior will also affect overrun interrupt generation, if enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn overrun(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "This bit will be set to a 1 if a new conversion on this channel completes and overwrites the previous contents of the RESULT field before it has been read - i.e. while the DONE bit is set. This bit is cleared, along with the DONE bit, whenever this register is read or when the data related to this channel is read from either of the global SEQn_GDAT registers. This bit (in any of the 12 registers) will cause an overrun interrupt/DMA trigger to be asserted if the overrun interrupt is enabled. While it is allowed to include the same channels in both conversion sequences, doing so may cause erratic behavior of the DONE and OVERRUN bits in the data registers associated with any of the channels that are shared between the two sequences. Any erratic OVERRUN behavior will also affect overrun interrupt generation, if enabled."]
    #[inline(always)]
    pub const fn set_overrun(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "This bit is set to 1 when an ADC conversion on this channel completes. This bit is cleared whenever this register is read or when the data related to this channel is read from either of the global SEQn_GDAT registers. While it is allowed to include the same channels in both conversion sequences, doing so may cause erratic behavior of the DONE and OVERRUN bits in the data registers associated with any of the channels that are shared between the two sequences. Any erratic OVERRUN behavior will also affect overrun interrupt generation, if enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn datavalid(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set to 1 when an ADC conversion on this channel completes. This bit is cleared whenever this register is read or when the data related to this channel is read from either of the global SEQn_GDAT registers. While it is allowed to include the same channels in both conversion sequences, doing so may cause erratic behavior of the DONE and OVERRUN bits in the data registers associated with any of the channels that are shared between the two sequences. Any erratic OVERRUN behavior will also affect overrun interrupt generation, if enabled."]
    #[inline(always)]
    pub const fn set_datavalid(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Dat {
    #[inline(always)]
    fn default() -> Dat {
        Dat(0)
    }
}
impl core::fmt::Debug for Dat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dat")
            .field("result", &self.result())
            .field("thcmprange", &self.thcmprange())
            .field("thcmpcross", &self.thcmpcross())
            .field("channel", &self.channel())
            .field("overrun", &self.overrun())
            .field("datavalid", &self.datavalid())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Dat {{ result: {=u16:?}, thcmprange: {=u8:?}, thcmpcross: {=u8:?}, channel: {=u8:?}, overrun: {=bool:?}, datavalid: {=bool:?} }}" , self . result () , self . thcmprange () , self . thcmpcross () , self . channel () , self . overrun () , self . datavalid ())
    }
}
#[doc = "ADC Flags register. Contains the four interrupt/DMA trigger flags and the individual component overrun and threshold-compare flags. (The overrun bits replicate information stored in the result registers)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Flags(pub u32);
impl Flags {
    #[doc = "Threshold comparison event on Channel 0. Set to 1 upon either an out-of-range result or a threshold-crossing result if enabled to do so in the INTEN register. This bit is cleared by writing a 1."]
    #[must_use]
    #[inline(always)]
    pub const fn thcmp(&self, n: usize) -> bool {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Threshold comparison event on Channel 0. Set to 1 upon either an out-of-range result or a threshold-crossing result if enabled to do so in the INTEN register. This bit is cleared by writing a 1."]
    #[inline(always)]
    pub const fn set_thcmp(&mut self, n: usize, val: bool) {
        assert!(n < 12usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Mirrors the OVERRRUN status flag from the result register for ADC channel 0."]
    #[must_use]
    #[inline(always)]
    pub const fn overrun(&self, n: usize) -> bool {
        assert!(n < 12usize);
        let offs = 12usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Mirrors the OVERRRUN status flag from the result register for ADC channel 0."]
    #[inline(always)]
    pub const fn set_overrun(&mut self, n: usize, val: bool) {
        assert!(n < 12usize);
        let offs = 12usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Mirrors the global OVERRUN status flag in the SEQA_GDAT register."]
    #[must_use]
    #[inline(always)]
    pub const fn seqa_ovr(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Mirrors the global OVERRUN status flag in the SEQA_GDAT register."]
    #[inline(always)]
    pub const fn set_seqa_ovr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Mirrors the global OVERRUN status flag in the SEQB_GDAT register."]
    #[must_use]
    #[inline(always)]
    pub const fn seqb_ovr(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Mirrors the global OVERRUN status flag in the SEQB_GDAT register."]
    #[inline(always)]
    pub const fn set_seqb_ovr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Sequence A interrupt/DMA trigger. If the MODE bit in the SEQA_CTRL register is 0, this flag will mirror the DATAVALID bit in the sequence A global data register (SEQA_GDAT), which is set at the end of every ADC conversion performed as part of sequence A. It will be cleared automatically when the SEQA_GDAT register is read. If the MODE bit in the SEQA_CTRL register is 1, this flag will be set upon completion of an entire A sequence. In this case it must be cleared by writing a 1 to this SEQA_INT bit. This interrupt must be enabled in the INTEN register."]
    #[must_use]
    #[inline(always)]
    pub const fn seqa_int(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Sequence A interrupt/DMA trigger. If the MODE bit in the SEQA_CTRL register is 0, this flag will mirror the DATAVALID bit in the sequence A global data register (SEQA_GDAT), which is set at the end of every ADC conversion performed as part of sequence A. It will be cleared automatically when the SEQA_GDAT register is read. If the MODE bit in the SEQA_CTRL register is 1, this flag will be set upon completion of an entire A sequence. In this case it must be cleared by writing a 1 to this SEQA_INT bit. This interrupt must be enabled in the INTEN register."]
    #[inline(always)]
    pub const fn set_seqa_int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Sequence A interrupt/DMA trigger. If the MODE bit in the SEQB_CTRL register is 0, this flag will mirror the DATAVALID bit in the sequence A global data register (SEQB_GDAT), which is set at the end of every ADC conversion performed as part of sequence B. It will be cleared automatically when the SEQB_GDAT register is read. If the MODE bit in the SEQB_CTRL register is 1, this flag will be set upon completion of an entire B sequence. In this case it must be cleared by writing a 1 to this SEQB_INT bit. This interrupt must be enabled in the INTEN register."]
    #[must_use]
    #[inline(always)]
    pub const fn seqb_int(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Sequence A interrupt/DMA trigger. If the MODE bit in the SEQB_CTRL register is 0, this flag will mirror the DATAVALID bit in the sequence A global data register (SEQB_GDAT), which is set at the end of every ADC conversion performed as part of sequence B. It will be cleared automatically when the SEQB_GDAT register is read. If the MODE bit in the SEQB_CTRL register is 1, this flag will be set upon completion of an entire B sequence. In this case it must be cleared by writing a 1 to this SEQB_INT bit. This interrupt must be enabled in the INTEN register."]
    #[inline(always)]
    pub const fn set_seqb_int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
    #[doc = "Threshold Comparison Interrupt. This bit will be set if any of the THCMP flags in the lower bits of this register are set to 1 (due to an enabled out-of-range or threshold-crossing event on any channel). Each type of threshold comparison interrupt on each channel must be individually enabled in the INTEN register to cause this interrupt. This bit will be cleared when all of the individual threshold flags are cleared via writing 1s to those bits."]
    #[must_use]
    #[inline(always)]
    pub const fn thcmp_int(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Threshold Comparison Interrupt. This bit will be set if any of the THCMP flags in the lower bits of this register are set to 1 (due to an enabled out-of-range or threshold-crossing event on any channel). Each type of threshold comparison interrupt on each channel must be individually enabled in the INTEN register to cause this interrupt. This bit will be cleared when all of the individual threshold flags are cleared via writing 1s to those bits."]
    #[inline(always)]
    pub const fn set_thcmp_int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Overrun Interrupt flag. Any overrun bit in any of the individual channel data registers will cause this interrupt. In addition, if the MODE bit in either of the SEQn_CTRL registers is 0 then the OVERRUN bit in the corresponding SEQn_GDAT register will also cause this interrupt. This interrupt must be enabled in the INTEN register. This bit will be cleared when all of the individual overrun bits have been cleared via reading the corresponding data registers."]
    #[must_use]
    #[inline(always)]
    pub const fn ovr_int(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Overrun Interrupt flag. Any overrun bit in any of the individual channel data registers will cause this interrupt. In addition, if the MODE bit in either of the SEQn_CTRL registers is 0 then the OVERRUN bit in the corresponding SEQn_GDAT register will also cause this interrupt. This interrupt must be enabled in the INTEN register. This bit will be cleared when all of the individual overrun bits have been cleared via reading the corresponding data registers."]
    #[inline(always)]
    pub const fn set_ovr_int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Flags {
    #[inline(always)]
    fn default() -> Flags {
        Flags(0)
    }
}
impl core::fmt::Debug for Flags {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Flags")
            .field("thcmp[0]", &self.thcmp(0usize))
            .field("thcmp[1]", &self.thcmp(1usize))
            .field("thcmp[2]", &self.thcmp(2usize))
            .field("thcmp[3]", &self.thcmp(3usize))
            .field("thcmp[4]", &self.thcmp(4usize))
            .field("thcmp[5]", &self.thcmp(5usize))
            .field("thcmp[6]", &self.thcmp(6usize))
            .field("thcmp[7]", &self.thcmp(7usize))
            .field("thcmp[8]", &self.thcmp(8usize))
            .field("thcmp[9]", &self.thcmp(9usize))
            .field("thcmp[10]", &self.thcmp(10usize))
            .field("thcmp[11]", &self.thcmp(11usize))
            .field("overrun[0]", &self.overrun(0usize))
            .field("overrun[1]", &self.overrun(1usize))
            .field("overrun[2]", &self.overrun(2usize))
            .field("overrun[3]", &self.overrun(3usize))
            .field("overrun[4]", &self.overrun(4usize))
            .field("overrun[5]", &self.overrun(5usize))
            .field("overrun[6]", &self.overrun(6usize))
            .field("overrun[7]", &self.overrun(7usize))
            .field("overrun[8]", &self.overrun(8usize))
            .field("overrun[9]", &self.overrun(9usize))
            .field("overrun[10]", &self.overrun(10usize))
            .field("overrun[11]", &self.overrun(11usize))
            .field("seqa_ovr", &self.seqa_ovr())
            .field("seqb_ovr", &self.seqb_ovr())
            .field("seqa_int", &self.seqa_int())
            .field("seqb_int", &self.seqb_int())
            .field("thcmp_int", &self.thcmp_int())
            .field("ovr_int", &self.ovr_int())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Flags {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Flags {{ thcmp[0]: {=bool:?}, thcmp[1]: {=bool:?}, thcmp[2]: {=bool:?}, thcmp[3]: {=bool:?}, thcmp[4]: {=bool:?}, thcmp[5]: {=bool:?}, thcmp[6]: {=bool:?}, thcmp[7]: {=bool:?}, thcmp[8]: {=bool:?}, thcmp[9]: {=bool:?}, thcmp[10]: {=bool:?}, thcmp[11]: {=bool:?}, overrun[0]: {=bool:?}, overrun[1]: {=bool:?}, overrun[2]: {=bool:?}, overrun[3]: {=bool:?}, overrun[4]: {=bool:?}, overrun[5]: {=bool:?}, overrun[6]: {=bool:?}, overrun[7]: {=bool:?}, overrun[8]: {=bool:?}, overrun[9]: {=bool:?}, overrun[10]: {=bool:?}, overrun[11]: {=bool:?}, seqa_ovr: {=bool:?}, seqb_ovr: {=bool:?}, seqa_int: {=bool:?}, seqb_int: {=bool:?}, thcmp_int: {=bool:?}, ovr_int: {=bool:?} }}" , self . thcmp (0usize) , self . thcmp (1usize) , self . thcmp (2usize) , self . thcmp (3usize) , self . thcmp (4usize) , self . thcmp (5usize) , self . thcmp (6usize) , self . thcmp (7usize) , self . thcmp (8usize) , self . thcmp (9usize) , self . thcmp (10usize) , self . thcmp (11usize) , self . overrun (0usize) , self . overrun (1usize) , self . overrun (2usize) , self . overrun (3usize) , self . overrun (4usize) , self . overrun (5usize) , self . overrun (6usize) , self . overrun (7usize) , self . overrun (8usize) , self . overrun (9usize) , self . overrun (10usize) , self . overrun (11usize) , self . seqa_ovr () , self . seqb_ovr () , self . seqa_int () , self . seqb_int () , self . thcmp_int () , self . ovr_int ())
    }
}
#[doc = "Input Select. Allows selection of the temperature sensor as an alternate input to ADC channel 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Insel(pub u32);
impl Insel {
    #[doc = "Selects the input source for channel 0. All other values are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::Sel {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Sel::from_bits(val as u8)
    }
    #[doc = "Selects the input source for channel 0. All other values are reserved."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::Sel) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
}
impl Default for Insel {
    #[inline(always)]
    fn default() -> Insel {
        Insel(0)
    }
}
impl core::fmt::Debug for Insel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Insel").field("sel", &self.sel()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Insel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Insel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "ADC Interrupt Enable register. This register contains enable bits that enable the sequence-A, sequence-B, threshold compare and data overrun interrupts to be generated."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Inten(pub u32);
impl Inten {
    #[doc = "Sequence A interrupt enable."]
    #[must_use]
    #[inline(always)]
    pub const fn seqa_inten(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Sequence A interrupt enable."]
    #[inline(always)]
    pub const fn set_seqa_inten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Sequence B interrupt enable."]
    #[must_use]
    #[inline(always)]
    pub const fn seqb_inten(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Sequence B interrupt enable."]
    #[inline(always)]
    pub const fn set_seqb_inten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Overrun interrupt enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ovr_inten(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Overrun interrupt enable."]
    #[inline(always)]
    pub const fn set_ovr_inten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Threshold comparison interrupt enable for channel 0."]
    #[must_use]
    #[inline(always)]
    pub const fn adcmpinten(&self, n: usize) -> super::vals::Adcmpinten {
        assert!(n < 12usize);
        let offs = 3usize + n * 2usize;
        let val = (self.0 >> offs) & 0x03;
        super::vals::Adcmpinten::from_bits(val as u8)
    }
    #[doc = "Threshold comparison interrupt enable for channel 0."]
    #[inline(always)]
    pub const fn set_adcmpinten(&mut self, n: usize, val: super::vals::Adcmpinten) {
        assert!(n < 12usize);
        let offs = 3usize + n * 2usize;
        self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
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
            .field("seqa_inten", &self.seqa_inten())
            .field("seqb_inten", &self.seqb_inten())
            .field("ovr_inten", &self.ovr_inten())
            .field("adcmpinten[0]", &self.adcmpinten(0usize))
            .field("adcmpinten[1]", &self.adcmpinten(1usize))
            .field("adcmpinten[2]", &self.adcmpinten(2usize))
            .field("adcmpinten[3]", &self.adcmpinten(3usize))
            .field("adcmpinten[4]", &self.adcmpinten(4usize))
            .field("adcmpinten[5]", &self.adcmpinten(5usize))
            .field("adcmpinten[6]", &self.adcmpinten(6usize))
            .field("adcmpinten[7]", &self.adcmpinten(7usize))
            .field("adcmpinten[8]", &self.adcmpinten(8usize))
            .field("adcmpinten[9]", &self.adcmpinten(9usize))
            .field("adcmpinten[10]", &self.adcmpinten(10usize))
            .field("adcmpinten[11]", &self.adcmpinten(11usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Inten {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Inten {{ seqa_inten: {=bool:?}, seqb_inten: {=bool:?}, ovr_inten: {=bool:?}, adcmpinten[0]: {:?}, adcmpinten[1]: {:?}, adcmpinten[2]: {:?}, adcmpinten[3]: {:?}, adcmpinten[4]: {:?}, adcmpinten[5]: {:?}, adcmpinten[6]: {:?}, adcmpinten[7]: {:?}, adcmpinten[8]: {:?}, adcmpinten[9]: {:?}, adcmpinten[10]: {:?}, adcmpinten[11]: {:?} }}" , self . seqa_inten () , self . seqb_inten () , self . ovr_inten () , self . adcmpinten (0usize) , self . adcmpinten (1usize) , self . adcmpinten (2usize) , self . adcmpinten (3usize) , self . adcmpinten (4usize) , self . adcmpinten (5usize) , self . adcmpinten (6usize) , self . adcmpinten (7usize) , self . adcmpinten (8usize) , self . adcmpinten (9usize) , self . adcmpinten (10usize) , self . adcmpinten (11usize))
    }
}
#[doc = "ADC Conversion Sequence-n control register: Controls triggering and channel selection for conversion sequence-n. Also specifies interrupt mode for sequence-n."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SeqCtrl(pub u32);
impl SeqCtrl {
    #[doc = "Selects which one or more of the ADC channels will be sampled and converted when this sequence is launched. A 1 in any bit of this field will cause the corresponding channel to be included in the conversion sequence, where bit 0 corresponds to channel 0, bit 1 to channel 1 and so forth. When this conversion sequence is triggered, either by a hardware trigger or via software command, ADC conversions will be performed on each enabled channel, in sequence, beginning with the lowest-ordered channel. This field can ONLY be changed while SEQA_ENA (bit 31) is LOW. It is allowed to change this field and set bit 31 in the same write."]
    #[must_use]
    #[inline(always)]
    pub const fn channels(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x0fff;
        val as u16
    }
    #[doc = "Selects which one or more of the ADC channels will be sampled and converted when this sequence is launched. A 1 in any bit of this field will cause the corresponding channel to be included in the conversion sequence, where bit 0 corresponds to channel 0, bit 1 to channel 1 and so forth. When this conversion sequence is triggered, either by a hardware trigger or via software command, ADC conversions will be performed on each enabled channel, in sequence, beginning with the lowest-ordered channel. This field can ONLY be changed while SEQA_ENA (bit 31) is LOW. It is allowed to change this field and set bit 31 in the same write."]
    #[inline(always)]
    pub const fn set_channels(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
    }
    #[doc = "Selects which of the available hardware trigger sources will cause this conversion sequence to be initiated. Program the trigger input number in this field. See Table 476. In order to avoid generating a spurious trigger, it is recommended writing to this field only when SEQA_ENA (bit 31) is low. It is safe to change this field and set bit 31 in the same write."]
    #[must_use]
    #[inline(always)]
    pub const fn trigger(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x3f;
        val as u8
    }
    #[doc = "Selects which of the available hardware trigger sources will cause this conversion sequence to be initiated. Program the trigger input number in this field. See Table 476. In order to avoid generating a spurious trigger, it is recommended writing to this field only when SEQA_ENA (bit 31) is low. It is safe to change this field and set bit 31 in the same write."]
    #[inline(always)]
    pub const fn set_trigger(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 12usize)) | (((val as u32) & 0x3f) << 12usize);
    }
    #[doc = "Select the polarity of the selected input trigger for this conversion sequence. In order to avoid generating a spurious trigger, it is recommended writing to this field only when SEQA_ENA (bit 31) is low. It is safe to change this field and set bit 31 in the same write."]
    #[must_use]
    #[inline(always)]
    pub const fn trigpol(&self) -> super::vals::Trigpol {
        let val = (self.0 >> 18usize) & 0x01;
        super::vals::Trigpol::from_bits(val as u8)
    }
    #[doc = "Select the polarity of the selected input trigger for this conversion sequence. In order to avoid generating a spurious trigger, it is recommended writing to this field only when SEQA_ENA (bit 31) is low. It is safe to change this field and set bit 31 in the same write."]
    #[inline(always)]
    pub const fn set_trigpol(&mut self, val: super::vals::Trigpol) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val.to_bits() as u32) & 0x01) << 18usize);
    }
    #[doc = "Setting this bit allows the hardware trigger input to bypass synchronization flip-flop stages and therefore shorten the time between the trigger input signal and the start of a conversion. There are slightly different criteria for whether or not this bit can be set depending on the clock operating mode: Synchronous mode (the ASYNMODE in the CTRL register = 0): Synchronization may be bypassed (this bit may be set) if the selected trigger source is already synchronous with the main system clock (eg. coming from an on-chip, system-clock-based timer). Whether this bit is set or not, a trigger pulse must be maintained for at least one system clock period. Asynchronous mode (the ASYNMODE in the CTRL register = 1): Synchronization may be bypassed (this bit may be set) if it is certain that the duration of a trigger input pulse will be at least one cycle of the ADC clock (regardless of whether the trigger comes from and on-chip or off-chip source). If this bit is NOT set, the trigger pulse must at least be maintained for one system clock period."]
    #[must_use]
    #[inline(always)]
    pub const fn syncbypass(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Setting this bit allows the hardware trigger input to bypass synchronization flip-flop stages and therefore shorten the time between the trigger input signal and the start of a conversion. There are slightly different criteria for whether or not this bit can be set depending on the clock operating mode: Synchronous mode (the ASYNMODE in the CTRL register = 0): Synchronization may be bypassed (this bit may be set) if the selected trigger source is already synchronous with the main system clock (eg. coming from an on-chip, system-clock-based timer). Whether this bit is set or not, a trigger pulse must be maintained for at least one system clock period. Asynchronous mode (the ASYNMODE in the CTRL register = 1): Synchronization may be bypassed (this bit may be set) if it is certain that the duration of a trigger input pulse will be at least one cycle of the ADC clock (regardless of whether the trigger comes from and on-chip or off-chip source). If this bit is NOT set, the trigger pulse must at least be maintained for one system clock period."]
    #[inline(always)]
    pub const fn set_syncbypass(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Writing a 1 to this field will launch one pass through this conversion sequence. The behavior will be identical to a sequence triggered by a hardware trigger. Do not write 1 to this bit if the BURST bit is set. This bit is only set to a 1 momentarily when written to launch a conversion sequence. It will consequently always read back as a zero."]
    #[must_use]
    #[inline(always)]
    pub const fn start(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Writing a 1 to this field will launch one pass through this conversion sequence. The behavior will be identical to a sequence triggered by a hardware trigger. Do not write 1 to this bit if the BURST bit is set. This bit is only set to a 1 momentarily when written to launch a conversion sequence. It will consequently always read back as a zero."]
    #[inline(always)]
    pub const fn set_start(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Writing a 1 to this bit will cause this conversion sequence to be continuously cycled through. Other sequence A triggers will be ignored while this bit is set. Repeated conversions can be halted by clearing this bit. The sequence currently in progress will be completed before conversions are terminated. Note that a new sequence could begin just before BURST is cleared."]
    #[must_use]
    #[inline(always)]
    pub const fn burst(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Writing a 1 to this bit will cause this conversion sequence to be continuously cycled through. Other sequence A triggers will be ignored while this bit is set. Repeated conversions can be halted by clearing this bit. The sequence currently in progress will be completed before conversions are terminated. Note that a new sequence could begin just before BURST is cleared."]
    #[inline(always)]
    pub const fn set_burst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "When this bit is set, a hardware trigger or a write to the START bit will launch a single conversion on the next channel in the sequence instead of the default response of launching an entire sequence of conversions. Once all of the channels comprising a sequence have been converted, a subsequent trigger will repeat the sequence beginning with the first enabled channel. Interrupt generation will still occur either after each individual conversion or at the end of the entire sequence, depending on the state of the MODE bit."]
    #[must_use]
    #[inline(always)]
    pub const fn singlestep(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "When this bit is set, a hardware trigger or a write to the START bit will launch a single conversion on the next channel in the sequence instead of the default response of launching an entire sequence of conversions. Once all of the channels comprising a sequence have been converted, a subsequent trigger will repeat the sequence beginning with the first enabled channel. Interrupt generation will still occur either after each individual conversion or at the end of the entire sequence, depending on the state of the MODE bit."]
    #[inline(always)]
    pub const fn set_singlestep(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Set priority for sequence A."]
    #[must_use]
    #[inline(always)]
    pub const fn lowprio(&self) -> super::vals::Lowprio {
        let val = (self.0 >> 29usize) & 0x01;
        super::vals::Lowprio::from_bits(val as u8)
    }
    #[doc = "Set priority for sequence A."]
    #[inline(always)]
    pub const fn set_lowprio(&mut self, val: super::vals::Lowprio) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val.to_bits() as u32) & 0x01) << 29usize);
    }
    #[doc = "Indicates whether the primary method for retrieving conversion results for this sequence will be accomplished via reading the global data register (SEQA_GDAT) at the end of each conversion, or the individual channel result registers at the end of the entire sequence. Impacts when conversion-complete interrupt/DMA trigger for sequence-A will be generated and which overrun conditions contribute to an overrun interrupt as described below."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 30usize) & 0x01;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Indicates whether the primary method for retrieving conversion results for this sequence will be accomplished via reading the global data register (SEQA_GDAT) at the end of each conversion, or the individual channel result registers at the end of the entire sequence. Impacts when conversion-complete interrupt/DMA trigger for sequence-A will be generated and which overrun conditions contribute to an overrun interrupt as described below."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val.to_bits() as u32) & 0x01) << 30usize);
    }
    #[doc = "Sequence Enable. In order to avoid spuriously triggering the sequence, care should be taken to only set the SEQn_ENA bit when the selected trigger input is in its INACTIVE state (as defined by the TRIGPOL bit). If this condition is not met, the sequence will be triggered immediately upon being enabled. In order to avoid spuriously triggering the sequence, care should be taken to only set the SEQn_ENA bit when the selected trigger input is in its INACTIVE state (as defined by the TRIGPOL bit). If this condition is not met, the sequence will be triggered immediately upon being enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn seq_ena(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Sequence Enable. In order to avoid spuriously triggering the sequence, care should be taken to only set the SEQn_ENA bit when the selected trigger input is in its INACTIVE state (as defined by the TRIGPOL bit). If this condition is not met, the sequence will be triggered immediately upon being enabled. In order to avoid spuriously triggering the sequence, care should be taken to only set the SEQn_ENA bit when the selected trigger input is in its INACTIVE state (as defined by the TRIGPOL bit). If this condition is not met, the sequence will be triggered immediately upon being enabled."]
    #[inline(always)]
    pub const fn set_seq_ena(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for SeqCtrl {
    #[inline(always)]
    fn default() -> SeqCtrl {
        SeqCtrl(0)
    }
}
impl core::fmt::Debug for SeqCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SeqCtrl")
            .field("channels", &self.channels())
            .field("trigger", &self.trigger())
            .field("trigpol", &self.trigpol())
            .field("syncbypass", &self.syncbypass())
            .field("start", &self.start())
            .field("burst", &self.burst())
            .field("singlestep", &self.singlestep())
            .field("lowprio", &self.lowprio())
            .field("mode", &self.mode())
            .field("seq_ena", &self.seq_ena())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for SeqCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "SeqCtrl {{ channels: {=u16:?}, trigger: {=u8:?}, trigpol: {:?}, syncbypass: {=bool:?}, start: {=bool:?}, burst: {=bool:?}, singlestep: {=bool:?}, lowprio: {:?}, mode: {:?}, seq_ena: {=bool:?} }}" , self . channels () , self . trigger () , self . trigpol () , self . syncbypass () , self . start () , self . burst () , self . singlestep () , self . lowprio () , self . mode () , self . seq_ena ())
    }
}
#[doc = "ADC Sequence-n Global Data register. This register contains the result of the most recent ADC conversion performed under sequence-n."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct SeqGdat(pub u32);
impl SeqGdat {
    #[doc = "This field contains the 12-bit ADC conversion result from the most recent conversion performed under conversion sequence associated with this register. The result is a binary fraction representing the voltage on the currently-selected input channel as it falls within the range of VREFP to VREFN. Zero in the field indicates that the voltage on the input pin was less than, equal to, or close to that on VREFN, while 0xFFF indicates that the voltage on the input was close to, equal to, or greater than that on VREFP. DATAVALID = 1 indicates that this result has not yet been read."]
    #[must_use]
    #[inline(always)]
    pub const fn result(&self) -> u16 {
        let val = (self.0 >> 4usize) & 0x0fff;
        val as u16
    }
    #[doc = "This field contains the 12-bit ADC conversion result from the most recent conversion performed under conversion sequence associated with this register. The result is a binary fraction representing the voltage on the currently-selected input channel as it falls within the range of VREFP to VREFN. Zero in the field indicates that the voltage on the input pin was less than, equal to, or close to that on VREFN, while 0xFFF indicates that the voltage on the input was close to, equal to, or greater than that on VREFP. DATAVALID = 1 indicates that this result has not yet been read."]
    #[inline(always)]
    pub const fn set_result(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 4usize)) | (((val as u32) & 0x0fff) << 4usize);
    }
    #[doc = "Indicates whether the result of the last conversion performed was above, below or within the range established by the designated threshold comparison registers (THRn_LOW and THRn_HIGH)."]
    #[must_use]
    #[inline(always)]
    pub const fn thcmprange(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x03;
        val as u8
    }
    #[doc = "Indicates whether the result of the last conversion performed was above, below or within the range established by the designated threshold comparison registers (THRn_LOW and THRn_HIGH)."]
    #[inline(always)]
    pub const fn set_thcmprange(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 16usize)) | (((val as u32) & 0x03) << 16usize);
    }
    #[doc = "Indicates whether the result of the last conversion performed represented a crossing of the threshold level established by the designated LOW threshold comparison register (THRn_LOW) and, if so, in what direction the crossing occurred."]
    #[must_use]
    #[inline(always)]
    pub const fn thcmpcross(&self) -> u8 {
        let val = (self.0 >> 18usize) & 0x03;
        val as u8
    }
    #[doc = "Indicates whether the result of the last conversion performed represented a crossing of the threshold level established by the designated LOW threshold comparison register (THRn_LOW) and, if so, in what direction the crossing occurred."]
    #[inline(always)]
    pub const fn set_thcmpcross(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 18usize)) | (((val as u32) & 0x03) << 18usize);
    }
    #[doc = "These bits contain the channel from which the RESULT bits were converted (e.g. 0000 identifies channel 0, 0001 channel 1, etc.)."]
    #[must_use]
    #[inline(always)]
    pub const fn chn(&self) -> u8 {
        let val = (self.0 >> 26usize) & 0x0f;
        val as u8
    }
    #[doc = "These bits contain the channel from which the RESULT bits were converted (e.g. 0000 identifies channel 0, 0001 channel 1, etc.)."]
    #[inline(always)]
    pub const fn set_chn(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 26usize)) | (((val as u32) & 0x0f) << 26usize);
    }
    #[doc = "This bit is set if a new conversion result is loaded into the RESULT field before a previous result has been read - i.e. while the DATAVALID bit is set. This bit is cleared, along with the DATAVALID bit, whenever this register is read. This bit will contribute to an overrun interrupt/DMA trigger if the MODE bit (in SEQAA_CTRL) for the corresponding sequence is set to '0' (and if the overrun interrupt is enabled)."]
    #[must_use]
    #[inline(always)]
    pub const fn overrun(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set if a new conversion result is loaded into the RESULT field before a previous result has been read - i.e. while the DATAVALID bit is set. This bit is cleared, along with the DATAVALID bit, whenever this register is read. This bit will contribute to an overrun interrupt/DMA trigger if the MODE bit (in SEQAA_CTRL) for the corresponding sequence is set to '0' (and if the overrun interrupt is enabled)."]
    #[inline(always)]
    pub const fn set_overrun(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "This bit is set to '1' at the end of each conversion when a new result is loaded into the RESULT field. It is cleared whenever this register is read. This bit will cause a conversion-complete interrupt for the corresponding sequence if the MODE bit (in SEQA_CTRL) for that sequence is set to 0 (and if the interrupt is enabled)."]
    #[must_use]
    #[inline(always)]
    pub const fn datavalid(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set to '1' at the end of each conversion when a new result is loaded into the RESULT field. It is cleared whenever this register is read. This bit will cause a conversion-complete interrupt for the corresponding sequence if the MODE bit (in SEQA_CTRL) for that sequence is set to 0 (and if the interrupt is enabled)."]
    #[inline(always)]
    pub const fn set_datavalid(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for SeqGdat {
    #[inline(always)]
    fn default() -> SeqGdat {
        SeqGdat(0)
    }
}
impl core::fmt::Debug for SeqGdat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SeqGdat")
            .field("result", &self.result())
            .field("thcmprange", &self.thcmprange())
            .field("thcmpcross", &self.thcmpcross())
            .field("chn", &self.chn())
            .field("overrun", &self.overrun())
            .field("datavalid", &self.datavalid())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for SeqGdat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "SeqGdat {{ result: {=u16:?}, thcmprange: {=u8:?}, thcmpcross: {=u8:?}, chn: {=u8:?}, overrun: {=bool:?}, datavalid: {=bool:?} }}" , self . result () , self . thcmprange () , self . thcmpcross () , self . chn () , self . overrun () , self . datavalid ())
    }
}
#[doc = "ADC Startup register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Startup(pub u32);
impl Startup {
    #[doc = "ADC Enable bit. This bit can only be set to a 1 by software. It is cleared automatically whenever the ADC is powered down. This bit must not be set until at least 10 microseconds after the ADC is powered up (typically by altering a system-level ADC power control bit)."]
    #[must_use]
    #[inline(always)]
    pub const fn adc_ena(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "ADC Enable bit. This bit can only be set to a 1 by software. It is cleared automatically whenever the ADC is powered down. This bit must not be set until at least 10 microseconds after the ADC is powered up (typically by altering a system-level ADC power control bit)."]
    #[inline(always)]
    pub const fn set_adc_ena(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "ADC Initialization. After enabling the ADC (setting the ADC_ENA bit), the API routine will EITHER set this bit or the CALIB bit in the CALIB register, depending on whether or not calibration is required. Setting this bit will launch the 'dummy' conversion cycle that is required if a calibration is not performed. It will also reload the stored calibration value from a previous calibration unless the BYPASSCAL bit is set. This bit should only be set AFTER the ADC_ENA bit is set and after the CALIREQD bit is tested to determine whether a calibration or an ADC dummy conversion cycle is required. It should not be set during the same write that sets the ADC_ENA bit. This bit can only be set to a '1' by software. It is cleared automatically when the 'dummy' conversion cycle completes."]
    #[must_use]
    #[inline(always)]
    pub const fn adc_init(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "ADC Initialization. After enabling the ADC (setting the ADC_ENA bit), the API routine will EITHER set this bit or the CALIB bit in the CALIB register, depending on whether or not calibration is required. Setting this bit will launch the 'dummy' conversion cycle that is required if a calibration is not performed. It will also reload the stored calibration value from a previous calibration unless the BYPASSCAL bit is set. This bit should only be set AFTER the ADC_ENA bit is set and after the CALIREQD bit is tested to determine whether a calibration or an ADC dummy conversion cycle is required. It should not be set during the same write that sets the ADC_ENA bit. This bit can only be set to a '1' by software. It is cleared automatically when the 'dummy' conversion cycle completes."]
    #[inline(always)]
    pub const fn set_adc_init(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
}
impl Default for Startup {
    #[inline(always)]
    fn default() -> Startup {
        Startup(0)
    }
}
impl core::fmt::Debug for Startup {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Startup")
            .field("adc_ena", &self.adc_ena())
            .field("adc_init", &self.adc_init())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Startup {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Startup {{ adc_ena: {=bool:?}, adc_init: {=bool:?} }}",
            self.adc_ena(),
            self.adc_init()
        )
    }
}
#[doc = "ADC High Compare Threshold register 0: Contains the upper threshold level for automatic threshold comparison for any channels linked to threshold pair 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ThrHigh(pub u32);
impl ThrHigh {
    #[doc = "High threshold value against which ADC results will be compared."]
    #[must_use]
    #[inline(always)]
    pub const fn thrhigh(&self) -> u16 {
        let val = (self.0 >> 4usize) & 0x0fff;
        val as u16
    }
    #[doc = "High threshold value against which ADC results will be compared."]
    #[inline(always)]
    pub const fn set_thrhigh(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 4usize)) | (((val as u32) & 0x0fff) << 4usize);
    }
}
impl Default for ThrHigh {
    #[inline(always)]
    fn default() -> ThrHigh {
        ThrHigh(0)
    }
}
impl core::fmt::Debug for ThrHigh {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ThrHigh")
            .field("thrhigh", &self.thrhigh())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ThrHigh {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "ThrHigh {{ thrhigh: {=u16:?} }}", self.thrhigh())
    }
}
#[doc = "ADC Low Compare Threshold register 0: Contains the lower threshold level for automatic threshold comparison for any channels linked to threshold pair 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ThrLow(pub u32);
impl ThrLow {
    #[doc = "Low threshold value against which ADC results will be compared."]
    #[must_use]
    #[inline(always)]
    pub const fn thrlow(&self) -> u16 {
        let val = (self.0 >> 4usize) & 0x0fff;
        val as u16
    }
    #[doc = "Low threshold value against which ADC results will be compared."]
    #[inline(always)]
    pub const fn set_thrlow(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 4usize)) | (((val as u32) & 0x0fff) << 4usize);
    }
}
impl Default for ThrLow {
    #[inline(always)]
    fn default() -> ThrLow {
        ThrLow(0)
    }
}
impl core::fmt::Debug for ThrLow {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ThrLow")
            .field("thrlow", &self.thrlow())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ThrLow {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "ThrLow {{ thrlow: {=u16:?} }}", self.thrlow())
    }
}
