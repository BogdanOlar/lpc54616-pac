#[doc = "Divisor Latch LSB."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dll(pub u32);
impl Dll {
    #[doc = "The SCIn Divisor Latch LSB Register, along with the SCInDLM register, determines the baud rate of the SCIn."]
    #[must_use]
    #[inline(always)]
    pub const fn dllsb(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "The SCIn Divisor Latch LSB Register, along with the SCInDLM register, determines the baud rate of the SCIn."]
    #[inline(always)]
    pub const fn set_dllsb(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Dll {
    #[inline(always)]
    fn default() -> Dll {
        Dll(0)
    }
}
impl core::fmt::Debug for Dll {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dll").field("dllsb", &self.dllsb()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dll {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dll {{ dllsb: {=u8:?} }}", self.dllsb())
    }
}
#[doc = "Divisor Latch MSB."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dlm(pub u32);
impl Dlm {
    #[doc = "The SCIn Divisor Latch MSB Register, along with the DLL register, determines the baud rate of the SCIn."]
    #[must_use]
    #[inline(always)]
    pub const fn dlmsb(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "The SCIn Divisor Latch MSB Register, along with the DLL register, determines the baud rate of the SCIn."]
    #[inline(always)]
    pub const fn set_dlmsb(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Dlm {
    #[inline(always)]
    fn default() -> Dlm {
        Dlm(0)
    }
}
impl core::fmt::Debug for Dlm {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dlm").field("dlmsb", &self.dlmsb()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dlm {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dlm {{ dlmsb: {=u8:?} }}", self.dlmsb())
    }
}
#[doc = "FIFO Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fcr(pub u32);
impl Fcr {
    #[doc = "FIFO Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn fifoen(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "FIFO Enable."]
    #[inline(always)]
    pub const fn set_fifoen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "RX FIFO Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn rxfifores(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "RX FIFO Reset."]
    #[inline(always)]
    pub const fn set_rxfifores(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "TX FIFO Reset."]
    #[must_use]
    #[inline(always)]
    pub const fn txfifores(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "TX FIFO Reset."]
    #[inline(always)]
    pub const fn set_txfifores(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "DMA Mode Select."]
    #[must_use]
    #[inline(always)]
    pub const fn dmamode(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Mode Select."]
    #[inline(always)]
    pub const fn set_dmamode(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "RX Trigger Level."]
    #[must_use]
    #[inline(always)]
    pub const fn rxtriglvl(&self) -> u8 {
        let val = (self.0 >> 6usize) & 0x03;
        val as u8
    }
    #[doc = "RX Trigger Level."]
    #[inline(always)]
    pub const fn set_rxtriglvl(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 6usize)) | (((val as u32) & 0x03) << 6usize);
    }
}
impl Default for Fcr {
    #[inline(always)]
    fn default() -> Fcr {
        Fcr(0)
    }
}
impl core::fmt::Debug for Fcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fcr")
            .field("fifoen", &self.fifoen())
            .field("rxfifores", &self.rxfifores())
            .field("txfifores", &self.txfifores())
            .field("dmamode", &self.dmamode())
            .field("rxtriglvl", &self.rxtriglvl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fcr {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Fcr {{ fifoen: {=bool:?}, rxfifores: {=bool:?}, txfifores: {=bool:?}, dmamode: {=bool:?}, rxtriglvl: {=u8:?} }}" , self . fifoen () , self . rxfifores () , self . txfifores () , self . dmamode () , self . rxtriglvl ())
    }
}
#[doc = "Interrupt Enable Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ier(pub u32);
impl Ier {
    #[doc = "RBR Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn rbrie(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "RBR Interrupt Enable."]
    #[inline(always)]
    pub const fn set_rbrie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "THRE Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn threie(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "THRE Interrupt Enable."]
    #[inline(always)]
    pub const fn set_threie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "RX Line Status Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn rxie(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "RX Line Status Interrupt Enable."]
    #[inline(always)]
    pub const fn set_rxie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Ier {
    #[inline(always)]
    fn default() -> Ier {
        Ier(0)
    }
}
impl core::fmt::Debug for Ier {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ier")
            .field("rbrie", &self.rbrie())
            .field("threie", &self.threie())
            .field("rxie", &self.rxie())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ier {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ier {{ rbrie: {=bool:?}, threie: {=bool:?}, rxie: {=bool:?} }}",
            self.rbrie(),
            self.threie(),
            self.rxie()
        )
    }
}
#[doc = "Interrupt ID Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Iir(pub u32);
impl Iir {
    #[doc = "Interrupt status."]
    #[must_use]
    #[inline(always)]
    pub const fn intstatus(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt status."]
    #[inline(always)]
    pub const fn set_intstatus(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Interrupt identification."]
    #[must_use]
    #[inline(always)]
    pub const fn intid(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x07;
        val as u8
    }
    #[doc = "Interrupt identification."]
    #[inline(always)]
    pub const fn set_intid(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 1usize)) | (((val as u32) & 0x07) << 1usize);
    }
    #[doc = "Copies of SCInFCR\\[0\\]."]
    #[must_use]
    #[inline(always)]
    pub const fn fifoenable(&self) -> u8 {
        let val = (self.0 >> 6usize) & 0x03;
        val as u8
    }
    #[doc = "Copies of SCInFCR\\[0\\]."]
    #[inline(always)]
    pub const fn set_fifoenable(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 6usize)) | (((val as u32) & 0x03) << 6usize);
    }
}
impl Default for Iir {
    #[inline(always)]
    fn default() -> Iir {
        Iir(0)
    }
}
impl core::fmt::Debug for Iir {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Iir")
            .field("intstatus", &self.intstatus())
            .field("intid", &self.intid())
            .field("fifoenable", &self.fifoenable())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Iir {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Iir {{ intstatus: {=bool:?}, intid: {=u8:?}, fifoenable: {=u8:?} }}",
            self.intstatus(),
            self.intid(),
            self.fifoenable()
        )
    }
}
#[doc = "Line Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lcr(pub u32);
impl Lcr {
    #[doc = "Word Length Select."]
    #[must_use]
    #[inline(always)]
    pub const fn wls(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x03;
        val as u8
    }
    #[doc = "Word Length Select."]
    #[inline(always)]
    pub const fn set_wls(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
    }
    #[doc = "Stop Bit Select."]
    #[must_use]
    #[inline(always)]
    pub const fn sbs(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Stop Bit Select."]
    #[inline(always)]
    pub const fn set_sbs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Parity Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn pe(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Parity Enable."]
    #[inline(always)]
    pub const fn set_pe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Parity Select."]
    #[must_use]
    #[inline(always)]
    pub const fn ps(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x03;
        val as u8
    }
    #[doc = "Parity Select."]
    #[inline(always)]
    pub const fn set_ps(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val as u32) & 0x03) << 4usize);
    }
    #[doc = "Divisor Latch Access Bit."]
    #[must_use]
    #[inline(always)]
    pub const fn dlab(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Divisor Latch Access Bit."]
    #[inline(always)]
    pub const fn set_dlab(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Lcr {
    #[inline(always)]
    fn default() -> Lcr {
        Lcr(0)
    }
}
impl core::fmt::Debug for Lcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Lcr")
            .field("wls", &self.wls())
            .field("sbs", &self.sbs())
            .field("pe", &self.pe())
            .field("ps", &self.ps())
            .field("dlab", &self.dlab())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Lcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Lcr {{ wls: {=u8:?}, sbs: {=bool:?}, pe: {=bool:?}, ps: {=u8:?}, dlab: {=bool:?} }}",
            self.wls(),
            self.sbs(),
            self.pe(),
            self.ps(),
            self.dlab()
        )
    }
}
#[doc = "Line Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lsr(pub u32);
impl Lsr {
    #[doc = "Receiver Data Ready."]
    #[must_use]
    #[inline(always)]
    pub const fn rdr(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Receiver Data Ready."]
    #[inline(always)]
    pub const fn set_rdr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Overrun Error."]
    #[must_use]
    #[inline(always)]
    pub const fn oe(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Overrun Error."]
    #[inline(always)]
    pub const fn set_oe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Parity Error."]
    #[must_use]
    #[inline(always)]
    pub const fn pe(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Parity Error."]
    #[inline(always)]
    pub const fn set_pe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Framing Error."]
    #[must_use]
    #[inline(always)]
    pub const fn fe(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Framing Error."]
    #[inline(always)]
    pub const fn set_fe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Transmitter Holding Register Empty."]
    #[must_use]
    #[inline(always)]
    pub const fn thre(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Transmitter Holding Register Empty."]
    #[inline(always)]
    pub const fn set_thre(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Transmitter Empty."]
    #[must_use]
    #[inline(always)]
    pub const fn temt(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Transmitter Empty."]
    #[inline(always)]
    pub const fn set_temt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Error in RX FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn rxfe(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Error in RX FIFO."]
    #[inline(always)]
    pub const fn set_rxfe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Lsr {
    #[inline(always)]
    fn default() -> Lsr {
        Lsr(0)
    }
}
impl core::fmt::Debug for Lsr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Lsr")
            .field("rdr", &self.rdr())
            .field("oe", &self.oe())
            .field("pe", &self.pe())
            .field("fe", &self.fe())
            .field("thre", &self.thre())
            .field("temt", &self.temt())
            .field("rxfe", &self.rxfe())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Lsr {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Lsr {{ rdr: {=bool:?}, oe: {=bool:?}, pe: {=bool:?}, fe: {=bool:?}, thre: {=bool:?}, temt: {=bool:?}, rxfe: {=bool:?} }}" , self . rdr () , self . oe () , self . pe () , self . fe () , self . thre () , self . temt () , self . rxfe ())
    }
}
#[doc = "Oversampling register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Osr(pub u32);
impl Osr {
    #[doc = "Fractional part of the oversampling ratio, in units of 1/8th of an input clock period."]
    #[must_use]
    #[inline(always)]
    pub const fn osfrac(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x07;
        val as u8
    }
    #[doc = "Fractional part of the oversampling ratio, in units of 1/8th of an input clock period."]
    #[inline(always)]
    pub const fn set_osfrac(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 1usize)) | (((val as u32) & 0x07) << 1usize);
    }
    #[doc = "Integer part of the oversampling ratio, minus 1."]
    #[must_use]
    #[inline(always)]
    pub const fn osint(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "Integer part of the oversampling ratio, minus 1."]
    #[inline(always)]
    pub const fn set_osint(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
    }
    #[doc = "These bits act as a more-significant extension of the OSint field, allowing an oversampling ratio up to 2048 as required by ISO7816-3."]
    #[must_use]
    #[inline(always)]
    pub const fn fdint(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x7f;
        val as u8
    }
    #[doc = "These bits act as a more-significant extension of the OSint field, allowing an oversampling ratio up to 2048 as required by ISO7816-3."]
    #[inline(always)]
    pub const fn set_fdint(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 8usize)) | (((val as u32) & 0x7f) << 8usize);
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
            .field("osfrac", &self.osfrac())
            .field("osint", &self.osint())
            .field("fdint", &self.fdint())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Osr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Osr {{ osfrac: {=u8:?}, osint: {=u8:?}, fdint: {=u8:?} }}",
            self.osfrac(),
            self.osint(),
            self.fdint()
        )
    }
}
#[doc = "Receiver Buffer Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rbr(pub u32);
impl Rbr {
    #[doc = "The SCIn Receiver Buffer Register contains the oldest received byte in the SCIn Rx FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn rbr(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "The SCIn Receiver Buffer Register contains the oldest received byte in the SCIn Rx FIFO."]
    #[inline(always)]
    pub const fn set_rbr(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Rbr {
    #[inline(always)]
    fn default() -> Rbr {
        Rbr(0)
    }
}
impl core::fmt::Debug for Rbr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rbr").field("rbr", &self.rbr()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rbr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Rbr {{ rbr: {=u8:?} }}", self.rbr())
    }
}
#[doc = "Smart Card Interface control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Scictrl(pub u32);
impl Scictrl {
    #[doc = "Smart Card Interface Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn scien(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Smart Card Interface Enable."]
    #[inline(always)]
    pub const fn set_scien(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "NACK response disable."]
    #[must_use]
    #[inline(always)]
    pub const fn nackdis(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "NACK response disable."]
    #[inline(always)]
    pub const fn set_nackdis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Protocol selection as defined in the ISO7816-3 standard."]
    #[must_use]
    #[inline(always)]
    pub const fn protsel(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Protocol selection as defined in the ISO7816-3 standard."]
    #[inline(always)]
    pub const fn set_protsel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Maximum number of retransmissions in case of a negative acknowledge (protocol T=0)."]
    #[must_use]
    #[inline(always)]
    pub const fn txretry(&self) -> u8 {
        let val = (self.0 >> 5usize) & 0x07;
        val as u8
    }
    #[doc = "Maximum number of retransmissions in case of a negative acknowledge (protocol T=0)."]
    #[inline(always)]
    pub const fn set_txretry(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 5usize)) | (((val as u32) & 0x07) << 5usize);
    }
    #[doc = "Extra guard time."]
    #[must_use]
    #[inline(always)]
    pub const fn guardtime(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0xff;
        val as u8
    }
    #[doc = "Extra guard time."]
    #[inline(always)]
    pub const fn set_guardtime(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
    }
}
impl Default for Scictrl {
    #[inline(always)]
    fn default() -> Scictrl {
        Scictrl(0)
    }
}
impl core::fmt::Debug for Scictrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Scictrl")
            .field("scien", &self.scien())
            .field("nackdis", &self.nackdis())
            .field("protsel", &self.protsel())
            .field("txretry", &self.txretry())
            .field("guardtime", &self.guardtime())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Scictrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Scictrl {{ scien: {=bool:?}, nackdis: {=bool:?}, protsel: {=bool:?}, txretry: {=u8:?}, guardtime: {=u8:?} }}" , self . scien () , self . nackdis () , self . protsel () , self . txretry () , self . guardtime ())
    }
}
#[doc = "Scratch Pad Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Scr(pub u32);
impl Scr {
    #[doc = "A readable, writable byte."]
    #[must_use]
    #[inline(always)]
    pub const fn pad(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "A readable, writable byte."]
    #[inline(always)]
    pub const fn set_pad(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Scr {
    #[inline(always)]
    fn default() -> Scr {
        Scr(0)
    }
}
impl core::fmt::Debug for Scr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Scr").field("pad", &self.pad()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Scr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Scr {{ pad: {=u8:?} }}", self.pad())
    }
}
#[doc = "Transmit Holding Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Thr(pub u32);
impl Thr {
    #[doc = "Writing to the SCIn Transmit Holding Register causes the data to be stored in the SCIn transmit FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn thr(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Writing to the SCIn Transmit Holding Register causes the data to be stored in the SCIn transmit FIFO."]
    #[inline(always)]
    pub const fn set_thr(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Thr {
    #[inline(always)]
    fn default() -> Thr {
        Thr(0)
    }
}
impl core::fmt::Debug for Thr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Thr").field("thr", &self.thr()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Thr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Thr {{ thr: {=u8:?} }}", self.thr())
    }
}
