#[doc = "Address register for automatic address matching."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Addr(pub u32);
impl Addr {
    #[doc = "8-bit address used with automatic address matching. Used when address detection is enabled (ADDRDET in CTL = 1) and automatic address matching is enabled (AUTOADDR in CFG = 1)."]
    #[must_use]
    #[inline(always)]
    pub const fn address(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "8-bit address used with automatic address matching. Used when address detection is enabled (ADDRDET in CTL = 1) and automatic address matching is enabled (AUTOADDR in CFG = 1)."]
    #[inline(always)]
    pub const fn set_address(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Addr {
    #[inline(always)]
    fn default() -> Addr {
        Addr(0)
    }
}
impl core::fmt::Debug for Addr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Addr")
            .field("address", &self.address())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Addr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Addr {{ address: {=u8:?} }}", self.address())
    }
}
#[doc = "Baud Rate Generator register. 16-bit integer baud rate divisor value."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Brg(pub u32);
impl Brg {
    #[doc = "This value is used to divide the USART input clock to determine the baud rate, based on the input clock from the FRG. 0 = FCLK is used directly by the USART function. 1 = FCLK is divided by 2 before use by the USART function. 2 = FCLK is divided by 3 before use by the USART function. 0xFFFF = FCLK is divided by 65,536 before use by the USART function."]
    #[must_use]
    #[inline(always)]
    pub const fn brgval(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "This value is used to divide the USART input clock to determine the baud rate, based on the input clock from the FRG. 0 = FCLK is used directly by the USART function. 1 = FCLK is divided by 2 before use by the USART function. 2 = FCLK is divided by 3 before use by the USART function. 0xFFFF = FCLK is divided by 65,536 before use by the USART function."]
    #[inline(always)]
    pub const fn set_brgval(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Brg {
    #[inline(always)]
    fn default() -> Brg {
        Brg(0)
    }
}
impl core::fmt::Debug for Brg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Brg")
            .field("brgval", &self.brgval())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Brg {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Brg {{ brgval: {=u16:?} }}", self.brgval())
    }
}
#[doc = "Configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cfg(pub u32);
impl Cfg {
    #[doc = "Enable. 0 resets the USART state machine and counters and disables its interrupts and DMA; configuration bits are kept."]
    #[must_use]
    #[inline(always)]
    pub const fn enable(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Enable. 0 resets the USART state machine and counters and disables its interrupts and DMA; configuration bits are kept."]
    #[inline(always)]
    pub const fn set_enable(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Data length."]
    #[must_use]
    #[inline(always)]
    pub const fn datalen(&self) -> super::vals::Datalen {
        let val = (self.0 >> 2usize) & 0x03;
        super::vals::Datalen::from_bits(val as u8)
    }
    #[doc = "Data length."]
    #[inline(always)]
    pub const fn set_datalen(&mut self, val: super::vals::Datalen) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
    }
    #[doc = "Parity."]
    #[must_use]
    #[inline(always)]
    pub const fn paritysel(&self) -> super::vals::Paritysel {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Paritysel::from_bits(val as u8)
    }
    #[doc = "Parity."]
    #[inline(always)]
    pub const fn set_paritysel(&mut self, val: super::vals::Paritysel) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Stop bits sent (one is enough to receive). Use 2 only in asynchronous mode."]
    #[must_use]
    #[inline(always)]
    pub const fn stoplen(&self) -> super::vals::Stoplen {
        let val = (self.0 >> 6usize) & 0x01;
        super::vals::Stoplen::from_bits(val as u8)
    }
    #[doc = "Stop bits sent (one is enough to receive). Use 2 only in asynchronous mode."]
    #[inline(always)]
    pub const fn set_stoplen(&mut self, val: super::vals::Stoplen) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val.to_bits() as u32) & 0x01) << 6usize);
    }
    #[doc = "Clock the BRG from the 32 kHz RTC oscillator, with special bit timing."]
    #[must_use]
    #[inline(always)]
    pub const fn mode32k(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Clock the BRG from the 32 kHz RTC oscillator, with special bit timing."]
    #[inline(always)]
    pub const fn set_mode32k(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "LIN break detection and generation."]
    #[must_use]
    #[inline(always)]
    pub const fn linmode(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "LIN break detection and generation."]
    #[inline(always)]
    pub const fn set_linmode(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Hardware flow control: the transmitter waits for CTS (or its own RTS in loopback)."]
    #[must_use]
    #[inline(always)]
    pub const fn ctsen(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Hardware flow control: the transmitter waits for CTS (or its own RTS in loopback)."]
    #[inline(always)]
    pub const fn set_ctsen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Synchronous mode (false: asynchronous)."]
    #[must_use]
    #[inline(always)]
    pub const fn syncen(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Synchronous mode (false: asynchronous)."]
    #[inline(always)]
    pub const fn set_syncen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Edge of SCLK that samples RXD in synchronous mode."]
    #[must_use]
    #[inline(always)]
    pub const fn clkpol(&self) -> super::vals::Clkpol {
        let val = (self.0 >> 12usize) & 0x01;
        super::vals::Clkpol::from_bits(val as u8)
    }
    #[doc = "Edge of SCLK that samples RXD in synchronous mode."]
    #[inline(always)]
    pub const fn set_clkpol(&mut self, val: super::vals::Clkpol) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val.to_bits() as u32) & 0x01) << 12usize);
    }
    #[doc = "Synchronous master or slave."]
    #[must_use]
    #[inline(always)]
    pub const fn syncmst(&self) -> super::vals::Syncmst {
        let val = (self.0 >> 14usize) & 0x01;
        super::vals::Syncmst::from_bits(val as u8)
    }
    #[doc = "Synchronous master or slave."]
    #[inline(always)]
    pub const fn set_syncmst(&mut self, val: super::vals::Syncmst) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val.to_bits() as u32) & 0x01) << 14usize);
    }
    #[doc = "Loopback: TXD is connected to RXD internally (and RTS to CTS); TXD and RTS still appear on the pins."]
    #[must_use]
    #[inline(always)]
    pub const fn loop_(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Loopback: TXD is connected to RXD internally (and RTS to CTS); TXD and RTS still appear on the pins."]
    #[inline(always)]
    pub const fn set_loop_(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "RS-485: keep the output enable asserted one more character time after the last stop bit."]
    #[must_use]
    #[inline(always)]
    pub const fn oeta(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "RS-485: keep the output enable asserted one more character time after the last stop bit."]
    #[inline(always)]
    pub const fn set_oeta(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Hardware address matching against addr (with ctl.addrdet); false: software matching."]
    #[must_use]
    #[inline(always)]
    pub const fn autoaddr(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Hardware address matching against addr (with ctl.addrdet); false: software matching."]
    #[inline(always)]
    pub const fn set_autoaddr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "RTS is the RS-485 transceiver output enable (false: RTS is flow control)."]
    #[must_use]
    #[inline(always)]
    pub const fn oesel(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "RTS is the RS-485 transceiver output enable (false: RTS is flow control)."]
    #[inline(always)]
    pub const fn set_oesel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "RS-485 output enable is active high (false: active low)."]
    #[must_use]
    #[inline(always)]
    pub const fn oepol(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "RS-485 output enable is active high (false: active low)."]
    #[inline(always)]
    pub const fn set_oepol(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Invert RX (rest level 0)."]
    #[must_use]
    #[inline(always)]
    pub const fn rxpol(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Invert RX (rest level 0)."]
    #[inline(always)]
    pub const fn set_rxpol(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Invert TX (rest level 0)."]
    #[must_use]
    #[inline(always)]
    pub const fn txpol(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "Invert TX (rest level 0)."]
    #[inline(always)]
    pub const fn set_txpol(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
}
impl Default for Cfg {
    #[inline(always)]
    fn default() -> Cfg {
        Cfg(0)
    }
}
impl core::fmt::Debug for Cfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cfg")
            .field("enable", &self.enable())
            .field("datalen", &self.datalen())
            .field("paritysel", &self.paritysel())
            .field("stoplen", &self.stoplen())
            .field("mode32k", &self.mode32k())
            .field("linmode", &self.linmode())
            .field("ctsen", &self.ctsen())
            .field("syncen", &self.syncen())
            .field("clkpol", &self.clkpol())
            .field("syncmst", &self.syncmst())
            .field("loop_", &self.loop_())
            .field("oeta", &self.oeta())
            .field("autoaddr", &self.autoaddr())
            .field("oesel", &self.oesel())
            .field("oepol", &self.oepol())
            .field("rxpol", &self.rxpol())
            .field("txpol", &self.txpol())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cfg {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Cfg {{ enable: {=bool:?}, datalen: {:?}, paritysel: {:?}, stoplen: {:?}, mode32k: {=bool:?}, linmode: {=bool:?}, ctsen: {=bool:?}, syncen: {=bool:?}, clkpol: {:?}, syncmst: {:?}, loop_: {=bool:?}, oeta: {=bool:?}, autoaddr: {=bool:?}, oesel: {=bool:?}, oepol: {=bool:?}, rxpol: {=bool:?}, txpol: {=bool:?} }}" , self . enable () , self . datalen () , self . paritysel () , self . stoplen () , self . mode32k () , self . linmode () , self . ctsen () , self . syncen () , self . clkpol () , self . syncmst () , self . loop_ () , self . oeta () , self . autoaddr () , self . oesel () , self . oepol () , self . rxpol () , self . txpol ())
    }
}
#[doc = "Control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctl(pub u32);
impl Ctl {
    #[doc = "Send a continuous break until cleared. To avoid corrupting a character, set txdis first and wait for stat.txdisstat."]
    #[must_use]
    #[inline(always)]
    pub const fn txbrken(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Send a continuous break until cleared. To avoid corrupting a character, set txdis first and wait for stat.txdisstat."]
    #[inline(always)]
    pub const fn set_txbrken(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Address detect: ignore received data whose MSB (9th bit) is 0. Software clears it once its address is seen."]
    #[must_use]
    #[inline(always)]
    pub const fn addrdet(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Address detect: ignore received data whose MSB (9th bit) is 0. Software clears it once its address is seen."]
    #[inline(always)]
    pub const fn set_addrdet(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Disable the transmitter after the current character (software flow control). stat.txdisstat says when it is idle."]
    #[must_use]
    #[inline(always)]
    pub const fn txdis(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Disable the transmitter after the current character (software flow control). stat.txdisstat says when it is idle."]
    #[inline(always)]
    pub const fn set_txdis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Synchronous mode: run SCLK continuously, so data can be received without sending."]
    #[must_use]
    #[inline(always)]
    pub const fn cc(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Synchronous mode: run SCLK continuously, so data can be received without sending."]
    #[inline(always)]
    pub const fn set_cc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Clear cc (and this bit) automatically after a complete character is received."]
    #[must_use]
    #[inline(always)]
    pub const fn clrcconrx(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Clear cc (and this bit) automatically after a complete character is received."]
    #[inline(always)]
    pub const fn set_clrcconrx(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Autobaud: measure the next start bit and set BRG from it. Set only while the receiver is idle; cleared by the hardware when done or on stat.aberr."]
    #[must_use]
    #[inline(always)]
    pub const fn autobaud(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Autobaud: measure the next start bit and set BRG from it. Set only while the receiver is idle; cleared by the hardware when done or on stat.aberr."]
    #[inline(always)]
    pub const fn set_autobaud(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
}
impl Default for Ctl {
    #[inline(always)]
    fn default() -> Ctl {
        Ctl(0)
    }
}
impl core::fmt::Debug for Ctl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ctl")
            .field("txbrken", &self.txbrken())
            .field("addrdet", &self.addrdet())
            .field("txdis", &self.txdis())
            .field("cc", &self.cc())
            .field("clrcconrx", &self.clrcconrx())
            .field("autobaud", &self.autobaud())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ctl {{ txbrken: {=bool:?}, addrdet: {=bool:?}, txdis: {=bool:?}, cc: {=bool:?}, clrcconrx: {=bool:?}, autobaud: {=bool:?} }}" , self . txbrken () , self . addrdet () , self . txdis () , self . cc () , self . clrcconrx () , self . autobaud ())
    }
}
#[doc = "FIFO configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fifocfg(pub u32);
impl Fifocfg {
    #[doc = "Enable the TX FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn enabletx(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Enable the TX FIFO."]
    #[inline(always)]
    pub const fn set_enabletx(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Enable the RX FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn enablerx(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Enable the RX FIFO."]
    #[inline(always)]
    pub const fn set_enablerx(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "FIFO size: 0 = 16 entries of 8 bits (the only USART value). Read-only."]
    #[must_use]
    #[inline(always)]
    pub const fn size(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x03;
        val as u8
    }
    #[doc = "FIFO size: 0 = 16 entries of 8 bits (the only USART value). Read-only."]
    #[inline(always)]
    pub const fn set_size(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val as u32) & 0x03) << 4usize);
    }
    #[doc = "Request TX DMA while the TX FIFO is not full."]
    #[must_use]
    #[inline(always)]
    pub const fn dmatx(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Request TX DMA while the TX FIFO is not full."]
    #[inline(always)]
    pub const fn set_dmatx(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Request RX DMA while the RX FIFO is not empty."]
    #[must_use]
    #[inline(always)]
    pub const fn dmarx(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Request RX DMA while the RX FIFO is not empty."]
    #[inline(always)]
    pub const fn set_dmarx(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Wake the device for DMA when the TX FIFO level reaches fifotrig.txlvl, even with the txlvl interrupt disabled."]
    #[must_use]
    #[inline(always)]
    pub const fn waketx(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Wake the device for DMA when the TX FIFO level reaches fifotrig.txlvl, even with the txlvl interrupt disabled."]
    #[inline(always)]
    pub const fn set_waketx(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Wake the device for DMA when the RX FIFO level reaches fifotrig.rxlvl, even with the rxlvl interrupt disabled."]
    #[must_use]
    #[inline(always)]
    pub const fn wakerx(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Wake the device for DMA when the RX FIFO level reaches fifotrig.rxlvl, even with the rxlvl interrupt disabled."]
    #[inline(always)]
    pub const fn set_wakerx(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Write 1 to empty the TX FIFO. Write-only."]
    #[must_use]
    #[inline(always)]
    pub const fn emptytx(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Write 1 to empty the TX FIFO. Write-only."]
    #[inline(always)]
    pub const fn set_emptytx(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Write 1 to empty the RX FIFO. Write-only."]
    #[must_use]
    #[inline(always)]
    pub const fn emptyrx(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Write 1 to empty the RX FIFO. Write-only."]
    #[inline(always)]
    pub const fn set_emptyrx(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Debugger reads of fiford pop the FIFO too (false: they don't). In the SVD and SDK; UM10912 lists bit 18 as reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn popdbg(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Debugger reads of fiford pop the FIFO too (false: they don't). In the SVD and SDK; UM10912 lists bit 18 as reserved."]
    #[inline(always)]
    pub const fn set_popdbg(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
}
impl Default for Fifocfg {
    #[inline(always)]
    fn default() -> Fifocfg {
        Fifocfg(0)
    }
}
impl core::fmt::Debug for Fifocfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fifocfg")
            .field("enabletx", &self.enabletx())
            .field("enablerx", &self.enablerx())
            .field("size", &self.size())
            .field("dmatx", &self.dmatx())
            .field("dmarx", &self.dmarx())
            .field("waketx", &self.waketx())
            .field("wakerx", &self.wakerx())
            .field("emptytx", &self.emptytx())
            .field("emptyrx", &self.emptyrx())
            .field("popdbg", &self.popdbg())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fifocfg {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Fifocfg {{ enabletx: {=bool:?}, enablerx: {=bool:?}, size: {=u8:?}, dmatx: {=bool:?}, dmarx: {=bool:?}, waketx: {=bool:?}, wakerx: {=bool:?}, emptytx: {=bool:?}, emptyrx: {=bool:?}, popdbg: {=bool:?} }}" , self . enabletx () , self . enablerx () , self . size () , self . dmatx () , self . dmarx () , self . waketx () , self . wakerx () , self . emptytx () , self . emptyrx () , self . popdbg ())
    }
}
#[doc = "FIFO interrupt enables."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fifointenset(pub u32);
impl Fifointenset {
    #[doc = "TX FIFO error (fifostat.txerr)."]
    #[must_use]
    #[inline(always)]
    pub const fn txerr(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "TX FIFO error (fifostat.txerr)."]
    #[inline(always)]
    pub const fn set_txerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "RX FIFO overflow (fifostat.rxerr)."]
    #[must_use]
    #[inline(always)]
    pub const fn rxerr(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "RX FIFO overflow (fifostat.rxerr)."]
    #[inline(always)]
    pub const fn set_rxerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "TX FIFO level reached fifotrig.txlvl (needs fifotrig.txlvlena)."]
    #[must_use]
    #[inline(always)]
    pub const fn txlvl(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "TX FIFO level reached fifotrig.txlvl (needs fifotrig.txlvlena)."]
    #[inline(always)]
    pub const fn set_txlvl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "RX FIFO level reached fifotrig.rxlvl (needs fifotrig.rxlvlena)."]
    #[must_use]
    #[inline(always)]
    pub const fn rxlvl(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "RX FIFO level reached fifotrig.rxlvl (needs fifotrig.rxlvlena)."]
    #[inline(always)]
    pub const fn set_rxlvl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
}
impl Default for Fifointenset {
    #[inline(always)]
    fn default() -> Fifointenset {
        Fifointenset(0)
    }
}
impl core::fmt::Debug for Fifointenset {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fifointenset")
            .field("txerr", &self.txerr())
            .field("rxerr", &self.rxerr())
            .field("txlvl", &self.txlvl())
            .field("rxlvl", &self.rxlvl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fifointenset {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Fifointenset {{ txerr: {=bool:?}, rxerr: {=bool:?}, txlvl: {=bool:?}, rxlvl: {=bool:?} }}" , self . txerr () , self . rxerr () , self . txlvl () , self . rxlvl ())
    }
}
#[doc = "FIFO interrupt status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fifointstat(pub u32);
impl Fifointstat {
    #[doc = "TX FIFO error."]
    #[must_use]
    #[inline(always)]
    pub const fn txerr(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "TX FIFO error."]
    #[inline(always)]
    pub const fn set_txerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "RX FIFO error."]
    #[must_use]
    #[inline(always)]
    pub const fn rxerr(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "RX FIFO error."]
    #[inline(always)]
    pub const fn set_rxerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Transmit FIFO level interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn txlvl(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit FIFO level interrupt."]
    #[inline(always)]
    pub const fn set_txlvl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Receive FIFO level interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn rxlvl(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Receive FIFO level interrupt."]
    #[inline(always)]
    pub const fn set_rxlvl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Peripheral interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn perint(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Peripheral interrupt."]
    #[inline(always)]
    pub const fn set_perint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
}
impl Default for Fifointstat {
    #[inline(always)]
    fn default() -> Fifointstat {
        Fifointstat(0)
    }
}
impl core::fmt::Debug for Fifointstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fifointstat")
            .field("txerr", &self.txerr())
            .field("rxerr", &self.rxerr())
            .field("txlvl", &self.txlvl())
            .field("rxlvl", &self.rxlvl())
            .field("perint", &self.perint())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fifointstat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Fifointstat {{ txerr: {=bool:?}, rxerr: {=bool:?}, txlvl: {=bool:?}, rxlvl: {=bool:?}, perint: {=bool:?} }}" , self . txerr () , self . rxerr () , self . txlvl () , self . rxlvl () , self . perint ())
    }
}
#[doc = "FIFO read data."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fiford(pub u32);
impl Fiford {
    #[doc = "Received data from the FIFO. The number of bits used depends on the DATALEN and PARITYSEL settings."]
    #[must_use]
    #[inline(always)]
    pub const fn rxdata(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x01ff;
        val as u16
    }
    #[doc = "Received data from the FIFO. The number of bits used depends on the DATALEN and PARITYSEL settings."]
    #[inline(always)]
    pub const fn set_rxdata(&mut self, val: u16) {
        self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
    }
    #[doc = "Framing Error status flag. This bit reflects the status for the data it is read along with from the FIFO, and indicates that the character was received with a missing stop bit at the expected location. This could be an indication of a baud rate or configuration mismatch with the transmitting source."]
    #[must_use]
    #[inline(always)]
    pub const fn framerr(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Framing Error status flag. This bit reflects the status for the data it is read along with from the FIFO, and indicates that the character was received with a missing stop bit at the expected location. This could be an indication of a baud rate or configuration mismatch with the transmitting source."]
    #[inline(always)]
    pub const fn set_framerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Parity Error status flag. This bit reflects the status for the data it is read along with from the FIFO. This bit will be set when a parity error is detected in a received character."]
    #[must_use]
    #[inline(always)]
    pub const fn parityerr(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Parity Error status flag. This bit reflects the status for the data it is read along with from the FIFO. This bit will be set when a parity error is detected in a received character."]
    #[inline(always)]
    pub const fn set_parityerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Received Noise flag. See description of the RxNoiseInt bit in Table 354."]
    #[must_use]
    #[inline(always)]
    pub const fn rxnoise(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Received Noise flag. See description of the RxNoiseInt bit in Table 354."]
    #[inline(always)]
    pub const fn set_rxnoise(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
}
impl Default for Fiford {
    #[inline(always)]
    fn default() -> Fiford {
        Fiford(0)
    }
}
impl core::fmt::Debug for Fiford {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fiford")
            .field("rxdata", &self.rxdata())
            .field("framerr", &self.framerr())
            .field("parityerr", &self.parityerr())
            .field("rxnoise", &self.rxnoise())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fiford {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Fiford {{ rxdata: {=u16:?}, framerr: {=bool:?}, parityerr: {=bool:?}, rxnoise: {=bool:?} }}" , self . rxdata () , self . framerr () , self . parityerr () , self . rxnoise ())
    }
}
#[doc = "FIFO status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fifostat(pub u32);
impl Fifostat {
    #[doc = "TX FIFO error. Will be set if a transmit FIFO error occurs. This could be an overflow caused by pushing data into a full FIFO, or by an underflow if the FIFO is empty when data is needed. Cleared by writing a 1 to this bit."]
    #[must_use]
    #[inline(always)]
    pub const fn txerr(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "TX FIFO error. Will be set if a transmit FIFO error occurs. This could be an overflow caused by pushing data into a full FIFO, or by an underflow if the FIFO is empty when data is needed. Cleared by writing a 1 to this bit."]
    #[inline(always)]
    pub const fn set_txerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "RX FIFO error. Will be set if a receive FIFO overflow occurs, caused by software or DMA not emptying the FIFO fast enough. Cleared by writing a 1 to this bit."]
    #[must_use]
    #[inline(always)]
    pub const fn rxerr(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "RX FIFO error. Will be set if a receive FIFO overflow occurs, caused by software or DMA not emptying the FIFO fast enough. Cleared by writing a 1 to this bit."]
    #[inline(always)]
    pub const fn set_rxerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Peripheral interrupt. When 1, this indicates that the peripheral function has asserted an interrupt. The details can be found by reading the peripheral's STAT register."]
    #[must_use]
    #[inline(always)]
    pub const fn perint(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Peripheral interrupt. When 1, this indicates that the peripheral function has asserted an interrupt. The details can be found by reading the peripheral's STAT register."]
    #[inline(always)]
    pub const fn set_perint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Transmit FIFO empty. When 1, the transmit FIFO is empty. The peripheral may still be processing the last piece of data."]
    #[must_use]
    #[inline(always)]
    pub const fn txempty(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit FIFO empty. When 1, the transmit FIFO is empty. The peripheral may still be processing the last piece of data."]
    #[inline(always)]
    pub const fn set_txempty(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Transmit FIFO not full. When 1, the transmit FIFO is not full, so more data can be written. When 0, the transmit FIFO is full and another write would cause it to overflow."]
    #[must_use]
    #[inline(always)]
    pub const fn txnotfull(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit FIFO not full. When 1, the transmit FIFO is not full, so more data can be written. When 0, the transmit FIFO is full and another write would cause it to overflow."]
    #[inline(always)]
    pub const fn set_txnotfull(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Receive FIFO not empty. When 1, the receive FIFO is not empty, so data can be read. When 0, the receive FIFO is empty."]
    #[must_use]
    #[inline(always)]
    pub const fn rxnotempty(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Receive FIFO not empty. When 1, the receive FIFO is not empty, so data can be read. When 0, the receive FIFO is empty."]
    #[inline(always)]
    pub const fn set_rxnotempty(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Receive FIFO full. When 1, the receive FIFO is full. Data needs to be read out to prevent the peripheral from causing an overflow."]
    #[must_use]
    #[inline(always)]
    pub const fn rxfull(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Receive FIFO full. When 1, the receive FIFO is full. Data needs to be read out to prevent the peripheral from causing an overflow."]
    #[inline(always)]
    pub const fn set_rxfull(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Transmit FIFO current level. A 0 means the TX FIFO is currently empty, and the TXEMPTY and TXNOTFULL flags will be 1. Other values tell how much data is actually in the TX FIFO at the point where the read occurs. If the TX FIFO is full, the TXEMPTY and TXNOTFULL flags will be 0."]
    #[must_use]
    #[inline(always)]
    pub const fn txlvl(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x1f;
        val as u8
    }
    #[doc = "Transmit FIFO current level. A 0 means the TX FIFO is currently empty, and the TXEMPTY and TXNOTFULL flags will be 1. Other values tell how much data is actually in the TX FIFO at the point where the read occurs. If the TX FIFO is full, the TXEMPTY and TXNOTFULL flags will be 0."]
    #[inline(always)]
    pub const fn set_txlvl(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 8usize)) | (((val as u32) & 0x1f) << 8usize);
    }
    #[doc = "Receive FIFO current level. A 0 means the RX FIFO is currently empty, and the RXFULL and RXNOTEMPTY flags will be 0. Other values tell how much data is actually in the RX FIFO at the point where the read occurs. If the RX FIFO is full, the RXFULL and RXNOTEMPTY flags will be 1."]
    #[must_use]
    #[inline(always)]
    pub const fn rxlvl(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x1f;
        val as u8
    }
    #[doc = "Receive FIFO current level. A 0 means the RX FIFO is currently empty, and the RXFULL and RXNOTEMPTY flags will be 0. Other values tell how much data is actually in the RX FIFO at the point where the read occurs. If the RX FIFO is full, the RXFULL and RXNOTEMPTY flags will be 1."]
    #[inline(always)]
    pub const fn set_rxlvl(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 16usize)) | (((val as u32) & 0x1f) << 16usize);
    }
}
impl Default for Fifostat {
    #[inline(always)]
    fn default() -> Fifostat {
        Fifostat(0)
    }
}
impl core::fmt::Debug for Fifostat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fifostat")
            .field("txerr", &self.txerr())
            .field("rxerr", &self.rxerr())
            .field("perint", &self.perint())
            .field("txempty", &self.txempty())
            .field("txnotfull", &self.txnotfull())
            .field("rxnotempty", &self.rxnotempty())
            .field("rxfull", &self.rxfull())
            .field("txlvl", &self.txlvl())
            .field("rxlvl", &self.rxlvl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fifostat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Fifostat {{ txerr: {=bool:?}, rxerr: {=bool:?}, perint: {=bool:?}, txempty: {=bool:?}, txnotfull: {=bool:?}, rxnotempty: {=bool:?}, rxfull: {=bool:?}, txlvl: {=u8:?}, rxlvl: {=u8:?} }}" , self . txerr () , self . rxerr () , self . perint () , self . txempty () , self . txnotfull () , self . rxnotempty () , self . rxfull () , self . txlvl () , self . rxlvl ())
    }
}
#[doc = "FIFO trigger settings for interrupt and DMA request."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fifotrig(pub u32);
impl Fifotrig {
    #[doc = "Transmit FIFO level trigger enable. This trigger will become an interrupt if enabled in FIFOINTENSET, or a DMA trigger if DMATX in FIFOCFG is set."]
    #[must_use]
    #[inline(always)]
    pub const fn txlvlena(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit FIFO level trigger enable. This trigger will become an interrupt if enabled in FIFOINTENSET, or a DMA trigger if DMATX in FIFOCFG is set."]
    #[inline(always)]
    pub const fn set_txlvlena(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Receive FIFO level trigger enable. This trigger will become an interrupt if enabled in FIFOINTENSET, or a DMA trigger if DMARX in FIFOCFG is set."]
    #[must_use]
    #[inline(always)]
    pub const fn rxlvlena(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Receive FIFO level trigger enable. This trigger will become an interrupt if enabled in FIFOINTENSET, or a DMA trigger if DMARX in FIFOCFG is set."]
    #[inline(always)]
    pub const fn set_rxlvlena(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Transmit FIFO level trigger point. This field is used only when TXLVLENA = 1. If enabled to do so, the FIFO level can wake up the device just enough to perform DMA, then return to the reduced power mode. See Hardware Wake-up control register. 0 = trigger when the TX FIFO becomes empty. 1 = trigger when the TX FIFO level decreases to one entry. 15 = trigger when the TX FIFO level decreases to 15 entries (is no longer full)."]
    #[must_use]
    #[inline(always)]
    pub const fn txlvl(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x0f;
        val as u8
    }
    #[doc = "Transmit FIFO level trigger point. This field is used only when TXLVLENA = 1. If enabled to do so, the FIFO level can wake up the device just enough to perform DMA, then return to the reduced power mode. See Hardware Wake-up control register. 0 = trigger when the TX FIFO becomes empty. 1 = trigger when the TX FIFO level decreases to one entry. 15 = trigger when the TX FIFO level decreases to 15 entries (is no longer full)."]
    #[inline(always)]
    pub const fn set_txlvl(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
    }
    #[doc = "Receive FIFO level trigger point. The RX FIFO level is checked when a new piece of data is received. This field is used only when RXLVLENA = 1. If enabled to do so, the FIFO level can wake up the device just enough to perform DMA, then return to the reduced power mode. See Hardware Wake-up control register. 0 = trigger when the RX FIFO has received one entry (is no longer empty). 1 = trigger when the RX FIFO has received two entries. 15 = trigger when the RX FIFO has received 16 entries (has become full)."]
    #[must_use]
    #[inline(always)]
    pub const fn rxlvl(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x0f;
        val as u8
    }
    #[doc = "Receive FIFO level trigger point. The RX FIFO level is checked when a new piece of data is received. This field is used only when RXLVLENA = 1. If enabled to do so, the FIFO level can wake up the device just enough to perform DMA, then return to the reduced power mode. See Hardware Wake-up control register. 0 = trigger when the RX FIFO has received one entry (is no longer empty). 1 = trigger when the RX FIFO has received two entries. 15 = trigger when the RX FIFO has received 16 entries (has become full)."]
    #[inline(always)]
    pub const fn set_rxlvl(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
    }
}
impl Default for Fifotrig {
    #[inline(always)]
    fn default() -> Fifotrig {
        Fifotrig(0)
    }
}
impl core::fmt::Debug for Fifotrig {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fifotrig")
            .field("txlvlena", &self.txlvlena())
            .field("rxlvlena", &self.rxlvlena())
            .field("txlvl", &self.txlvl())
            .field("rxlvl", &self.rxlvl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fifotrig {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Fifotrig {{ txlvlena: {=bool:?}, rxlvlena: {=bool:?}, txlvl: {=u8:?}, rxlvl: {=u8:?} }}" , self . txlvlena () , self . rxlvlena () , self . txlvl () , self . rxlvl ())
    }
}
#[doc = "FIFO write data."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fifowr(pub u32);
impl Fifowr {
    #[doc = "Transmit data to the FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn txdata(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x01ff;
        val as u16
    }
    #[doc = "Transmit data to the FIFO."]
    #[inline(always)]
    pub const fn set_txdata(&mut self, val: u16) {
        self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
    }
}
impl Default for Fifowr {
    #[inline(always)]
    fn default() -> Fifowr {
        Fifowr(0)
    }
}
impl core::fmt::Debug for Fifowr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fifowr")
            .field("txdata", &self.txdata())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fifowr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Fifowr {{ txdata: {=u16:?} }}", self.txdata())
    }
}
#[doc = "Peripheral identification register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Id(pub u32);
impl Id {
    #[doc = "Aperture: encoded as (aperture size/4K) -1, so 0x00 means a 4K aperture."]
    #[must_use]
    #[inline(always)]
    pub const fn aperture(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Aperture: encoded as (aperture size/4K) -1, so 0x00 means a 4K aperture."]
    #[inline(always)]
    pub const fn set_aperture(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Minor revision of module implementation."]
    #[must_use]
    #[inline(always)]
    pub const fn minor_rev(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x0f;
        val as u8
    }
    #[doc = "Minor revision of module implementation."]
    #[inline(always)]
    pub const fn set_minor_rev(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
    }
    #[doc = "Major revision of module implementation."]
    #[must_use]
    #[inline(always)]
    pub const fn major_rev(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x0f;
        val as u8
    }
    #[doc = "Major revision of module implementation."]
    #[inline(always)]
    pub const fn set_major_rev(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
    }
    #[doc = "Module identifier for the selected function."]
    #[must_use]
    #[inline(always)]
    pub const fn id(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Module identifier for the selected function."]
    #[inline(always)]
    pub const fn set_id(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Id {
    #[inline(always)]
    fn default() -> Id {
        Id(0)
    }
}
impl core::fmt::Debug for Id {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Id")
            .field("aperture", &self.aperture())
            .field("minor_rev", &self.minor_rev())
            .field("major_rev", &self.major_rev())
            .field("id", &self.id())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Id {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Id {{ aperture: {=u8:?}, minor_rev: {=u8:?}, major_rev: {=u8:?}, id: {=u16:?} }}",
            self.aperture(),
            self.minor_rev(),
            self.major_rev(),
            self.id()
        )
    }
}
#[doc = "Interrupt enables, at the positions of the STAT flags."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intenset(pub u32);
impl Intenset {
    #[doc = "Transmitter became idle (stat.txidle)."]
    #[must_use]
    #[inline(always)]
    pub const fn txidleen(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Transmitter became idle (stat.txidle)."]
    #[inline(always)]
    pub const fn set_txidleen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "CTS changed."]
    #[must_use]
    #[inline(always)]
    pub const fn deltactsen(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "CTS changed."]
    #[inline(always)]
    pub const fn set_deltactsen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Transmitter fully disabled (stat.txdisstat)."]
    #[must_use]
    #[inline(always)]
    pub const fn txdisen(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Transmitter fully disabled (stat.txdisstat)."]
    #[inline(always)]
    pub const fn set_txdisen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Received break started or ended."]
    #[must_use]
    #[inline(always)]
    pub const fn deltarxbrken(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Received break started or ended."]
    #[inline(always)]
    pub const fn set_deltarxbrken(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Start bit received."]
    #[must_use]
    #[inline(always)]
    pub const fn starten(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Start bit received."]
    #[inline(always)]
    pub const fn set_starten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Framing error."]
    #[must_use]
    #[inline(always)]
    pub const fn framerren(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Framing error."]
    #[inline(always)]
    pub const fn set_framerren(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Parity error."]
    #[must_use]
    #[inline(always)]
    pub const fn parityerren(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Parity error."]
    #[inline(always)]
    pub const fn set_parityerren(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Noise detected."]
    #[must_use]
    #[inline(always)]
    pub const fn rxnoiseen(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Noise detected."]
    #[inline(always)]
    pub const fn set_rxnoiseen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Autobaud error."]
    #[must_use]
    #[inline(always)]
    pub const fn aberren(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Autobaud error."]
    #[inline(always)]
    pub const fn set_aberren(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
}
impl Default for Intenset {
    #[inline(always)]
    fn default() -> Intenset {
        Intenset(0)
    }
}
impl core::fmt::Debug for Intenset {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Intenset")
            .field("txidleen", &self.txidleen())
            .field("deltactsen", &self.deltactsen())
            .field("txdisen", &self.txdisen())
            .field("deltarxbrken", &self.deltarxbrken())
            .field("starten", &self.starten())
            .field("framerren", &self.framerren())
            .field("parityerren", &self.parityerren())
            .field("rxnoiseen", &self.rxnoiseen())
            .field("aberren", &self.aberren())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Intenset {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Intenset {{ txidleen: {=bool:?}, deltactsen: {=bool:?}, txdisen: {=bool:?}, deltarxbrken: {=bool:?}, starten: {=bool:?}, framerren: {=bool:?}, parityerren: {=bool:?}, rxnoiseen: {=bool:?}, aberren: {=bool:?} }}" , self . txidleen () , self . deltactsen () , self . txdisen () , self . deltarxbrken () , self . starten () , self . framerren () , self . parityerren () , self . rxnoiseen () , self . aberren ())
    }
}
#[doc = "Interrupt status register. Reflects interrupts that are currently enabled."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Intstat(pub u32);
impl Intstat {
    #[doc = "Transmitter Idle status."]
    #[must_use]
    #[inline(always)]
    pub const fn txidle(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Transmitter Idle status."]
    #[inline(always)]
    pub const fn set_txidle(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "This bit is set when a change in the state of the CTS input is detected."]
    #[must_use]
    #[inline(always)]
    pub const fn deltacts(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when a change in the state of the CTS input is detected."]
    #[inline(always)]
    pub const fn set_deltacts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Transmitter Disabled Interrupt flag."]
    #[must_use]
    #[inline(always)]
    pub const fn txdisint(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Transmitter Disabled Interrupt flag."]
    #[inline(always)]
    pub const fn set_txdisint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "This bit is set when a change in the state of receiver break detection occurs."]
    #[must_use]
    #[inline(always)]
    pub const fn deltarxbrk(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when a change in the state of receiver break detection occurs."]
    #[inline(always)]
    pub const fn set_deltarxbrk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "This bit is set when a start is detected on the receiver input."]
    #[must_use]
    #[inline(always)]
    pub const fn start(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when a start is detected on the receiver input."]
    #[inline(always)]
    pub const fn set_start(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Framing Error interrupt flag."]
    #[must_use]
    #[inline(always)]
    pub const fn framerrint(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Framing Error interrupt flag."]
    #[inline(always)]
    pub const fn set_framerrint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Parity Error interrupt flag."]
    #[must_use]
    #[inline(always)]
    pub const fn parityerrint(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Parity Error interrupt flag."]
    #[inline(always)]
    pub const fn set_parityerrint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Received Noise interrupt flag."]
    #[must_use]
    #[inline(always)]
    pub const fn rxnoiseint(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Received Noise interrupt flag."]
    #[inline(always)]
    pub const fn set_rxnoiseint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Auto baud Error Interrupt flag."]
    #[must_use]
    #[inline(always)]
    pub const fn aberrint(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Auto baud Error Interrupt flag."]
    #[inline(always)]
    pub const fn set_aberrint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
}
impl Default for Intstat {
    #[inline(always)]
    fn default() -> Intstat {
        Intstat(0)
    }
}
impl core::fmt::Debug for Intstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Intstat")
            .field("txidle", &self.txidle())
            .field("deltacts", &self.deltacts())
            .field("txdisint", &self.txdisint())
            .field("deltarxbrk", &self.deltarxbrk())
            .field("start", &self.start())
            .field("framerrint", &self.framerrint())
            .field("parityerrint", &self.parityerrint())
            .field("rxnoiseint", &self.rxnoiseint())
            .field("aberrint", &self.aberrint())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Intstat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Intstat {{ txidle: {=bool:?}, deltacts: {=bool:?}, txdisint: {=bool:?}, deltarxbrk: {=bool:?}, start: {=bool:?}, framerrint: {=bool:?}, parityerrint: {=bool:?}, rxnoiseint: {=bool:?}, aberrint: {=bool:?} }}" , self . txidle () , self . deltacts () , self . txdisint () , self . deltarxbrk () , self . start () , self . framerrint () , self . parityerrint () , self . rxnoiseint () , self . aberrint ())
    }
}
#[doc = "Oversample selection register for asynchronous communication."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Osr(pub u32);
impl Osr {
    #[doc = "Oversample Selection Value. 0 to 3 = not supported 0x4 = 5 function clocks are used to transmit and receive each data bit. 0x5 = 6 function clocks are used to transmit and receive each data bit. 0xF= 16 function clocks are used to transmit and receive each data bit."]
    #[must_use]
    #[inline(always)]
    pub const fn osrval(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Oversample Selection Value. 0 to 3 = not supported 0x4 = 5 function clocks are used to transmit and receive each data bit. 0x5 = 6 function clocks are used to transmit and receive each data bit. 0xF= 16 function clocks are used to transmit and receive each data bit."]
    #[inline(always)]
    pub const fn set_osrval(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Osr {
    #[inline(always)]
    fn default() -> Osr {
        Osr(0)
    }
}
impl core::fmt::Debug for Osr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Osr")
            .field("osrval", &self.osrval())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Osr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Osr {{ osrval: {=u8:?} }}", self.osrval())
    }
}
#[doc = "USART Status register. The complete status value can be read here. Writing ones clears some bits in the register. Some bits can be cleared by writing a 1 to them."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Stat(pub u32);
impl Stat {
    #[doc = "Receiver Idle. When 0, indicates that the receiver is currently in the process of receiving data. When 1, indicates that the receiver is not currently in the process of receiving data."]
    #[must_use]
    #[inline(always)]
    pub const fn rxidle(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Receiver Idle. When 0, indicates that the receiver is currently in the process of receiving data. When 1, indicates that the receiver is not currently in the process of receiving data."]
    #[inline(always)]
    pub const fn set_rxidle(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Transmitter Idle. When 0, indicates that the transmitter is currently in the process of sending data.When 1, indicate that the transmitter is not currently in the process of sending data."]
    #[must_use]
    #[inline(always)]
    pub const fn txidle(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Transmitter Idle. When 0, indicates that the transmitter is currently in the process of sending data.When 1, indicate that the transmitter is not currently in the process of sending data."]
    #[inline(always)]
    pub const fn set_txidle(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "This bit reflects the current state of the CTS signal, regardless of the setting of the CTSEN bit in the CFG register. This will be the value of the CTS input pin unless loopback mode is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn cts(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "This bit reflects the current state of the CTS signal, regardless of the setting of the CTSEN bit in the CFG register. This will be the value of the CTS input pin unless loopback mode is enabled."]
    #[inline(always)]
    pub const fn set_cts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "This bit is set when a change in the state is detected for the CTS flag above. This bit is cleared by software."]
    #[must_use]
    #[inline(always)]
    pub const fn deltacts(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when a change in the state is detected for the CTS flag above. This bit is cleared by software."]
    #[inline(always)]
    pub const fn set_deltacts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Transmitter Disabled Status flag. When 1, this bit indicates that the USART transmitter is fully idle after being disabled via the TXDIS bit in the CFG register (TXDIS = 1)."]
    #[must_use]
    #[inline(always)]
    pub const fn txdisstat(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Transmitter Disabled Status flag. When 1, this bit indicates that the USART transmitter is fully idle after being disabled via the TXDIS bit in the CFG register (TXDIS = 1)."]
    #[inline(always)]
    pub const fn set_txdisstat(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Received Break. This bit reflects the current state of the receiver break detection logic. It is set when the Un_RXD pin remains low for 16 bit times. Note that FRAMERRINT will also be set when this condition occurs because the stop bit(s) for the character would be missing. RXBRK is cleared when the Un_RXD pin goes high."]
    #[must_use]
    #[inline(always)]
    pub const fn rxbrk(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Received Break. This bit reflects the current state of the receiver break detection logic. It is set when the Un_RXD pin remains low for 16 bit times. Note that FRAMERRINT will also be set when this condition occurs because the stop bit(s) for the character would be missing. RXBRK is cleared when the Un_RXD pin goes high."]
    #[inline(always)]
    pub const fn set_rxbrk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "This bit is set when a change in the state of receiver break detection occurs. Cleared by software."]
    #[must_use]
    #[inline(always)]
    pub const fn deltarxbrk(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when a change in the state of receiver break detection occurs. Cleared by software."]
    #[inline(always)]
    pub const fn set_deltarxbrk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "This bit is set when a start is detected on the receiver input. Its purpose is primarily to allow wake-up from Deep-sleep or Power-down mode immediately when a start is detected. Cleared by software."]
    #[must_use]
    #[inline(always)]
    pub const fn start(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when a start is detected on the receiver input. Its purpose is primarily to allow wake-up from Deep-sleep or Power-down mode immediately when a start is detected. Cleared by software."]
    #[inline(always)]
    pub const fn set_start(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Framing Error interrupt flag. This flag is set when a character is received with a missing stop bit at the expected location. This could be an indication of a baud rate or configuration mismatch with the transmitting source."]
    #[must_use]
    #[inline(always)]
    pub const fn framerrint(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Framing Error interrupt flag. This flag is set when a character is received with a missing stop bit at the expected location. This could be an indication of a baud rate or configuration mismatch with the transmitting source."]
    #[inline(always)]
    pub const fn set_framerrint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Parity Error interrupt flag. This flag is set when a parity error is detected in a received character."]
    #[must_use]
    #[inline(always)]
    pub const fn parityerrint(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Parity Error interrupt flag. This flag is set when a parity error is detected in a received character."]
    #[inline(always)]
    pub const fn set_parityerrint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Received Noise interrupt flag. Three samples of received data are taken in order to determine the value of each received data bit, except in synchronous mode. This acts as a noise filter if one sample disagrees. This flag is set when a received data bit contains one disagreeing sample. This could indicate line noise, a baud rate or character format mismatch, or loss of synchronization during data reception."]
    #[must_use]
    #[inline(always)]
    pub const fn rxnoiseint(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Received Noise interrupt flag. Three samples of received data are taken in order to determine the value of each received data bit, except in synchronous mode. This acts as a noise filter if one sample disagrees. This flag is set when a received data bit contains one disagreeing sample. This could indicate line noise, a baud rate or character format mismatch, or loss of synchronization during data reception."]
    #[inline(always)]
    pub const fn set_rxnoiseint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Auto baud Error. An auto baud error can occur if the BRG counts to its limit before the end of the start bit that is being measured, essentially an auto baud time-out."]
    #[must_use]
    #[inline(always)]
    pub const fn aberr(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Auto baud Error. An auto baud error can occur if the BRG counts to its limit before the end of the start bit that is being measured, essentially an auto baud time-out."]
    #[inline(always)]
    pub const fn set_aberr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
}
impl Default for Stat {
    #[inline(always)]
    fn default() -> Stat {
        Stat(0)
    }
}
impl core::fmt::Debug for Stat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Stat")
            .field("rxidle", &self.rxidle())
            .field("txidle", &self.txidle())
            .field("cts", &self.cts())
            .field("deltacts", &self.deltacts())
            .field("txdisstat", &self.txdisstat())
            .field("rxbrk", &self.rxbrk())
            .field("deltarxbrk", &self.deltarxbrk())
            .field("start", &self.start())
            .field("framerrint", &self.framerrint())
            .field("parityerrint", &self.parityerrint())
            .field("rxnoiseint", &self.rxnoiseint())
            .field("aberr", &self.aberr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Stat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Stat {{ rxidle: {=bool:?}, txidle: {=bool:?}, cts: {=bool:?}, deltacts: {=bool:?}, txdisstat: {=bool:?}, rxbrk: {=bool:?}, deltarxbrk: {=bool:?}, start: {=bool:?}, framerrint: {=bool:?}, parityerrint: {=bool:?}, rxnoiseint: {=bool:?}, aberr: {=bool:?} }}" , self . rxidle () , self . txidle () , self . cts () , self . deltacts () , self . txdisstat () , self . rxbrk () , self . deltarxbrk () , self . start () , self . framerrint () , self . parityerrint () , self . rxnoiseint () , self . aberr ())
    }
}
