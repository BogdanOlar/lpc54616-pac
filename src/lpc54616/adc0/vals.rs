#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Adcmpinten0 {
    #[doc = "Disabled."]
    Disabled = 0x0,
    #[doc = "Outside threshold."]
    OutsideThreshold = 0x01,
    #[doc = "Crossing threshold."]
    CrossingThreshold = 0x02,
    _RESERVED_3 = 0x03,
}
impl Adcmpinten0 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Adcmpinten0 {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Adcmpinten0 {
    #[inline(always)]
    fn from(val: u8) -> Adcmpinten0 {
        Adcmpinten0::from_bits(val)
    }
}
impl From<Adcmpinten0> for u8 {
    #[inline(always)]
    fn from(val: Adcmpinten0) -> u8 {
        Adcmpinten0::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Asynmode {
    #[doc = "Synchronous mode. The ADC clock is derived from the system clock based on the divide value selected in the CLKDIV field. The ADC clock will be started in a controlled fashion in response to a trigger to eliminate any uncertainty in the launching of an ADC conversion in response to any synchronous (on-chip) trigger. In Synchronous mode with the SYNCBYPASS bit (in a sequence control register) set, sampling of the ADC input and start of conversion will initiate 2 system clocks after the leading edge of a (synchronous) trigger pulse."]
    SynchronousMode = 0x0,
    #[doc = "Asynchronous mode. The ADC clock is based on the output of the ADC clock divider ADCCLKSEL in the SYSCON block."]
    AsynchronousMode = 0x01,
}
impl Asynmode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Asynmode {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Asynmode {
    #[inline(always)]
    fn from(val: u8) -> Asynmode {
        Asynmode::from_bits(val)
    }
}
impl From<Asynmode> for u8 {
    #[inline(always)]
    fn from(val: Asynmode) -> u8 {
        Asynmode::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Bypasscal {
    #[doc = "Calibrate. The stored calibration value will be applied to the ADC during conversions to compensated for offset error. A calibration cycle must be performed each time the chip is powered-up. Re-calibration may be warranted periodically - especially if operating conditions have changed."]
    Calibrate = 0x0,
    #[doc = "Bypass calibration. Calibration is not utilized. Less time is required when enabling the ADC - particularly following chip power-up. Attempts to launch a calibration cycle are blocked when this bit is set."]
    BypassCalibration = 0x01,
}
impl Bypasscal {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Bypasscal {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Bypasscal {
    #[inline(always)]
    fn from(val: u8) -> Bypasscal {
        Bypasscal::from_bits(val)
    }
}
impl From<Bypasscal> for u8 {
    #[inline(always)]
    fn from(val: Bypasscal) -> u8 {
        Bypasscal::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ch0Thrsel {
    #[doc = "Threshold 0. Results for this channel will be compared against the threshold levels indicated in the THR0_LOW and THR0_HIGH registers."]
    Threshold0 = 0x0,
    #[doc = "Threshold 1. Results for this channel will be compared against the threshold levels indicated in the THR1_LOW and THR1_HIGH registers."]
    Threshold1 = 0x01,
}
impl Ch0Thrsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ch0Thrsel {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ch0Thrsel {
    #[inline(always)]
    fn from(val: u8) -> Ch0Thrsel {
        Ch0Thrsel::from_bits(val)
    }
}
impl From<Ch0Thrsel> for u8 {
    #[inline(always)]
    fn from(val: Ch0Thrsel) -> u8 {
        Ch0Thrsel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Lowprio {
    #[doc = "Low priority. Any B trigger which occurs while an A conversion sequence is active will be ignored and lost."]
    LowPriority = 0x0,
    #[doc = "High priority. Setting this bit to a 1 will permit any enabled B sequence trigger (including a B sequence software start) to immediately interrupt sequence A and launch a B sequence in it's place. The conversion currently in progress will be terminated. The A sequence that was interrupted will automatically resume after the B sequence completes. The channel whose conversion was terminated will be re-sampled and the conversion sequence will resume from that point."]
    HighPriority = 0x01,
}
impl Lowprio {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Lowprio {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Lowprio {
    #[inline(always)]
    fn from(val: u8) -> Lowprio {
        Lowprio::from_bits(val)
    }
}
impl From<Lowprio> for u8 {
    #[inline(always)]
    fn from(val: Lowprio) -> u8 {
        Lowprio::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mode {
    #[doc = "End of conversion. The sequence A interrupt/DMA trigger will be set at the end of each individual ADC conversion performed under sequence A. This flag will mirror the DATAVALID bit in the SEQA_GDAT register. The OVERRUN bit in the SEQA_GDAT register will contribute to generation of an overrun interrupt/DMA trigger if enabled."]
    EndOfConversion = 0x0,
    #[doc = "End of sequence. The sequence A interrupt/DMA trigger will be set when the entire set of sequence-A conversions completes. This flag will need to be explicitly cleared by software or by the DMA-clear signal in this mode. The OVERRUN bit in the SEQA_GDAT register will NOT contribute to generation of an overrun interrupt/DMA trigger since it is assumed this register may not be utilized in this mode."]
    EndOfSequence = 0x01,
}
impl Mode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Mode {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Mode {
    #[inline(always)]
    fn from(val: u8) -> Mode {
        Mode::from_bits(val)
    }
}
impl From<Mode> for u8 {
    #[inline(always)]
    fn from(val: Mode) -> u8 {
        Mode::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum OvrInten {
    #[doc = "Disabled. The overrun interrupt is disabled."]
    Disabled = 0x0,
    #[doc = "Enabled. The overrun interrupt is enabled. Detection of an overrun condition on any of the 12 channel data registers will cause an overrun interrupt/DMA trigger. In addition, if the MODE bit for a particular sequence is 0, then an overrun in the global data register for that sequence will also cause this interrupt/DMA trigger to be asserted."]
    Enabled = 0x01,
}
impl OvrInten {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> OvrInten {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for OvrInten {
    #[inline(always)]
    fn from(val: u8) -> OvrInten {
        OvrInten::from_bits(val)
    }
}
impl From<OvrInten> for u8 {
    #[inline(always)]
    fn from(val: OvrInten) -> u8 {
        OvrInten::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Resol {
    #[doc = "6-bit resolution. An ADC conversion requires 9 ADC clocks, plus any clocks specified by the TSAMP field."]
    Resolution6Bit = 0x0,
    #[doc = "8-bit resolution. An ADC conversion requires 11 ADC clocks, plus any clocks specified by the TSAMP field."]
    Resolution8Bit = 0x01,
    #[doc = "10-bit resolution. An ADC conversion requires 13 ADC clocks, plus any clocks specified by the TSAMP field."]
    Resolution10Bit = 0x02,
    #[doc = "12-bit resolution. An ADC conversion requires 15 ADC clocks, plus any clocks specified by the TSAMP field."]
    Resolution12Bit = 0x03,
}
impl Resol {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Resol {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Resol {
    #[inline(always)]
    fn from(val: u8) -> Resol {
        Resol::from_bits(val)
    }
}
impl From<Resol> for u8 {
    #[inline(always)]
    fn from(val: Resol) -> u8 {
        Resol::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Sel {
    #[doc = "ADC0_IN0 function."]
    Adc0In0 = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    #[doc = "Internal temperature sensor."]
    TemperatureSensor = 0x03,
}
impl Sel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Sel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Sel {
    #[inline(always)]
    fn from(val: u8) -> Sel {
        Sel::from_bits(val)
    }
}
impl From<Sel> for u8 {
    #[inline(always)]
    fn from(val: Sel) -> u8 {
        Sel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SeqEna {
    #[doc = "Disabled. Sequence n is disabled. Sequence n triggers are ignored. If this bit is cleared while sequence n is in progress, the sequence will be halted at the end of the current conversion. After the sequence is re-enabled, a new trigger will be required to restart the sequence beginning with the next enabled channel."]
    Disabled = 0x0,
    #[doc = "Enabled. Sequence n is enabled."]
    Enabled = 0x01,
}
impl SeqEna {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SeqEna {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SeqEna {
    #[inline(always)]
    fn from(val: u8) -> SeqEna {
        SeqEna::from_bits(val)
    }
}
impl From<SeqEna> for u8 {
    #[inline(always)]
    fn from(val: SeqEna) -> u8 {
        SeqEna::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SeqaInten {
    #[doc = "Disabled. The sequence A interrupt/DMA trigger is disabled."]
    Disabled = 0x0,
    #[doc = "Enabled. The sequence A interrupt/DMA trigger is enabled and will be asserted either upon completion of each individual conversion performed as part of sequence A, or upon completion of the entire A sequence of conversions, depending on the MODE bit in the SEQA_CTRL register."]
    Enabled = 0x01,
}
impl SeqaInten {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SeqaInten {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SeqaInten {
    #[inline(always)]
    fn from(val: u8) -> SeqaInten {
        SeqaInten::from_bits(val)
    }
}
impl From<SeqaInten> for u8 {
    #[inline(always)]
    fn from(val: SeqaInten) -> u8 {
        SeqaInten::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SeqbInten {
    #[doc = "Disabled. The sequence B interrupt/DMA trigger is disabled."]
    Disabled = 0x0,
    #[doc = "Enabled. The sequence B interrupt/DMA trigger is enabled and will be asserted either upon completion of each individual conversion performed as part of sequence B, or upon completion of the entire B sequence of conversions, depending on the MODE bit in the SEQB_CTRL register."]
    Enabled = 0x01,
}
impl SeqbInten {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SeqbInten {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SeqbInten {
    #[inline(always)]
    fn from(val: u8) -> SeqbInten {
        SeqbInten::from_bits(val)
    }
}
impl From<SeqbInten> for u8 {
    #[inline(always)]
    fn from(val: SeqbInten) -> u8 {
        SeqbInten::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Syncbypass {
    #[doc = "Enable trigger synchronization. The hardware trigger bypass is not enabled."]
    EnableTriggerSynch = 0x0,
    #[doc = "Bypass trigger synchronization. The hardware trigger bypass is enabled."]
    BypassTriggerSynch = 0x01,
}
impl Syncbypass {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Syncbypass {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Syncbypass {
    #[inline(always)]
    fn from(val: u8) -> Syncbypass {
        Syncbypass::from_bits(val)
    }
}
impl From<Syncbypass> for u8 {
    #[inline(always)]
    fn from(val: Syncbypass) -> u8 {
        Syncbypass::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Trigpol {
    #[doc = "Negative edge. A negative edge launches the conversion sequence on the selected trigger input."]
    NegativeEdge = 0x0,
    #[doc = "Positive edge. A positive edge launches the conversion sequence on the selected trigger input."]
    PositiveEdge = 0x01,
}
impl Trigpol {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Trigpol {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Trigpol {
    #[inline(always)]
    fn from(val: u8) -> Trigpol {
        Trigpol::from_bits(val)
    }
}
impl From<Trigpol> for u8 {
    #[inline(always)]
    fn from(val: Trigpol) -> u8 {
        Trigpol::to_bits(val)
    }
}
