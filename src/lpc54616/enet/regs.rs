#[doc = "DMA Channelx Control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaCHxCtrl(pub u32);
impl DmaCHxCtrl {
    #[doc = "8xPBL mode When this bit is set, the PBL value programmed in Bits\\[21:16\\] in DMA Channel Transmit Control Table 780 is multiplied eight times."]
    #[must_use]
    #[inline(always)]
    pub const fn pb_lx8(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "8xPBL mode When this bit is set, the PBL value programmed in Bits\\[21:16\\] in DMA Channel Transmit Control Table 780 is multiplied eight times."]
    #[inline(always)]
    pub const fn set_pb_lx8(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Skip Length This bit specifies the Word, Dword, or Lword number (depending on the 32- bit, 64-bit, or 128-bit bus) to skip between two unchained s."]
    #[must_use]
    #[inline(always)]
    pub const fn dsl(&self) -> u8 {
        let val = (self.0 >> 18usize) & 0x07;
        val as u8
    }
    #[doc = "Skip Length This bit specifies the Word, Dword, or Lword number (depending on the 32- bit, 64-bit, or 128-bit bus) to skip between two unchained s."]
    #[inline(always)]
    pub const fn set_dsl(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 18usize)) | (((val as u32) & 0x07) << 18usize);
    }
}
impl Default for DmaCHxCtrl {
    #[inline(always)]
    fn default() -> DmaCHxCtrl {
        DmaCHxCtrl(0)
    }
}
impl core::fmt::Debug for DmaCHxCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaCHxCtrl")
            .field("pb_lx8", &self.pb_lx8())
            .field("dsl", &self.dsl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaCHxCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "DmaCHxCtrl {{ pb_lx8: {=bool:?}, dsl: {=u8:?} }}",
            self.pb_lx8(),
            self.dsl()
        )
    }
}
#[doc = "Channelx Interrupt Enable."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaCHxIntEn(pub u32);
impl DmaCHxIntEn {
    #[doc = "Transmit interrupt enable When this bit is set with Normal Interrupt Summary Enable (bit 16 in this register), Transmit Interrupt is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn tie(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit interrupt enable When this bit is set with Normal Interrupt Summary Enable (bit 16 in this register), Transmit Interrupt is enabled."]
    #[inline(always)]
    pub const fn set_tie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Transmit stopped enable When this bit is set with Abnormal Interrupt Summary Enable (bit 15 in this register), Transmission Stopped Interrupt is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn tse(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit stopped enable When this bit is set with Abnormal Interrupt Summary Enable (bit 15 in this register), Transmission Stopped Interrupt is enabled."]
    #[inline(always)]
    pub const fn set_tse(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Transmit buffer unavailable enable When this bit is set with Normal Interrupt Summary Enable (bit 16 in this register), Transmit Buffer Unavailable Interrupt is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn tbue(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit buffer unavailable enable When this bit is set with Normal Interrupt Summary Enable (bit 16 in this register), Transmit Buffer Unavailable Interrupt is enabled."]
    #[inline(always)]
    pub const fn set_tbue(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Receive interrupt enable When this bit is set with Normal Interrupt Summary Enable (bit 16 in this register), Receive Interrupt is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn rie(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Receive interrupt enable When this bit is set with Normal Interrupt Summary Enable (bit 16 in this register), Receive Interrupt is enabled."]
    #[inline(always)]
    pub const fn set_rie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Receive buffer unavailable enable When this bit is set with Abnormal Interrupt Summary Enable (bit 15 in this register), Receive Buffer Unavailable Interrupt is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn rbue(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Receive buffer unavailable enable When this bit is set with Abnormal Interrupt Summary Enable (bit 15 in this register), Receive Buffer Unavailable Interrupt is enabled."]
    #[inline(always)]
    pub const fn set_rbue(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Received stopped enable When this bit is set with Abnormal Interrupt Summary Enable (bit 15 in this register), Receive Stopped Interrupt is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn rse(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Received stopped enable When this bit is set with Abnormal Interrupt Summary Enable (bit 15 in this register), Receive Stopped Interrupt is enabled."]
    #[inline(always)]
    pub const fn set_rse(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Receive watchdog timeout enable When this bit is set with Abnormal Interrupt Summary Enable (bit 15 in this register), the Receive Watchdog Timeout Interrupt is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn rwte(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Receive watchdog timeout enable When this bit is set with Abnormal Interrupt Summary Enable (bit 15 in this register), the Receive Watchdog Timeout Interrupt is enabled."]
    #[inline(always)]
    pub const fn set_rwte(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Early transmit interrupt enable When this bit is set with an Abnormal Interrupt Summary Enable (bit 15 in this register), Early Transmit Interrupt is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn etie(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Early transmit interrupt enable When this bit is set with an Abnormal Interrupt Summary Enable (bit 15 in this register), Early Transmit Interrupt is enabled."]
    #[inline(always)]
    pub const fn set_etie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Early receive interrupt enable When this bit is set with Normal Interrupt Summary Enable (bit 16 in this register), Early Receive Interrupt is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn erie(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Early receive interrupt enable When this bit is set with Normal Interrupt Summary Enable (bit 16 in this register), Early Receive Interrupt is enabled."]
    #[inline(always)]
    pub const fn set_erie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Fatal bus error enable When this bit is set with Abnormal Interrupt Summary Enable (bit 15 in this register), the Fatal Bus Error Interrupt is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn fbee(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Fatal bus error enable When this bit is set with Abnormal Interrupt Summary Enable (bit 15 in this register), the Fatal Bus Error Interrupt is enabled."]
    #[inline(always)]
    pub const fn set_fbee(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Abnormal interrupt summary enable When this bit is set, an Abnormal Interrupt summary is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn aie(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Abnormal interrupt summary enable When this bit is set, an Abnormal Interrupt summary is enabled."]
    #[inline(always)]
    pub const fn set_aie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Normal interrupt summary enable When this bit is set, a normal interrupt is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn nie(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Normal interrupt summary enable When this bit is set, a normal interrupt is enabled."]
    #[inline(always)]
    pub const fn set_nie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
}
impl Default for DmaCHxIntEn {
    #[inline(always)]
    fn default() -> DmaCHxIntEn {
        DmaCHxIntEn(0)
    }
}
impl core::fmt::Debug for DmaCHxIntEn {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaCHxIntEn")
            .field("tie", &self.tie())
            .field("tse", &self.tse())
            .field("tbue", &self.tbue())
            .field("rie", &self.rie())
            .field("rbue", &self.rbue())
            .field("rse", &self.rse())
            .field("rwte", &self.rwte())
            .field("etie", &self.etie())
            .field("erie", &self.erie())
            .field("fbee", &self.fbee())
            .field("aie", &self.aie())
            .field("nie", &self.nie())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaCHxIntEn {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "DmaCHxIntEn {{ tie: {=bool:?}, tse: {=bool:?}, tbue: {=bool:?}, rie: {=bool:?}, rbue: {=bool:?}, rse: {=bool:?}, rwte: {=bool:?}, etie: {=bool:?}, erie: {=bool:?}, fbee: {=bool:?}, aie: {=bool:?}, nie: {=bool:?} }}" , self . tie () , self . tse () , self . tbue () , self . rie () , self . rbue () , self . rse () , self . rwte () , self . etie () , self . erie () , self . fbee () , self . aie () , self . nie ())
    }
}
#[doc = "DMA Channelx Receive Control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaCHxRxCtrl(pub u32);
impl DmaCHxRxCtrl {
    #[doc = "Start or Stop Receive When this bit is set, the DMA tries to acquire the from the receive list and processes the incoming packets."]
    #[must_use]
    #[inline(always)]
    pub const fn sr(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Start or Stop Receive When this bit is set, the DMA tries to acquire the from the receive list and processes the incoming packets."]
    #[inline(always)]
    pub const fn set_sr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Receive Buffer size This field indicates the size of the Rx buffers specified in bytes."]
    #[must_use]
    #[inline(always)]
    pub const fn rbsz(&self) -> u16 {
        let val = (self.0 >> 3usize) & 0x0fff;
        val as u16
    }
    #[doc = "Receive Buffer size This field indicates the size of the Rx buffers specified in bytes."]
    #[inline(always)]
    pub const fn set_rbsz(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 3usize)) | (((val as u32) & 0x0fff) << 3usize);
    }
    #[doc = "Receive Programmable Burst Length These bits indicate the maximum number of beats to be transferred in one DMA data transfer."]
    #[must_use]
    #[inline(always)]
    pub const fn rx_pbl(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x3f;
        val as u8
    }
    #[doc = "Receive Programmable Burst Length These bits indicate the maximum number of beats to be transferred in one DMA data transfer."]
    #[inline(always)]
    pub const fn set_rx_pbl(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 16usize)) | (((val as u32) & 0x3f) << 16usize);
    }
    #[doc = "DMA Rx Channel 0 Packet Flush When this bit is set to 1, the DMA will automatically flush the packet from the Rx Queues destined to DMA Rx Channel 0 when the DMA Rx Channel 0 is stopped after a system bus error has occurred."]
    #[must_use]
    #[inline(always)]
    pub const fn rpf(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Rx Channel 0 Packet Flush When this bit is set to 1, the DMA will automatically flush the packet from the Rx Queues destined to DMA Rx Channel 0 when the DMA Rx Channel 0 is stopped after a system bus error has occurred."]
    #[inline(always)]
    pub const fn set_rpf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for DmaCHxRxCtrl {
    #[inline(always)]
    fn default() -> DmaCHxRxCtrl {
        DmaCHxRxCtrl(0)
    }
}
impl core::fmt::Debug for DmaCHxRxCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaCHxRxCtrl")
            .field("sr", &self.sr())
            .field("rbsz", &self.rbsz())
            .field("rx_pbl", &self.rx_pbl())
            .field("rpf", &self.rpf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaCHxRxCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "DmaCHxRxCtrl {{ sr: {=bool:?}, rbsz: {=u16:?}, rx_pbl: {=u8:?}, rpf: {=bool:?} }}",
            self.sr(),
            self.rbsz(),
            self.rx_pbl(),
            self.rpf()
        )
    }
}
#[doc = "Receive Interrupt Watchdog Timer."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaCHxRxIntWdtimer(pub u32);
impl DmaCHxRxIntWdtimer {
    #[doc = "Receive Interrupt Watchdog Timer Count Indicates the number of system clock cycles multiplied by 256 for which the watchdog timer is set."]
    #[must_use]
    #[inline(always)]
    pub const fn riwt(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Receive Interrupt Watchdog Timer Count Indicates the number of system clock cycles multiplied by 256 for which the watchdog timer is set."]
    #[inline(always)]
    pub const fn set_riwt(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for DmaCHxRxIntWdtimer {
    #[inline(always)]
    fn default() -> DmaCHxRxIntWdtimer {
        DmaCHxRxIntWdtimer(0)
    }
}
impl core::fmt::Debug for DmaCHxRxIntWdtimer {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaCHxRxIntWdtimer")
            .field("riwt", &self.riwt())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaCHxRxIntWdtimer {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "DmaCHxRxIntWdtimer {{ riwt: {=u8:?} }}", self.riwt())
    }
}
#[doc = "no description available."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaCHxRxdescListAddr(pub u32);
impl DmaCHxRxdescListAddr {
    #[doc = "Start of receive list This field contains the base address of the First in the Receive list."]
    #[must_use]
    #[inline(always)]
    pub const fn srl(&self) -> u32 {
        let val = (self.0 >> 2usize) & 0x3fff_ffff;
        val as u32
    }
    #[doc = "Start of receive list This field contains the base address of the First in the Receive list."]
    #[inline(always)]
    pub const fn set_srl(&mut self, val: u32) {
        self.0 = (self.0 & !(0x3fff_ffff << 2usize)) | (((val as u32) & 0x3fff_ffff) << 2usize);
    }
}
impl Default for DmaCHxRxdescListAddr {
    #[inline(always)]
    fn default() -> DmaCHxRxdescListAddr {
        DmaCHxRxdescListAddr(0)
    }
}
impl core::fmt::Debug for DmaCHxRxdescListAddr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaCHxRxdescListAddr")
            .field("srl", &self.srl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaCHxRxdescListAddr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "DmaCHxRxdescListAddr {{ srl: {=u32:?} }}", self.srl())
    }
}
#[doc = "Channelx Rx descriptor Ring Length."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaCHxRxdescRingLength(pub u32);
impl DmaCHxRxdescRingLength {
    #[doc = "Receive Ring Length This register sets the maximum number of Rx descriptors in the circular ring."]
    #[must_use]
    #[inline(always)]
    pub const fn rdrl(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x03ff;
        val as u16
    }
    #[doc = "Receive Ring Length This register sets the maximum number of Rx descriptors in the circular ring."]
    #[inline(always)]
    pub const fn set_rdrl(&mut self, val: u16) {
        self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
    }
}
impl Default for DmaCHxRxdescRingLength {
    #[inline(always)]
    fn default() -> DmaCHxRxdescRingLength {
        DmaCHxRxdescRingLength(0)
    }
}
impl core::fmt::Debug for DmaCHxRxdescRingLength {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaCHxRxdescRingLength")
            .field("rdrl", &self.rdrl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaCHxRxdescRingLength {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "DmaCHxRxdescRingLength {{ rdrl: {=u16:?} }}",
            self.rdrl()
        )
    }
}
#[doc = "no description available."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaCHxRxdescTailPtr(pub u32);
impl DmaCHxRxdescTailPtr {
    #[doc = "Receive Tail Pointer This field contains the tail pointer for the Rx ring."]
    #[must_use]
    #[inline(always)]
    pub const fn rdtp(&self) -> u32 {
        let val = (self.0 >> 2usize) & 0x3fff_ffff;
        val as u32
    }
    #[doc = "Receive Tail Pointer This field contains the tail pointer for the Rx ring."]
    #[inline(always)]
    pub const fn set_rdtp(&mut self, val: u32) {
        self.0 = (self.0 & !(0x3fff_ffff << 2usize)) | (((val as u32) & 0x3fff_ffff) << 2usize);
    }
}
impl Default for DmaCHxRxdescTailPtr {
    #[inline(always)]
    fn default() -> DmaCHxRxdescTailPtr {
        DmaCHxRxdescTailPtr(0)
    }
}
impl core::fmt::Debug for DmaCHxRxdescTailPtr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaCHxRxdescTailPtr")
            .field("rdtp", &self.rdtp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaCHxRxdescTailPtr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "DmaCHxRxdescTailPtr {{ rdtp: {=u32:?} }}", self.rdtp())
    }
}
#[doc = "Slot Function Control and Status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaCHxSlotFuncCtrlStat(pub u32);
impl DmaCHxSlotFuncCtrlStat {
    #[doc = "Enable Slot Comparison When set, this bit enables the checking of the slot numbers programmed in the Tx descriptor with the current reference given in the RSN field."]
    #[must_use]
    #[inline(always)]
    pub const fn esc(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Slot Comparison When set, this bit enables the checking of the slot numbers programmed in the Tx descriptor with the current reference given in the RSN field."]
    #[inline(always)]
    pub const fn set_esc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Advance Slot Check When set, this bit enables the D MA to fetch the data from the buffer when the slot number (SLOTNUM) programmed in the Tx descriptor is equal to the reference slot number given in the RSN field or, ahead of the reference slot number by up to two slots This bit is applicable only when the ESC bit is set."]
    #[must_use]
    #[inline(always)]
    pub const fn asc(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Advance Slot Check When set, this bit enables the D MA to fetch the data from the buffer when the slot number (SLOTNUM) programmed in the Tx descriptor is equal to the reference slot number given in the RSN field or, ahead of the reference slot number by up to two slots This bit is applicable only when the ESC bit is set."]
    #[inline(always)]
    pub const fn set_asc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Reference Slot Number This field gives the current value of the reference slot number in the DMA."]
    #[must_use]
    #[inline(always)]
    pub const fn rsn(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x0f;
        val as u8
    }
    #[doc = "Reference Slot Number This field gives the current value of the reference slot number in the DMA."]
    #[inline(always)]
    pub const fn set_rsn(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
    }
}
impl Default for DmaCHxSlotFuncCtrlStat {
    #[inline(always)]
    fn default() -> DmaCHxSlotFuncCtrlStat {
        DmaCHxSlotFuncCtrlStat(0)
    }
}
impl core::fmt::Debug for DmaCHxSlotFuncCtrlStat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaCHxSlotFuncCtrlStat")
            .field("esc", &self.esc())
            .field("asc", &self.asc())
            .field("rsn", &self.rsn())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaCHxSlotFuncCtrlStat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "DmaCHxSlotFuncCtrlStat {{ esc: {=bool:?}, asc: {=bool:?}, rsn: {=u8:?} }}",
            self.esc(),
            self.asc(),
            self.rsn()
        )
    }
}
#[doc = "Channelx DMA status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaCHxStat(pub u32);
impl DmaCHxStat {
    #[doc = "Transmit Interrupt This bit indicates that the packet transmission is complete."]
    #[must_use]
    #[inline(always)]
    pub const fn ti(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit Interrupt This bit indicates that the packet transmission is complete."]
    #[inline(always)]
    pub const fn set_ti(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Transmit Process Stopped This bit is set when the transmission is stopped."]
    #[must_use]
    #[inline(always)]
    pub const fn tps(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit Process Stopped This bit is set when the transmission is stopped."]
    #[inline(always)]
    pub const fn set_tps(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Transmit Buffer Unavailable This bit indicates that the application owns the next descriptor in the transmit list, and the DMA cannot acquire it."]
    #[must_use]
    #[inline(always)]
    pub const fn tbu(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit Buffer Unavailable This bit indicates that the application owns the next descriptor in the transmit list, and the DMA cannot acquire it."]
    #[inline(always)]
    pub const fn set_tbu(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Receive Interrupt This bit indicates that the packet reception is complete."]
    #[must_use]
    #[inline(always)]
    pub const fn ri(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Receive Interrupt This bit indicates that the packet reception is complete."]
    #[inline(always)]
    pub const fn set_ri(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Receive Buffer Unavailable This bit indicates that the application owns the next in the receive list, and the DMA cannot acquire it."]
    #[must_use]
    #[inline(always)]
    pub const fn rbu(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Receive Buffer Unavailable This bit indicates that the application owns the next in the receive list, and the DMA cannot acquire it."]
    #[inline(always)]
    pub const fn set_rbu(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Receive Process Stopped This bit is asserted when the Rx process enters the Stopped state."]
    #[must_use]
    #[inline(always)]
    pub const fn rps(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Receive Process Stopped This bit is asserted when the Rx process enters the Stopped state."]
    #[inline(always)]
    pub const fn set_rps(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Receive Watchdog time out This bit is asserted when a packet with length greater than 2,048 bytes (10,240 bytes when Jumbo Packet mode is enabled) is received."]
    #[must_use]
    #[inline(always)]
    pub const fn rwt(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Receive Watchdog time out This bit is asserted when a packet with length greater than 2,048 bytes (10,240 bytes when Jumbo Packet mode is enabled) is received."]
    #[inline(always)]
    pub const fn set_rwt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Early Transmit Interrupt This bit indicates that the packet to be transmitted is fully transferred to the MTL Tx FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn eti(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Early Transmit Interrupt This bit indicates that the packet to be transmitted is fully transferred to the MTL Tx FIFO."]
    #[inline(always)]
    pub const fn set_eti(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Early Receive Interrupt This bit indicates that the DMA filled the first data buffer of the packet."]
    #[must_use]
    #[inline(always)]
    pub const fn eri(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Early Receive Interrupt This bit indicates that the DMA filled the first data buffer of the packet."]
    #[inline(always)]
    pub const fn set_eri(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Fatal Bus Error This bit indicates that a bus error occurred (as described in the EB field)."]
    #[must_use]
    #[inline(always)]
    pub const fn fbe(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Fatal Bus Error This bit indicates that a bus error occurred (as described in the EB field)."]
    #[inline(always)]
    pub const fn set_fbe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Abnormal Interrupt Summary Abnormal Interrupt Summary bit value is the logical OR of the following when the corresponding interrupt bits are enabled in the DMA Channel Interrupt Enable register Table 778: Bit 1: Transmit Process Stopped Bit 7: Receive Buffer Unavailable Bit 8: Receive Process Stopped Bit 10: Ear1y Transmit Interrupt Bit 12: Fatal Bus Error Only unmasked bits affect the Abnormal Interrupt Summary bit."]
    #[must_use]
    #[inline(always)]
    pub const fn ais(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Abnormal Interrupt Summary Abnormal Interrupt Summary bit value is the logical OR of the following when the corresponding interrupt bits are enabled in the DMA Channel Interrupt Enable register Table 778: Bit 1: Transmit Process Stopped Bit 7: Receive Buffer Unavailable Bit 8: Receive Process Stopped Bit 10: Ear1y Transmit Interrupt Bit 12: Fatal Bus Error Only unmasked bits affect the Abnormal Interrupt Summary bit."]
    #[inline(always)]
    pub const fn set_ais(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Normal Interrupt Summary Normal Interrupt Summary bit value is the logical OR of the following bits when the corresponding interrupt bits are enabled in the DMA Channel Interrupt Enable register Table 778: Bit 0: Transmit Interrupt Bit 2: Transmit Buffer Unavailable Bit 6: Receive Interrupt Bit 11: Early Receive Interrupt Only unmasked bits (interrupts for which interrupt enable is set in DMA Channel Interrupt Enable register Table 778) affect the Normal Interrupt Summary bit."]
    #[must_use]
    #[inline(always)]
    pub const fn nis(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Normal Interrupt Summary Normal Interrupt Summary bit value is the logical OR of the following bits when the corresponding interrupt bits are enabled in the DMA Channel Interrupt Enable register Table 778: Bit 0: Transmit Interrupt Bit 2: Transmit Buffer Unavailable Bit 6: Receive Interrupt Bit 11: Early Receive Interrupt Only unmasked bits (interrupts for which interrupt enable is set in DMA Channel Interrupt Enable register Table 778) affect the Normal Interrupt Summary bit."]
    #[inline(always)]
    pub const fn set_nis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "DMA Error Bits This field indicates the type of error that caused a Bus Error."]
    #[must_use]
    #[inline(always)]
    pub const fn eb(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x07;
        val as u8
    }
    #[doc = "DMA Error Bits This field indicates the type of error that caused a Bus Error."]
    #[inline(always)]
    pub const fn set_eb(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 16usize)) | (((val as u32) & 0x07) << 16usize);
    }
}
impl Default for DmaCHxStat {
    #[inline(always)]
    fn default() -> DmaCHxStat {
        DmaCHxStat(0)
    }
}
impl core::fmt::Debug for DmaCHxStat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaCHxStat")
            .field("ti", &self.ti())
            .field("tps", &self.tps())
            .field("tbu", &self.tbu())
            .field("ri", &self.ri())
            .field("rbu", &self.rbu())
            .field("rps", &self.rps())
            .field("rwt", &self.rwt())
            .field("eti", &self.eti())
            .field("eri", &self.eri())
            .field("fbe", &self.fbe())
            .field("ais", &self.ais())
            .field("nis", &self.nis())
            .field("eb", &self.eb())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaCHxStat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "DmaCHxStat {{ ti: {=bool:?}, tps: {=bool:?}, tbu: {=bool:?}, ri: {=bool:?}, rbu: {=bool:?}, rps: {=bool:?}, rwt: {=bool:?}, eti: {=bool:?}, eri: {=bool:?}, fbe: {=bool:?}, ais: {=bool:?}, nis: {=bool:?}, eb: {=u8:?} }}" , self . ti () , self . tps () , self . tbu () , self . ri () , self . rbu () , self . rps () , self . rwt () , self . eti () , self . eri () , self . fbe () , self . ais () , self . nis () , self . eb ())
    }
}
#[doc = "DMA Channelx Transmit Control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaCHxTxCtrl(pub u32);
impl DmaCHxTxCtrl {
    #[doc = "Start or Stop Transmission Command When this bit is set, transmission is placed in the Running state."]
    #[must_use]
    #[inline(always)]
    pub const fn st(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Start or Stop Transmission Command When this bit is set, transmission is placed in the Running state."]
    #[inline(always)]
    pub const fn set_st(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Transmit Channel Weight This field indicates the weight assigned to the corresponding Transmit channel."]
    #[must_use]
    #[inline(always)]
    pub const fn tcw(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x07;
        val as u8
    }
    #[doc = "Transmit Channel Weight This field indicates the weight assigned to the corresponding Transmit channel."]
    #[inline(always)]
    pub const fn set_tcw(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 1usize)) | (((val as u32) & 0x07) << 1usize);
    }
    #[doc = "Operate on Second Frame When this bit is set, it instructs the DMA to process the second packet of the Transmit data even before the status for the first packet is obtained."]
    #[must_use]
    #[inline(always)]
    pub const fn osf(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Operate on Second Frame When this bit is set, it instructs the DMA to process the second packet of the Transmit data even before the status for the first packet is obtained."]
    #[inline(always)]
    pub const fn set_osf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Transmit Programmable Burst Length These bits indicate the maximum number of beats to be transferred in one DMA data transfer."]
    #[must_use]
    #[inline(always)]
    pub const fn tx_pbl(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x3f;
        val as u8
    }
    #[doc = "Transmit Programmable Burst Length These bits indicate the maximum number of beats to be transferred in one DMA data transfer."]
    #[inline(always)]
    pub const fn set_tx_pbl(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 16usize)) | (((val as u32) & 0x3f) << 16usize);
    }
}
impl Default for DmaCHxTxCtrl {
    #[inline(always)]
    fn default() -> DmaCHxTxCtrl {
        DmaCHxTxCtrl(0)
    }
}
impl core::fmt::Debug for DmaCHxTxCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaCHxTxCtrl")
            .field("st", &self.st())
            .field("tcw", &self.tcw())
            .field("osf", &self.osf())
            .field("tx_pbl", &self.tx_pbl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaCHxTxCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "DmaCHxTxCtrl {{ st: {=bool:?}, tcw: {=u8:?}, osf: {=bool:?}, tx_pbl: {=u8:?} }}",
            self.st(),
            self.tcw(),
            self.osf(),
            self.tx_pbl()
        )
    }
}
#[doc = "no description available."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaCHxTxdescListAddr(pub u32);
impl DmaCHxTxdescListAddr {
    #[doc = "Start of transmit list This field contains the base address of the first in the Transmit list."]
    #[must_use]
    #[inline(always)]
    pub const fn stl(&self) -> u32 {
        let val = (self.0 >> 2usize) & 0x3fff_ffff;
        val as u32
    }
    #[doc = "Start of transmit list This field contains the base address of the first in the Transmit list."]
    #[inline(always)]
    pub const fn set_stl(&mut self, val: u32) {
        self.0 = (self.0 & !(0x3fff_ffff << 2usize)) | (((val as u32) & 0x3fff_ffff) << 2usize);
    }
}
impl Default for DmaCHxTxdescListAddr {
    #[inline(always)]
    fn default() -> DmaCHxTxdescListAddr {
        DmaCHxTxdescListAddr(0)
    }
}
impl core::fmt::Debug for DmaCHxTxdescListAddr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaCHxTxdescListAddr")
            .field("stl", &self.stl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaCHxTxdescListAddr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "DmaCHxTxdescListAddr {{ stl: {=u32:?} }}", self.stl())
    }
}
#[doc = "no description available."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaCHxTxdescRingLength(pub u32);
impl DmaCHxTxdescRingLength {
    #[doc = "Transmit Ring Length This field sets the maximum number of Tx descriptors in the circular ring."]
    #[must_use]
    #[inline(always)]
    pub const fn tdrl(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x03ff;
        val as u16
    }
    #[doc = "Transmit Ring Length This field sets the maximum number of Tx descriptors in the circular ring."]
    #[inline(always)]
    pub const fn set_tdrl(&mut self, val: u16) {
        self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
    }
}
impl Default for DmaCHxTxdescRingLength {
    #[inline(always)]
    fn default() -> DmaCHxTxdescRingLength {
        DmaCHxTxdescRingLength(0)
    }
}
impl core::fmt::Debug for DmaCHxTxdescRingLength {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaCHxTxdescRingLength")
            .field("tdrl", &self.tdrl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaCHxTxdescRingLength {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "DmaCHxTxdescRingLength {{ tdrl: {=u16:?} }}",
            self.tdrl()
        )
    }
}
#[doc = "no description available."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaCHxTxdescTailPtr(pub u32);
impl DmaCHxTxdescTailPtr {
    #[doc = "Transmit Tail Pointer This field contains the tail pointer for the Tx ring."]
    #[must_use]
    #[inline(always)]
    pub const fn tdtp(&self) -> u32 {
        let val = (self.0 >> 2usize) & 0x3fff_ffff;
        val as u32
    }
    #[doc = "Transmit Tail Pointer This field contains the tail pointer for the Tx ring."]
    #[inline(always)]
    pub const fn set_tdtp(&mut self, val: u32) {
        self.0 = (self.0 & !(0x3fff_ffff << 2usize)) | (((val as u32) & 0x3fff_ffff) << 2usize);
    }
}
impl Default for DmaCHxTxdescTailPtr {
    #[inline(always)]
    fn default() -> DmaCHxTxdescTailPtr {
        DmaCHxTxdescTailPtr(0)
    }
}
impl core::fmt::Debug for DmaCHxTxdescTailPtr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaCHxTxdescTailPtr")
            .field("tdtp", &self.tdtp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaCHxTxdescTailPtr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "DmaCHxTxdescTailPtr {{ tdtp: {=u32:?} }}", self.tdtp())
    }
}
#[doc = "DMA Debug Status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaDbgStat(pub u32);
impl DmaDbgStat {
    #[doc = "AHB Master Status When high, this bit indicates that the AHB master FSMs are in the non-idle state."]
    #[must_use]
    #[inline(always)]
    pub const fn ahsts(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "AHB Master Status When high, this bit indicates that the AHB master FSMs are in the non-idle state."]
    #[inline(always)]
    pub const fn set_ahsts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "DMA Channel 0 Receive Process State This field indicates the Rx DMA FSM state for Channel 0: 0x0: Stopped (Reset or Stop Receive Command issued) 0x1: Running (Fetching Rx Transfer ) 0x2: Reserved 0x3: Running (Waiting for Rx packet) 0x4: Suspended (Rx Unavailable) 0x5: Running (Closing the Rx) 0x6: Timestamp write state 0x7: Running (Transferring the received packet data from the Rx buffer to the system memory) This field does not generate an interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn rps0(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x0f;
        val as u8
    }
    #[doc = "DMA Channel 0 Receive Process State This field indicates the Rx DMA FSM state for Channel 0: 0x0: Stopped (Reset or Stop Receive Command issued) 0x1: Running (Fetching Rx Transfer ) 0x2: Reserved 0x3: Running (Waiting for Rx packet) 0x4: Suspended (Rx Unavailable) 0x5: Running (Closing the Rx) 0x6: Timestamp write state 0x7: Running (Transferring the received packet data from the Rx buffer to the system memory) This field does not generate an interrupt."]
    #[inline(always)]
    pub const fn set_rps0(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
    }
    #[doc = "DMA Channel 0 Transmit Process State This field indicates the Tx DMA FSM state for Channel 0: 000: Stopped (Reset or Stop Transmit Command issued) 0x1: Running (Fetching Tx Transfer) 0x2: Running (Waiting for status) 0x3: Running (Reading Data from system memory buffer and queuing it to the Tx buffer (Tx FIFO)) 0x4: Timestamp write state 0x5: Reserved for future use 0x6: Suspended (Tx Unavailable or Tx Buffer Underflow) 0x7: Running (Closing Tx ) This field does not generate an interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn tps0(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x0f;
        val as u8
    }
    #[doc = "DMA Channel 0 Transmit Process State This field indicates the Tx DMA FSM state for Channel 0: 000: Stopped (Reset or Stop Transmit Command issued) 0x1: Running (Fetching Tx Transfer) 0x2: Running (Waiting for status) 0x3: Running (Reading Data from system memory buffer and queuing it to the Tx buffer (Tx FIFO)) 0x4: Timestamp write state 0x5: Reserved for future use 0x6: Suspended (Tx Unavailable or Tx Buffer Underflow) 0x7: Running (Closing Tx ) This field does not generate an interrupt."]
    #[inline(always)]
    pub const fn set_tps0(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
    }
    #[doc = "DMA Channel 1 Receive Process State This field indicates the Rx DMA FSM state for Channel 1."]
    #[must_use]
    #[inline(always)]
    pub const fn rps1(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x0f;
        val as u8
    }
    #[doc = "DMA Channel 1 Receive Process State This field indicates the Rx DMA FSM state for Channel 1."]
    #[inline(always)]
    pub const fn set_rps1(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
    }
    #[doc = "DMA Channel 1 Transmit Process State This field indicates the Tx DMA FSM state for Channel 1."]
    #[must_use]
    #[inline(always)]
    pub const fn tps1(&self) -> u8 {
        let val = (self.0 >> 20usize) & 0x0f;
        val as u8
    }
    #[doc = "DMA Channel 1 Transmit Process State This field indicates the Tx DMA FSM state for Channel 1."]
    #[inline(always)]
    pub const fn set_tps1(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 20usize)) | (((val as u32) & 0x0f) << 20usize);
    }
}
impl Default for DmaDbgStat {
    #[inline(always)]
    fn default() -> DmaDbgStat {
        DmaDbgStat(0)
    }
}
impl core::fmt::Debug for DmaDbgStat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaDbgStat")
            .field("ahsts", &self.ahsts())
            .field("rps0", &self.rps0())
            .field("tps0", &self.tps0())
            .field("rps1", &self.rps1())
            .field("tps1", &self.tps1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaDbgStat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "DmaDbgStat {{ ahsts: {=bool:?}, rps0: {=u8:?}, tps0: {=u8:?}, rps1: {=u8:?}, tps1: {=u8:?} }}" , self . ahsts () , self . rps0 () , self . tps0 () , self . rps1 () , self . tps1 ())
    }
}
#[doc = "DMA Interrupt status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaIntrStat(pub u32);
impl DmaIntrStat {
    #[doc = "DMA Channel 0 Interrupt Status This bit indicates an interrupt event in DMA Channel 0."]
    #[must_use]
    #[inline(always)]
    pub const fn dc0is(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Channel 0 Interrupt Status This bit indicates an interrupt event in DMA Channel 0."]
    #[inline(always)]
    pub const fn set_dc0is(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "DMA Channel 1 Interrupt Status This bit indicates an interrupt event in DMA Channel 1."]
    #[must_use]
    #[inline(always)]
    pub const fn dc1is(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Channel 1 Interrupt Status This bit indicates an interrupt event in DMA Channel 1."]
    #[inline(always)]
    pub const fn set_dc1is(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "MTL Interrupt Status This bit indicates an interrupt event in the MTL."]
    #[must_use]
    #[inline(always)]
    pub const fn mtlis(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "MTL Interrupt Status This bit indicates an interrupt event in the MTL."]
    #[inline(always)]
    pub const fn set_mtlis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "MAC Interrupt Status This bit indicates an interrupt event in the MAC."]
    #[must_use]
    #[inline(always)]
    pub const fn macis(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "MAC Interrupt Status This bit indicates an interrupt event in the MAC."]
    #[inline(always)]
    pub const fn set_macis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
}
impl Default for DmaIntrStat {
    #[inline(always)]
    fn default() -> DmaIntrStat {
        DmaIntrStat(0)
    }
}
impl core::fmt::Debug for DmaIntrStat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaIntrStat")
            .field("dc0is", &self.dc0is())
            .field("dc1is", &self.dc1is())
            .field("mtlis", &self.mtlis())
            .field("macis", &self.macis())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaIntrStat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "DmaIntrStat {{ dc0is: {=bool:?}, dc1is: {=bool:?}, mtlis: {=bool:?}, macis: {=bool:?} }}" , self . dc0is () , self . dc1is () , self . mtlis () , self . macis ())
    }
}
#[doc = "DMA mode register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaMode(pub u32);
impl DmaMode {
    #[doc = "Software Reset When this bit is set, the MAC and the OMA controller reset the logic and all internal registers of the OMA, MTL, and MAC."]
    #[must_use]
    #[inline(always)]
    pub const fn swr(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Software Reset When this bit is set, the MAC and the OMA controller reset the logic and all internal registers of the OMA, MTL, and MAC."]
    #[inline(always)]
    pub const fn set_swr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "DMA Tx or Rx Arbitration Scheme This bit specifies the arbitration scheme between the Transmit and Receive paths of all channels: The Tx path has priority over the Rx path when the TXPR bit is set."]
    #[must_use]
    #[inline(always)]
    pub const fn da(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Tx or Rx Arbitration Scheme This bit specifies the arbitration scheme between the Transmit and Receive paths of all channels: The Tx path has priority over the Rx path when the TXPR bit is set."]
    #[inline(always)]
    pub const fn set_da(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Transmit Arbitration Algorithm This field is used to select the arbitration algorithm for the Transmit side when multiple Tx DMAs are selected."]
    #[must_use]
    #[inline(always)]
    pub const fn taa(&self) -> u8 {
        let val = (self.0 >> 2usize) & 0x07;
        val as u8
    }
    #[doc = "Transmit Arbitration Algorithm This field is used to select the arbitration algorithm for the Transmit side when multiple Tx DMAs are selected."]
    #[inline(always)]
    pub const fn set_taa(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 2usize)) | (((val as u32) & 0x07) << 2usize);
    }
    #[doc = "Transmit Priority When set, this bit indicates that the Tx DMA has higher priority than the Rx DMA during arbitration for the system-side bus."]
    #[must_use]
    #[inline(always)]
    pub const fn txpr(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit Priority When set, this bit indicates that the Tx DMA has higher priority than the Rx DMA during arbitration for the system-side bus."]
    #[inline(always)]
    pub const fn set_txpr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Priority Ratio These bits control the priority ratio in weighted round-robin arbitration between the Rx DMA and Tx DMA."]
    #[must_use]
    #[inline(always)]
    pub const fn pr(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x07;
        val as u8
    }
    #[doc = "Priority Ratio These bits control the priority ratio in weighted round-robin arbitration between the Rx DMA and Tx DMA."]
    #[inline(always)]
    pub const fn set_pr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
    }
}
impl Default for DmaMode {
    #[inline(always)]
    fn default() -> DmaMode {
        DmaMode(0)
    }
}
impl core::fmt::Debug for DmaMode {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaMode")
            .field("swr", &self.swr())
            .field("da", &self.da())
            .field("taa", &self.taa())
            .field("txpr", &self.txpr())
            .field("pr", &self.pr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaMode {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "DmaMode {{ swr: {=bool:?}, da: {=bool:?}, taa: {=u8:?}, txpr: {=bool:?}, pr: {=u8:?} }}" , self . swr () , self . da () , self . taa () , self . txpr () , self . pr ())
    }
}
#[doc = "DMA System Bus mode."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaSysbusMode(pub u32);
impl DmaSysbusMode {
    #[doc = "Fixed Burst Length When this bit is set to 1, the AHB master will initiate burst transfers of specified length (INCRx or SINGLE)."]
    #[must_use]
    #[inline(always)]
    pub const fn fb(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Fixed Burst Length When this bit is set to 1, the AHB master will initiate burst transfers of specified length (INCRx or SINGLE)."]
    #[inline(always)]
    pub const fn set_fb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Address-Aligned Beats When this bit is set to 1, the AHB master performs address-aligned burst transfers on Read and Write channels."]
    #[must_use]
    #[inline(always)]
    pub const fn aal(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Address-Aligned Beats When this bit is set to 1, the AHB master performs address-aligned burst transfers on Read and Write channels."]
    #[inline(always)]
    pub const fn set_aal(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Mixed Burst When this bit is set high and the FB bit is low, the AHB master performs undefined bursts transfers (INCR) for burst length of 16 or more."]
    #[must_use]
    #[inline(always)]
    pub const fn mb(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Mixed Burst When this bit is set high and the FB bit is low, the AHB master performs undefined bursts transfers (INCR) for burst length of 16 or more."]
    #[inline(always)]
    pub const fn set_mb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Rebuild INCRx Burst When this bit is set high and the AHB master gets SPLIT, RETRY, or EarlyBurst Termination (EBT) response, the AHB master interface rebuilds the pending beats of any initiated burst transfer with INCRx and SINGLEtransfers."]
    #[must_use]
    #[inline(always)]
    pub const fn rb(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Rebuild INCRx Burst When this bit is set high and the AHB master gets SPLIT, RETRY, or EarlyBurst Termination (EBT) response, the AHB master interface rebuilds the pending beats of any initiated burst transfer with INCRx and SINGLEtransfers."]
    #[inline(always)]
    pub const fn set_rb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
}
impl Default for DmaSysbusMode {
    #[inline(always)]
    fn default() -> DmaSysbusMode {
        DmaSysbusMode(0)
    }
}
impl core::fmt::Debug for DmaSysbusMode {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DmaSysbusMode")
            .field("fb", &self.fb())
            .field("aal", &self.aal())
            .field("mb", &self.mb())
            .field("rb", &self.rb())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DmaSysbusMode {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "DmaSysbusMode {{ fb: {=bool:?}, aal: {=bool:?}, mb: {=bool:?}, rb: {=bool:?} }}",
            self.fb(),
            self.aal(),
            self.mb(),
            self.rb()
        )
    }
}
#[doc = "no description available."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mac1usTicCountr(pub u32);
impl Mac1usTicCountr {
    #[doc = "1US TIC Counter The application must program this counter so that the number of clock cycles of CSR clock is 1us."]
    #[must_use]
    #[inline(always)]
    pub const fn tic_1us_cntr(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x0fff;
        val as u16
    }
    #[doc = "1US TIC Counter The application must program this counter so that the number of clock cycles of CSR clock is 1us."]
    #[inline(always)]
    pub const fn set_tic_1us_cntr(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
    }
}
impl Default for Mac1usTicCountr {
    #[inline(always)]
    fn default() -> Mac1usTicCountr {
        Mac1usTicCountr(0)
    }
}
impl core::fmt::Debug for Mac1usTicCountr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mac1usTicCountr")
            .field("tic_1us_cntr", &self.tic_1us_cntr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mac1usTicCountr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Mac1usTicCountr {{ tic_1us_cntr: {=u16:?} }}",
            self.tic_1us_cntr()
        )
    }
}
#[doc = "MAC address0 high register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacAddrHigh(pub u32);
impl MacAddrHigh {
    #[doc = "MAC Address0 \\[47:32\\] This field contains the upper 16 bits (47:32) of the 6-byte first MAC address."]
    #[must_use]
    #[inline(always)]
    pub const fn a47_32(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "MAC Address0 \\[47:32\\] This field contains the upper 16 bits (47:32) of the 6-byte first MAC address."]
    #[inline(always)]
    pub const fn set_a47_32(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "DMA Channel Select This field contains the DMA Channel number to which the Rx packet whose DA matches the MAC Address content is routed."]
    #[must_use]
    #[inline(always)]
    pub const fn dcs(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Channel Select This field contains the DMA Channel number to which the Rx packet whose DA matches the MAC Address content is routed."]
    #[inline(always)]
    pub const fn set_dcs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Address Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ae(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Address Enable."]
    #[inline(always)]
    pub const fn set_ae(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for MacAddrHigh {
    #[inline(always)]
    fn default() -> MacAddrHigh {
        MacAddrHigh(0)
    }
}
impl core::fmt::Debug for MacAddrHigh {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacAddrHigh")
            .field("a47_32", &self.a47_32())
            .field("dcs", &self.dcs())
            .field("ae", &self.ae())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacAddrHigh {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MacAddrHigh {{ a47_32: {=u16:?}, dcs: {=bool:?}, ae: {=bool:?} }}",
            self.a47_32(),
            self.dcs(),
            self.ae()
        )
    }
}
#[doc = "MAC configuration register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacConfig(pub u32);
impl MacConfig {
    #[doc = "Receiver Enable When this bit is set, the receiver state machine of the MAC is enabled for receiving frames from the MII."]
    #[must_use]
    #[inline(always)]
    pub const fn re(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Receiver Enable When this bit is set, the receiver state machine of the MAC is enabled for receiving frames from the MII."]
    #[inline(always)]
    pub const fn set_re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Transmitter Enable When this bit is set, the transmit state machine of the MAC is enabled for transmission on the MII."]
    #[must_use]
    #[inline(always)]
    pub const fn te(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Transmitter Enable When this bit is set, the transmit state machine of the MAC is enabled for transmission on the MII."]
    #[inline(always)]
    pub const fn set_te(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Preamble Length for Transmit packets These bits control the number of preamble bytes that are added to the beginning of every Tx packet."]
    #[must_use]
    #[inline(always)]
    pub const fn prelen(&self) -> u8 {
        let val = (self.0 >> 2usize) & 0x03;
        val as u8
    }
    #[doc = "Preamble Length for Transmit packets These bits control the number of preamble bytes that are added to the beginning of every Tx packet."]
    #[inline(always)]
    pub const fn set_prelen(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val as u32) & 0x03) << 2usize);
    }
    #[doc = "Deferral Check When this bit is set, the deferral check function is enabled in the MAC."]
    #[must_use]
    #[inline(always)]
    pub const fn dc(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Deferral Check When this bit is set, the deferral check function is enabled in the MAC."]
    #[inline(always)]
    pub const fn set_dc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Back-Off Limit The Back-Off limit determines the random integer number (r) of slot time delays (4,096 bit times for 1000 Mbps and 512 bit times for 10/100 Mbps) the MAC waits before rescheduling a transmission attempt during retries after a collision."]
    #[must_use]
    #[inline(always)]
    pub const fn bl(&self) -> u8 {
        let val = (self.0 >> 5usize) & 0x03;
        val as u8
    }
    #[doc = "Back-Off Limit The Back-Off limit determines the random integer number (r) of slot time delays (4,096 bit times for 1000 Mbps and 512 bit times for 10/100 Mbps) the MAC waits before rescheduling a transmission attempt during retries after a collision."]
    #[inline(always)]
    pub const fn set_bl(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 5usize)) | (((val as u32) & 0x03) << 5usize);
    }
    #[doc = "Disable Retry When this bit is set, the MAC will attempt only one transmission."]
    #[must_use]
    #[inline(always)]
    pub const fn dr(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Disable Retry When this bit is set, the MAC will attempt only one transmission."]
    #[inline(always)]
    pub const fn set_dr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Disable Carrier Sense During Transmission When this bit is set, the MAC transmitter ignores the MII CRS signal during packet transmission in the half-duplex mode."]
    #[must_use]
    #[inline(always)]
    pub const fn dcrs(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Disable Carrier Sense During Transmission When this bit is set, the MAC transmitter ignores the MII CRS signal during packet transmission in the half-duplex mode."]
    #[inline(always)]
    pub const fn set_dcrs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Disable Receive Own When this bit is set, the MAC disables the reception of frames when the gmii_txen_o is asserted in Half-Duplex mode."]
    #[must_use]
    #[inline(always)]
    pub const fn do_(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Disable Receive Own When this bit is set, the MAC disables the reception of frames when the gmii_txen_o is asserted in Half-Duplex mode."]
    #[inline(always)]
    pub const fn set_do_(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Enable Carrier Sense Before Transmission in Full-Duplex Mode When this bit is set, the MAC transmitter checks the CRS signal before packet transmission in the full-duplex mode."]
    #[must_use]
    #[inline(always)]
    pub const fn ecrsfd(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Carrier Sense Before Transmission in Full-Duplex Mode When this bit is set, the MAC transmitter checks the CRS signal before packet transmission in the full-duplex mode."]
    #[inline(always)]
    pub const fn set_ecrsfd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Loopback Mode When this bit is set, the MAC operates in loopback mode at MII."]
    #[must_use]
    #[inline(always)]
    pub const fn lm(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Loopback Mode When this bit is set, the MAC operates in loopback mode at MII."]
    #[inline(always)]
    pub const fn set_lm(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Duplex Mode When this bit is set, the MAC operates in a Full-Duplex mode where it can transmit and receive simultaneously."]
    #[must_use]
    #[inline(always)]
    pub const fn dm(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Duplex Mode When this bit is set, the MAC operates in a Full-Duplex mode where it can transmit and receive simultaneously."]
    #[inline(always)]
    pub const fn set_dm(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Speed Indicates the speed in Fast Ethernet (MII) mode: This bit is reserved (RO) by default and is enabled only when RMII/SMII is enabled during configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn fes(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Speed Indicates the speed in Fast Ethernet (MII) mode: This bit is reserved (RO) by default and is enabled only when RMII/SMII is enabled during configuration."]
    #[inline(always)]
    pub const fn set_fes(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Portselect."]
    #[must_use]
    #[inline(always)]
    pub const fn ps(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Portselect."]
    #[inline(always)]
    pub const fn set_ps(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Jumbo Frame Enable When this bit is set, MAC allows Jumbo frames of 9,018 bytes (9,022 bytes for tagged frames) without reporting a giant frame error in the receive frame status."]
    #[must_use]
    #[inline(always)]
    pub const fn je(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Jumbo Frame Enable When this bit is set, MAC allows Jumbo frames of 9,018 bytes (9,022 bytes for tagged frames) without reporting a giant frame error in the receive frame status."]
    #[inline(always)]
    pub const fn set_je(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Jabber Disable When this bit is set, the MAC disables the jabber timer on the transmitter, and can transfer frames of up to 16,384 bytes."]
    #[must_use]
    #[inline(always)]
    pub const fn jd(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Jabber Disable When this bit is set, the MAC disables the jabber timer on the transmitter, and can transfer frames of up to 16,384 bytes."]
    #[inline(always)]
    pub const fn set_jd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Packet Burst Enable When this bit is set, the MAC allows packet bursting during transmission in the MII half-duplex mode."]
    #[must_use]
    #[inline(always)]
    pub const fn be(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Packet Burst Enable When this bit is set, the MAC allows packet bursting during transmission in the MII half-duplex mode."]
    #[inline(always)]
    pub const fn set_be(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Watchdog Disable When this bit is set, the MAC disables the watchdog timer on the receiver, and can receive frames of up to 16,384 bytes."]
    #[must_use]
    #[inline(always)]
    pub const fn wd(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Watchdog Disable When this bit is set, the MAC disables the watchdog timer on the receiver, and can receive frames of up to 16,384 bytes."]
    #[inline(always)]
    pub const fn set_wd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Automatic Pad or CRC Stripping When this bit is set, the MAC strips the Pad or FCS field on the incoming packets only if the value of the length field is less than 1,536 bytes."]
    #[must_use]
    #[inline(always)]
    pub const fn acs(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Automatic Pad or CRC Stripping When this bit is set, the MAC strips the Pad or FCS field on the incoming packets only if the value of the length field is less than 1,536 bytes."]
    #[inline(always)]
    pub const fn set_acs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "CRC stripping for Type packets When this bit is set, the last four bytes (FCS) of all packets of Ether type (type field greater than 1,536) are stripped and dropped before forwarding the packet to the application."]
    #[must_use]
    #[inline(always)]
    pub const fn cst(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "CRC stripping for Type packets When this bit is set, the last four bytes (FCS) of all packets of Ether type (type field greater than 1,536) are stripped and dropped before forwarding the packet to the application."]
    #[inline(always)]
    pub const fn set_cst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "IEEE 802."]
    #[must_use]
    #[inline(always)]
    pub const fn s2kp(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "IEEE 802."]
    #[inline(always)]
    pub const fn set_s2kp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Giant Packet Size Limit Control Enable When this bit is set, the MAC considers the value in GPSL field in MAC Ext Configuration register to declare a received packet as Giant packet."]
    #[must_use]
    #[inline(always)]
    pub const fn gpslce(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "Giant Packet Size Limit Control Enable When this bit is set, the MAC considers the value in GPSL field in MAC Ext Configuration register to declare a received packet as Giant packet."]
    #[inline(always)]
    pub const fn set_gpslce(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "Inter-Packet Gap These bits control the minimum IPG between packets during transmission."]
    #[must_use]
    #[inline(always)]
    pub const fn ipg(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0x07;
        val as u8
    }
    #[doc = "Inter-Packet Gap These bits control the minimum IPG between packets during transmission."]
    #[inline(always)]
    pub const fn set_ipg(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 24usize)) | (((val as u32) & 0x07) << 24usize);
    }
    #[doc = "Checksum Offload When set, this bit enables the IPv4 header checksum checking and IPv4 or IPv6 TCP, UDP, or ICMP payload checksum checking."]
    #[must_use]
    #[inline(always)]
    pub const fn ipc(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Checksum Offload When set, this bit enables the IPv4 header checksum checking and IPv4 or IPv6 TCP, UDP, or ICMP payload checksum checking."]
    #[inline(always)]
    pub const fn set_ipc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
}
impl Default for MacConfig {
    #[inline(always)]
    fn default() -> MacConfig {
        MacConfig(0)
    }
}
impl core::fmt::Debug for MacConfig {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacConfig")
            .field("re", &self.re())
            .field("te", &self.te())
            .field("prelen", &self.prelen())
            .field("dc", &self.dc())
            .field("bl", &self.bl())
            .field("dr", &self.dr())
            .field("dcrs", &self.dcrs())
            .field("do_", &self.do_())
            .field("ecrsfd", &self.ecrsfd())
            .field("lm", &self.lm())
            .field("dm", &self.dm())
            .field("fes", &self.fes())
            .field("ps", &self.ps())
            .field("je", &self.je())
            .field("jd", &self.jd())
            .field("be", &self.be())
            .field("wd", &self.wd())
            .field("acs", &self.acs())
            .field("cst", &self.cst())
            .field("s2kp", &self.s2kp())
            .field("gpslce", &self.gpslce())
            .field("ipg", &self.ipg())
            .field("ipc", &self.ipc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacConfig {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MacConfig {{ re: {=bool:?}, te: {=bool:?}, prelen: {=u8:?}, dc: {=bool:?}, bl: {=u8:?}, dr: {=bool:?}, dcrs: {=bool:?}, do_: {=bool:?}, ecrsfd: {=bool:?}, lm: {=bool:?}, dm: {=bool:?}, fes: {=bool:?}, ps: {=bool:?}, je: {=bool:?}, jd: {=bool:?}, be: {=bool:?}, wd: {=bool:?}, acs: {=bool:?}, cst: {=bool:?}, s2kp: {=bool:?}, gpslce: {=bool:?}, ipg: {=u8:?}, ipc: {=bool:?} }}" , self . re () , self . te () , self . prelen () , self . dc () , self . bl () , self . dr () , self . dcrs () , self . do_ () , self . ecrsfd () , self . lm () , self . dm () , self . fes () , self . ps () , self . je () , self . jd () , self . be () , self . wd () , self . acs () , self . cst () , self . s2kp () , self . gpslce () , self . ipg () , self . ipc ())
    }
}
#[doc = "MAC debug register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacDbg(pub u32);
impl MacDbg {
    #[doc = "MAC MII Receive Protocol Engine Status When this bit is set, it indicates that the MAC MII receive protocol engine is actively receiving data, and it is not in the Idle state."]
    #[must_use]
    #[inline(always)]
    pub const fn repests(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "MAC MII Receive Protocol Engine Status When this bit is set, it indicates that the MAC MII receive protocol engine is actively receiving data, and it is not in the Idle state."]
    #[inline(always)]
    pub const fn set_repests(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "MAC Receive Packet Controller FIFO Status When this bit is set, this field indicates the active state of the small FIFO Read and Write controllers of the MAC Receive Packet Controller module."]
    #[must_use]
    #[inline(always)]
    pub const fn rfcfcsts(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x03;
        val as u8
    }
    #[doc = "MAC Receive Packet Controller FIFO Status When this bit is set, this field indicates the active state of the small FIFO Read and Write controllers of the MAC Receive Packet Controller module."]
    #[inline(always)]
    pub const fn set_rfcfcsts(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 1usize)) | (((val as u32) & 0x03) << 1usize);
    }
    #[doc = "MAC MII Transmit Protocol Engine Status When this bit is set, it indicates that the MAC or MII transmit protocol engine is actively transmitting data, and it is not in the Idle state."]
    #[must_use]
    #[inline(always)]
    pub const fn tpests(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "MAC MII Transmit Protocol Engine Status When this bit is set, it indicates that the MAC or MII transmit protocol engine is actively transmitting data, and it is not in the Idle state."]
    #[inline(always)]
    pub const fn set_tpests(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "MAC Transmit Packet Controller Status This field indicates the state of the MAC Transmit Packet Controller module."]
    #[must_use]
    #[inline(always)]
    pub const fn tfcsts(&self) -> u8 {
        let val = (self.0 >> 17usize) & 0x03;
        val as u8
    }
    #[doc = "MAC Transmit Packet Controller Status This field indicates the state of the MAC Transmit Packet Controller module."]
    #[inline(always)]
    pub const fn set_tfcsts(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 17usize)) | (((val as u32) & 0x03) << 17usize);
    }
}
impl Default for MacDbg {
    #[inline(always)]
    fn default() -> MacDbg {
        MacDbg(0)
    }
}
impl core::fmt::Debug for MacDbg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacDbg")
            .field("repests", &self.repests())
            .field("rfcfcsts", &self.rfcfcsts())
            .field("tpests", &self.tpests())
            .field("tfcsts", &self.tfcsts())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacDbg {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MacDbg {{ repests: {=bool:?}, rfcfcsts: {=u8:?}, tpests: {=bool:?}, tfcsts: {=u8:?} }}" , self . repests () , self . rfcfcsts () , self . tpests () , self . tfcsts ())
    }
}
#[doc = "no description available."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacExtConfig(pub u32);
impl MacExtConfig {
    #[doc = "Giant Packet Size Limit If the received packet size is greater than the value programmed in this field in units of bytes, the MAC declares the received packet as Giant packet."]
    #[must_use]
    #[inline(always)]
    pub const fn gpsl(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x3fff;
        val as u16
    }
    #[doc = "Giant Packet Size Limit If the received packet size is greater than the value programmed in this field in units of bytes, the MAC declares the received packet as Giant packet."]
    #[inline(always)]
    pub const fn set_gpsl(&mut self, val: u16) {
        self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
    }
    #[doc = "Disable CRC Checking for Received Packets When this bit is set, the MAC receiver does not check the CRC field in the received packets."]
    #[must_use]
    #[inline(always)]
    pub const fn dcrcc(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Disable CRC Checking for Received Packets When this bit is set, the MAC receiver does not check the CRC field in the received packets."]
    #[inline(always)]
    pub const fn set_dcrcc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Slow Protocol Detection Enable When this bit is set, MAC processes the Slow Protocol packets (Ether Type 0x8809) and provides the Rx status."]
    #[must_use]
    #[inline(always)]
    pub const fn spen(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Slow Protocol Detection Enable When this bit is set, MAC processes the Slow Protocol packets (Ether Type 0x8809) and provides the Rx status."]
    #[inline(always)]
    pub const fn set_spen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Unicast Slow Protocol Packet Detect When this bit is set, the MAC detects the Slow Protocol packets with unicast address of the station specified in the MAC Address High Table 747 and MAC Address Low Table 748 registers."]
    #[must_use]
    #[inline(always)]
    pub const fn usp(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Unicast Slow Protocol Packet Detect When this bit is set, the MAC detects the Slow Protocol packets with unicast address of the station specified in the MAC Address High Table 747 and MAC Address Low Table 748 registers."]
    #[inline(always)]
    pub const fn set_usp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
}
impl Default for MacExtConfig {
    #[inline(always)]
    fn default() -> MacExtConfig {
        MacExtConfig(0)
    }
}
impl core::fmt::Debug for MacExtConfig {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacExtConfig")
            .field("gpsl", &self.gpsl())
            .field("dcrcc", &self.dcrcc())
            .field("spen", &self.spen())
            .field("usp", &self.usp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacExtConfig {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MacExtConfig {{ gpsl: {=u16:?}, dcrcc: {=bool:?}, spen: {=bool:?}, usp: {=bool:?} }}",
            self.gpsl(),
            self.dcrcc(),
            self.spen(),
            self.usp()
        )
    }
}
#[doc = "MAC frame filter register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacFrameFilter(pub u32);
impl MacFrameFilter {
    #[doc = "Promiscuous Mode When this bit is set, the Address Filter module passes all incoming frames regardless of its destination or source address."]
    #[must_use]
    #[inline(always)]
    pub const fn pr(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Promiscuous Mode When this bit is set, the Address Filter module passes all incoming frames regardless of its destination or source address."]
    #[inline(always)]
    pub const fn set_pr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "DA Inverse Filtering When this bit is set, the Address Check block operates in inverse filtering mode for the DA address comparison for both unicast and multicast frames."]
    #[must_use]
    #[inline(always)]
    pub const fn daif(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "DA Inverse Filtering When this bit is set, the Address Check block operates in inverse filtering mode for the DA address comparison for both unicast and multicast frames."]
    #[inline(always)]
    pub const fn set_daif(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Pass All Multicast When set, this bit indicates that all received frames with a multicast destination address (first bit in the destination address field is '1') are passed."]
    #[must_use]
    #[inline(always)]
    pub const fn pm(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Pass All Multicast When set, this bit indicates that all received frames with a multicast destination address (first bit in the destination address field is '1') are passed."]
    #[inline(always)]
    pub const fn set_pm(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Disable Broadcast Frames When this bit is set, the AFM module filters all incoming broadcast frames."]
    #[must_use]
    #[inline(always)]
    pub const fn dbf(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Disable Broadcast Frames When this bit is set, the AFM module filters all incoming broadcast frames."]
    #[inline(always)]
    pub const fn set_dbf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Pass Control Frames These bits control the forwarding of all control frames (including unicast and multicast PAUSE frames)."]
    #[must_use]
    #[inline(always)]
    pub const fn pcf(&self) -> u8 {
        let val = (self.0 >> 6usize) & 0x03;
        val as u8
    }
    #[doc = "Pass Control Frames These bits control the forwarding of all control frames (including unicast and multicast PAUSE frames)."]
    #[inline(always)]
    pub const fn set_pcf(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 6usize)) | (((val as u32) & 0x03) << 6usize);
    }
    #[doc = "SA Inverse Filtering When this bit is set, the Address Check block operates in the inverse filtering mode for SA address comparison."]
    #[must_use]
    #[inline(always)]
    pub const fn saif(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "SA Inverse Filtering When this bit is set, the Address Check block operates in the inverse filtering mode for SA address comparison."]
    #[inline(always)]
    pub const fn set_saif(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Source Address Filter Enable When this bit is set, the MAC compares the SA field of the received packets with the values programmed in the enabled SA registers."]
    #[must_use]
    #[inline(always)]
    pub const fn saf(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Source Address Filter Enable When this bit is set, the MAC compares the SA field of the received packets with the values programmed in the enabled SA registers."]
    #[inline(always)]
    pub const fn set_saf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Receive all When this bit is set, the MAC Receiver module passes to the Application all frames received irrespective of whether they pass the address filter."]
    #[must_use]
    #[inline(always)]
    pub const fn ra(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Receive all When this bit is set, the MAC Receiver module passes to the Application all frames received irrespective of whether they pass the address filter."]
    #[inline(always)]
    pub const fn set_ra(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for MacFrameFilter {
    #[inline(always)]
    fn default() -> MacFrameFilter {
        MacFrameFilter(0)
    }
}
impl core::fmt::Debug for MacFrameFilter {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacFrameFilter")
            .field("pr", &self.pr())
            .field("daif", &self.daif())
            .field("pm", &self.pm())
            .field("dbf", &self.dbf())
            .field("pcf", &self.pcf())
            .field("saif", &self.saif())
            .field("saf", &self.saf())
            .field("ra", &self.ra())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacFrameFilter {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MacFrameFilter {{ pr: {=bool:?}, daif: {=bool:?}, pm: {=bool:?}, dbf: {=bool:?}, pcf: {=u8:?}, saif: {=bool:?}, saf: {=bool:?}, ra: {=bool:?} }}" , self . pr () , self . daif () , self . pm () , self . dbf () , self . pcf () , self . saif () , self . saf () , self . ra ())
    }
}
#[doc = "MAC hardware feature register 0x0201."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacHwFeat0(pub u32);
impl MacHwFeat0 {
    #[doc = "10 or 100 Mbps Support."]
    #[must_use]
    #[inline(always)]
    pub const fn miisel(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "10 or 100 Mbps Support."]
    #[inline(always)]
    pub const fn set_miisel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Half-duplex Support."]
    #[must_use]
    #[inline(always)]
    pub const fn hdsel(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Half-duplex Support."]
    #[inline(always)]
    pub const fn set_hdsel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Hash Table Based Filtering option."]
    #[must_use]
    #[inline(always)]
    pub const fn vlhash(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Hash Table Based Filtering option."]
    #[inline(always)]
    pub const fn set_vlhash(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "SMA (MDIO) Interface."]
    #[must_use]
    #[inline(always)]
    pub const fn smasel(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "SMA (MDIO) Interface."]
    #[inline(always)]
    pub const fn set_smasel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "PMT Remote Wake-up Packet Detection."]
    #[must_use]
    #[inline(always)]
    pub const fn rwksel(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "PMT Remote Wake-up Packet Detection."]
    #[inline(always)]
    pub const fn set_rwksel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "PMT magic packet detection."]
    #[must_use]
    #[inline(always)]
    pub const fn mgksel(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "PMT magic packet detection."]
    #[inline(always)]
    pub const fn set_mgksel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "RMON Module Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn mmcsel(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "RMON Module Enable."]
    #[inline(always)]
    pub const fn set_mmcsel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "ARP Offload Enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn arpoffsel(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "ARP Offload Enabled."]
    #[inline(always)]
    pub const fn set_arpoffsel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "IEEE 1588-2008 Timestamp support."]
    #[must_use]
    #[inline(always)]
    pub const fn tssel(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "IEEE 1588-2008 Timestamp support."]
    #[inline(always)]
    pub const fn set_tssel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Energy Efficient Ethernet Support."]
    #[must_use]
    #[inline(always)]
    pub const fn eeesel(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Energy Efficient Ethernet Support."]
    #[inline(always)]
    pub const fn set_eeesel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Transmit Checksum Offload Support."]
    #[must_use]
    #[inline(always)]
    pub const fn txcoesel(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit Checksum Offload Support."]
    #[inline(always)]
    pub const fn set_txcoesel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Receive Checksum Offload Support."]
    #[must_use]
    #[inline(always)]
    pub const fn rxcoesel(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Receive Checksum Offload Support."]
    #[inline(always)]
    pub const fn set_rxcoesel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Timestamp System Time Source."]
    #[must_use]
    #[inline(always)]
    pub const fn tsstssel(&self) -> u8 {
        let val = (self.0 >> 25usize) & 0x03;
        val as u8
    }
    #[doc = "Timestamp System Time Source."]
    #[inline(always)]
    pub const fn set_tsstssel(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 25usize)) | (((val as u32) & 0x03) << 25usize);
    }
    #[doc = "Active PHY Selected."]
    #[must_use]
    #[inline(always)]
    pub const fn actphysel(&self) -> u8 {
        let val = (self.0 >> 28usize) & 0x07;
        val as u8
    }
    #[doc = "Active PHY Selected."]
    #[inline(always)]
    pub const fn set_actphysel(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 28usize)) | (((val as u32) & 0x07) << 28usize);
    }
}
impl Default for MacHwFeat0 {
    #[inline(always)]
    fn default() -> MacHwFeat0 {
        MacHwFeat0(0)
    }
}
impl core::fmt::Debug for MacHwFeat0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacHwFeat0")
            .field("miisel", &self.miisel())
            .field("hdsel", &self.hdsel())
            .field("vlhash", &self.vlhash())
            .field("smasel", &self.smasel())
            .field("rwksel", &self.rwksel())
            .field("mgksel", &self.mgksel())
            .field("mmcsel", &self.mmcsel())
            .field("arpoffsel", &self.arpoffsel())
            .field("tssel", &self.tssel())
            .field("eeesel", &self.eeesel())
            .field("txcoesel", &self.txcoesel())
            .field("rxcoesel", &self.rxcoesel())
            .field("tsstssel", &self.tsstssel())
            .field("actphysel", &self.actphysel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacHwFeat0 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MacHwFeat0 {{ miisel: {=bool:?}, hdsel: {=bool:?}, vlhash: {=bool:?}, smasel: {=bool:?}, rwksel: {=bool:?}, mgksel: {=bool:?}, mmcsel: {=bool:?}, arpoffsel: {=bool:?}, tssel: {=bool:?}, eeesel: {=bool:?}, txcoesel: {=bool:?}, rxcoesel: {=bool:?}, tsstssel: {=u8:?}, actphysel: {=u8:?} }}" , self . miisel () , self . hdsel () , self . vlhash () , self . smasel () , self . rwksel () , self . mgksel () , self . mmcsel () , self . arpoffsel () , self . tssel () , self . eeesel () , self . txcoesel () , self . rxcoesel () , self . tsstssel () , self . actphysel ())
    }
}
#[doc = "MAC hardware feature register 0x0201."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacHwFeat1(pub u32);
impl MacHwFeat1 {
    #[doc = "MTL Receive FIFO Size."]
    #[must_use]
    #[inline(always)]
    pub const fn rxfifosize(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "MTL Receive FIFO Size."]
    #[inline(always)]
    pub const fn set_rxfifosize(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
    #[doc = "MTL Transmit FIFO Size."]
    #[must_use]
    #[inline(always)]
    pub const fn txfifosize(&self) -> u8 {
        let val = (self.0 >> 6usize) & 0x1f;
        val as u8
    }
    #[doc = "MTL Transmit FIFO Size."]
    #[inline(always)]
    pub const fn set_txfifosize(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 6usize)) | (((val as u32) & 0x1f) << 6usize);
    }
    #[doc = "One-Step Timestamping Feature."]
    #[must_use]
    #[inline(always)]
    pub const fn osten(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "One-Step Timestamping Feature."]
    #[inline(always)]
    pub const fn set_osten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "PTP OffLoad Feature."]
    #[must_use]
    #[inline(always)]
    pub const fn ptoen(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "PTP OffLoad Feature."]
    #[inline(always)]
    pub const fn set_ptoen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "IEEE 1588 High Word Register Feature."]
    #[must_use]
    #[inline(always)]
    pub const fn advthword(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "IEEE 1588 High Word Register Feature."]
    #[inline(always)]
    pub const fn set_advthword(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Address width."]
    #[must_use]
    #[inline(always)]
    pub const fn addr64(&self) -> u8 {
        let val = (self.0 >> 14usize) & 0x03;
        val as u8
    }
    #[doc = "Address width."]
    #[inline(always)]
    pub const fn set_addr64(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 14usize)) | (((val as u32) & 0x03) << 14usize);
    }
    #[doc = "Data Center Bridging feature."]
    #[must_use]
    #[inline(always)]
    pub const fn dcben(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Data Center Bridging feature."]
    #[inline(always)]
    pub const fn set_dcben(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Split Header Structure feature."]
    #[must_use]
    #[inline(always)]
    pub const fn spen(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Split Header Structure feature."]
    #[inline(always)]
    pub const fn set_spen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "TCP Segment Offload Feature."]
    #[must_use]
    #[inline(always)]
    pub const fn tsoen(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "TCP Segment Offload Feature."]
    #[inline(always)]
    pub const fn set_tsoen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "DMA Debug Register Feature."]
    #[must_use]
    #[inline(always)]
    pub const fn dbgmema(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Debug Register Feature."]
    #[inline(always)]
    pub const fn set_dbgmema(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Audio Video Bridging Feature."]
    #[must_use]
    #[inline(always)]
    pub const fn avsel(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Audio Video Bridging Feature."]
    #[inline(always)]
    pub const fn set_avsel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Low Power Mode Feature Support."]
    #[must_use]
    #[inline(always)]
    pub const fn lpmodeen(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "Low Power Mode Feature Support."]
    #[inline(always)]
    pub const fn set_lpmodeen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "Hash Table Size."]
    #[must_use]
    #[inline(always)]
    pub const fn hashtblsz(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0x03;
        val as u8
    }
    #[doc = "Hash Table Size."]
    #[inline(always)]
    pub const fn set_hashtblsz(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 24usize)) | (((val as u32) & 0x03) << 24usize);
    }
    #[doc = "Total Number of L3 and L4 Filters."]
    #[must_use]
    #[inline(always)]
    pub const fn l3_l4_filter(&self) -> u8 {
        let val = (self.0 >> 27usize) & 0x0f;
        val as u8
    }
    #[doc = "Total Number of L3 and L4 Filters."]
    #[inline(always)]
    pub const fn set_l3_l4_filter(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 27usize)) | (((val as u32) & 0x0f) << 27usize);
    }
}
impl Default for MacHwFeat1 {
    #[inline(always)]
    fn default() -> MacHwFeat1 {
        MacHwFeat1(0)
    }
}
impl core::fmt::Debug for MacHwFeat1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacHwFeat1")
            .field("rxfifosize", &self.rxfifosize())
            .field("txfifosize", &self.txfifosize())
            .field("osten", &self.osten())
            .field("ptoen", &self.ptoen())
            .field("advthword", &self.advthword())
            .field("addr64", &self.addr64())
            .field("dcben", &self.dcben())
            .field("spen", &self.spen())
            .field("tsoen", &self.tsoen())
            .field("dbgmema", &self.dbgmema())
            .field("avsel", &self.avsel())
            .field("lpmodeen", &self.lpmodeen())
            .field("hashtblsz", &self.hashtblsz())
            .field("l3_l4_filter", &self.l3_l4_filter())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacHwFeat1 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MacHwFeat1 {{ rxfifosize: {=u8:?}, txfifosize: {=u8:?}, osten: {=bool:?}, ptoen: {=bool:?}, advthword: {=bool:?}, addr64: {=u8:?}, dcben: {=bool:?}, spen: {=bool:?}, tsoen: {=bool:?}, dbgmema: {=bool:?}, avsel: {=bool:?}, lpmodeen: {=bool:?}, hashtblsz: {=u8:?}, l3_l4_filter: {=u8:?} }}" , self . rxfifosize () , self . txfifosize () , self . osten () , self . ptoen () , self . advthword () , self . addr64 () , self . dcben () , self . spen () , self . tsoen () , self . dbgmema () , self . avsel () , self . lpmodeen () , self . hashtblsz () , self . l3_l4_filter ())
    }
}
#[doc = "MAC hardware feature register 0x0201."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacHwFeat2(pub u32);
impl MacHwFeat2 {
    #[doc = "Number of MTL Receive Queues."]
    #[must_use]
    #[inline(always)]
    pub const fn rxqcnt(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Number of MTL Receive Queues."]
    #[inline(always)]
    pub const fn set_rxqcnt(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Number of MTL Transmit Queues."]
    #[must_use]
    #[inline(always)]
    pub const fn txqcnt(&self) -> u8 {
        let val = (self.0 >> 6usize) & 0x0f;
        val as u8
    }
    #[doc = "Number of MTL Transmit Queues."]
    #[inline(always)]
    pub const fn set_txqcnt(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 6usize)) | (((val as u32) & 0x0f) << 6usize);
    }
    #[doc = "Number of DMA Receive Channels."]
    #[must_use]
    #[inline(always)]
    pub const fn rxchcnt(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x0f;
        val as u8
    }
    #[doc = "Number of DMA Receive Channels."]
    #[inline(always)]
    pub const fn set_rxchcnt(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
    }
    #[doc = "Number of DMA Transmit Channels."]
    #[must_use]
    #[inline(always)]
    pub const fn txchcnt(&self) -> u8 {
        let val = (self.0 >> 18usize) & 0x0f;
        val as u8
    }
    #[doc = "Number of DMA Transmit Channels."]
    #[inline(always)]
    pub const fn set_txchcnt(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 18usize)) | (((val as u32) & 0x0f) << 18usize);
    }
    #[doc = "Number of PPS Outputs."]
    #[must_use]
    #[inline(always)]
    pub const fn ppsoutnum(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0x07;
        val as u8
    }
    #[doc = "Number of PPS Outputs."]
    #[inline(always)]
    pub const fn set_ppsoutnum(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 24usize)) | (((val as u32) & 0x07) << 24usize);
    }
    #[doc = "Number of Auxiliary Snapshot Inputs."]
    #[must_use]
    #[inline(always)]
    pub const fn auxsnapnum(&self) -> u8 {
        let val = (self.0 >> 28usize) & 0x07;
        val as u8
    }
    #[doc = "Number of Auxiliary Snapshot Inputs."]
    #[inline(always)]
    pub const fn set_auxsnapnum(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 28usize)) | (((val as u32) & 0x07) << 28usize);
    }
}
impl Default for MacHwFeat2 {
    #[inline(always)]
    fn default() -> MacHwFeat2 {
        MacHwFeat2(0)
    }
}
impl core::fmt::Debug for MacHwFeat2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacHwFeat2")
            .field("rxqcnt", &self.rxqcnt())
            .field("txqcnt", &self.txqcnt())
            .field("rxchcnt", &self.rxchcnt())
            .field("txchcnt", &self.txchcnt())
            .field("ppsoutnum", &self.ppsoutnum())
            .field("auxsnapnum", &self.auxsnapnum())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacHwFeat2 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MacHwFeat2 {{ rxqcnt: {=u8:?}, txqcnt: {=u8:?}, rxchcnt: {=u8:?}, txchcnt: {=u8:?}, ppsoutnum: {=u8:?}, auxsnapnum: {=u8:?} }}" , self . rxqcnt () , self . txqcnt () , self . rxchcnt () , self . txchcnt () , self . ppsoutnum () , self . auxsnapnum ())
    }
}
#[doc = "Interrupt enable register 0x0000."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacIntrEn(pub u32);
impl MacIntrEn {
    #[doc = "PHY Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn phyie(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "PHY Interrupt Enable."]
    #[inline(always)]
    pub const fn set_phyie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "PMT Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn pmtie(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "PMT Interrupt Enable."]
    #[inline(always)]
    pub const fn set_pmtie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "LPI Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn lpiie(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "LPI Interrupt Enable."]
    #[inline(always)]
    pub const fn set_lpiie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Timestamp Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn tsie(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Timestamp Interrupt Enable."]
    #[inline(always)]
    pub const fn set_tsie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Transmit Status Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn txstsie(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit Status Interrupt Enable."]
    #[inline(always)]
    pub const fn set_txstsie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Receive Status Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn rxstsis(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Receive Status Interrupt Enable."]
    #[inline(always)]
    pub const fn set_rxstsis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
}
impl Default for MacIntrEn {
    #[inline(always)]
    fn default() -> MacIntrEn {
        MacIntrEn(0)
    }
}
impl core::fmt::Debug for MacIntrEn {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacIntrEn")
            .field("phyie", &self.phyie())
            .field("pmtie", &self.pmtie())
            .field("lpiie", &self.lpiie())
            .field("tsie", &self.tsie())
            .field("txstsie", &self.txstsie())
            .field("rxstsis", &self.rxstsis())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacIntrEn {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MacIntrEn {{ phyie: {=bool:?}, pmtie: {=bool:?}, lpiie: {=bool:?}, tsie: {=bool:?}, txstsie: {=bool:?}, rxstsis: {=bool:?} }}" , self . phyie () , self . pmtie () , self . lpiie () , self . tsie () , self . txstsie () , self . rxstsis ())
    }
}
#[doc = "Interrupt status register 0x0000."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacIntrStat(pub u32);
impl MacIntrStat {
    #[doc = "PHY Interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn phyis(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "PHY Interrupt."]
    #[inline(always)]
    pub const fn set_phyis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "PMT Interrupt Status."]
    #[must_use]
    #[inline(always)]
    pub const fn pmtis(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "PMT Interrupt Status."]
    #[inline(always)]
    pub const fn set_pmtis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "LPI Interrupt Status."]
    #[must_use]
    #[inline(always)]
    pub const fn lpiis(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "LPI Interrupt Status."]
    #[inline(always)]
    pub const fn set_lpiis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Timestamp interrupt status."]
    #[must_use]
    #[inline(always)]
    pub const fn tsis(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Timestamp interrupt status."]
    #[inline(always)]
    pub const fn set_tsis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Transmit Status Interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn txstsis(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit Status Interrupt."]
    #[inline(always)]
    pub const fn set_txstsis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Receive Status Interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn rxstsis(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Receive Status Interrupt."]
    #[inline(always)]
    pub const fn set_rxstsis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
}
impl Default for MacIntrStat {
    #[inline(always)]
    fn default() -> MacIntrStat {
        MacIntrStat(0)
    }
}
impl core::fmt::Debug for MacIntrStat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacIntrStat")
            .field("phyis", &self.phyis())
            .field("pmtis", &self.pmtis())
            .field("lpiis", &self.lpiis())
            .field("tsis", &self.tsis())
            .field("txstsis", &self.txstsis())
            .field("rxstsis", &self.rxstsis())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacIntrStat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MacIntrStat {{ phyis: {=bool:?}, pmtis: {=bool:?}, lpiis: {=bool:?}, tsis: {=bool:?}, txstsis: {=bool:?}, rxstsis: {=bool:?} }}" , self . phyis () , self . pmtis () , self . lpiis () , self . tsis () , self . txstsis () , self . rxstsis ())
    }
}
#[doc = "LPI Control and Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacLpiCtrlStat(pub u32);
impl MacLpiCtrlStat {
    #[doc = "Transmit LPI Entry When this bit is set, it indicates that the MAC Transmitter has entered the LPI state because of the setting of the LPIEN bit."]
    #[must_use]
    #[inline(always)]
    pub const fn tlpien(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit LPI Entry When this bit is set, it indicates that the MAC Transmitter has entered the LPI state because of the setting of the LPIEN bit."]
    #[inline(always)]
    pub const fn set_tlpien(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Transmit LPI Exit When this bit is set, it indicates that the MAC transmitter exited the LPI state after the application cleared the LPIEN bit and the LPI TW Timer has expired."]
    #[must_use]
    #[inline(always)]
    pub const fn tlpiex(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit LPI Exit When this bit is set, it indicates that the MAC transmitter exited the LPI state after the application cleared the LPIEN bit and the LPI TW Timer has expired."]
    #[inline(always)]
    pub const fn set_tlpiex(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Receive LPI Entry When this bit is set, it indicates that the MAC Receiver has received an LPI pattern and entered the LPI state."]
    #[must_use]
    #[inline(always)]
    pub const fn rlpien(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Receive LPI Entry When this bit is set, it indicates that the MAC Receiver has received an LPI pattern and entered the LPI state."]
    #[inline(always)]
    pub const fn set_rlpien(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Receive LPI Exit When this bit is set, it indicates that the MAC Receiver has stopped receiving the LPI pattern on the MII interface, exited the LPI state, and resumed the normal reception."]
    #[must_use]
    #[inline(always)]
    pub const fn rlpiex(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Receive LPI Exit When this bit is set, it indicates that the MAC Receiver has stopped receiving the LPI pattern on the MII interface, exited the LPI state, and resumed the normal reception."]
    #[inline(always)]
    pub const fn set_rlpiex(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Transmit LPI State When this bit is set, it indicates that the MAC is transmitting the LPI pattern on the MII interface."]
    #[must_use]
    #[inline(always)]
    pub const fn tlpist(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit LPI State When this bit is set, it indicates that the MAC is transmitting the LPI pattern on the MII interface."]
    #[inline(always)]
    pub const fn set_tlpist(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Receive LPI State When this bit is set, it indicates that the MAC is receiving the LPI pattern on the MII interface."]
    #[must_use]
    #[inline(always)]
    pub const fn rlpist(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Receive LPI State When this bit is set, it indicates that the MAC is receiving the LPI pattern on the MII interface."]
    #[inline(always)]
    pub const fn set_rlpist(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "LPI Enable When this bit is set, it instructs the MAC Transmitter to enter the LPI state."]
    #[must_use]
    #[inline(always)]
    pub const fn lpien(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "LPI Enable When this bit is set, it instructs the MAC Transmitter to enter the LPI state."]
    #[inline(always)]
    pub const fn set_lpien(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "PHY Link Status This bit indicates the link status of the PHY."]
    #[must_use]
    #[inline(always)]
    pub const fn pls(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "PHY Link Status This bit indicates the link status of the PHY."]
    #[inline(always)]
    pub const fn set_pls(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "LPI Tx Automate This bit controls the behavior of the MAC when it is entering or coming out of the LPI mode on the Transmit side."]
    #[must_use]
    #[inline(always)]
    pub const fn lpitxa(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "LPI Tx Automate This bit controls the behavior of the MAC when it is entering or coming out of the LPI mode on the Transmit side."]
    #[inline(always)]
    pub const fn set_lpitxa(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "LPI Timer Enable This bit controls the automatic entry of the MAC Transmitter into and exit out of the LPI state."]
    #[must_use]
    #[inline(always)]
    pub const fn lpiate(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "LPI Timer Enable This bit controls the automatic entry of the MAC Transmitter into and exit out of the LPI state."]
    #[inline(always)]
    pub const fn set_lpiate(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "LPI Tx Clock Stop Enable When this bit is set, the MAC asserts LPI Tx Clock Gating Control signal high after it enters Tx LPI mode to indicate that the Tx clock to MAC can be stopped."]
    #[must_use]
    #[inline(always)]
    pub const fn lpitcse(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "LPI Tx Clock Stop Enable When this bit is set, the MAC asserts LPI Tx Clock Gating Control signal high after it enters Tx LPI mode to indicate that the Tx clock to MAC can be stopped."]
    #[inline(always)]
    pub const fn set_lpitcse(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
}
impl Default for MacLpiCtrlStat {
    #[inline(always)]
    fn default() -> MacLpiCtrlStat {
        MacLpiCtrlStat(0)
    }
}
impl core::fmt::Debug for MacLpiCtrlStat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacLpiCtrlStat")
            .field("tlpien", &self.tlpien())
            .field("tlpiex", &self.tlpiex())
            .field("rlpien", &self.rlpien())
            .field("rlpiex", &self.rlpiex())
            .field("tlpist", &self.tlpist())
            .field("rlpist", &self.rlpist())
            .field("lpien", &self.lpien())
            .field("pls", &self.pls())
            .field("lpitxa", &self.lpitxa())
            .field("lpiate", &self.lpiate())
            .field("lpitcse", &self.lpitcse())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacLpiCtrlStat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MacLpiCtrlStat {{ tlpien: {=bool:?}, tlpiex: {=bool:?}, rlpien: {=bool:?}, rlpiex: {=bool:?}, tlpist: {=bool:?}, rlpist: {=bool:?}, lpien: {=bool:?}, pls: {=bool:?}, lpitxa: {=bool:?}, lpiate: {=bool:?}, lpitcse: {=bool:?} }}" , self . tlpien () , self . tlpiex () , self . rlpien () , self . rlpiex () , self . tlpist () , self . rlpist () , self . lpien () , self . pls () , self . lpitxa () , self . lpiate () , self . lpitcse ())
    }
}
#[doc = "LPI entry Timer register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacLpiEntrTimr(pub u32);
impl MacLpiEntrTimr {
    #[doc = "LPI Entry Timer This field specifies the time in microseconds the MAC will wait to enter LPI mode, after it has transmitted all the frames."]
    #[must_use]
    #[inline(always)]
    pub const fn lpiet(&self) -> u32 {
        let val = (self.0 >> 3usize) & 0x0001_ffff;
        val as u32
    }
    #[doc = "LPI Entry Timer This field specifies the time in microseconds the MAC will wait to enter LPI mode, after it has transmitted all the frames."]
    #[inline(always)]
    pub const fn set_lpiet(&mut self, val: u32) {
        self.0 = (self.0 & !(0x0001_ffff << 3usize)) | (((val as u32) & 0x0001_ffff) << 3usize);
    }
}
impl Default for MacLpiEntrTimr {
    #[inline(always)]
    fn default() -> MacLpiEntrTimr {
        MacLpiEntrTimr(0)
    }
}
impl core::fmt::Debug for MacLpiEntrTimr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacLpiEntrTimr")
            .field("lpiet", &self.lpiet())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacLpiEntrTimr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MacLpiEntrTimr {{ lpiet: {=u32:?} }}", self.lpiet())
    }
}
#[doc = "LPI Timers Control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacLpiTimerCtrl(pub u32);
impl MacLpiTimerCtrl {
    #[doc = "LPI TW Timer This field specifies the minimum time (in microseconds) for which the MAC waits after it stops transmitting the LPI pattern to the PHY and before it resumes the normal transmission."]
    #[must_use]
    #[inline(always)]
    pub const fn twt(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "LPI TW Timer This field specifies the minimum time (in microseconds) for which the MAC waits after it stops transmitting the LPI pattern to the PHY and before it resumes the normal transmission."]
    #[inline(always)]
    pub const fn set_twt(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "LPI LS Timer This field specifies the minimum time (in milliseconds) for which the link status from the PHY should be up (OKAY) before the LPI pattern can be transmitted to the PHY."]
    #[must_use]
    #[inline(always)]
    pub const fn lst(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0x03ff;
        val as u16
    }
    #[doc = "LPI LS Timer This field specifies the minimum time (in milliseconds) for which the link status from the PHY should be up (OKAY) before the LPI pattern can be transmitted to the PHY."]
    #[inline(always)]
    pub const fn set_lst(&mut self, val: u16) {
        self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
    }
}
impl Default for MacLpiTimerCtrl {
    #[inline(always)]
    fn default() -> MacLpiTimerCtrl {
        MacLpiTimerCtrl(0)
    }
}
impl core::fmt::Debug for MacLpiTimerCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacLpiTimerCtrl")
            .field("twt", &self.twt())
            .field("lst", &self.lst())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacLpiTimerCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MacLpiTimerCtrl {{ twt: {=u16:?}, lst: {=u16:?} }}",
            self.twt(),
            self.lst()
        )
    }
}
#[doc = "MIDO address Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacMdioAddr(pub u32);
impl MacMdioAddr {
    #[doc = "MII busy."]
    #[must_use]
    #[inline(always)]
    pub const fn mb(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "MII busy."]
    #[inline(always)]
    pub const fn set_mb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "MII Operation Command."]
    #[must_use]
    #[inline(always)]
    pub const fn moc(&self) -> u8 {
        let val = (self.0 >> 2usize) & 0x03;
        val as u8
    }
    #[doc = "MII Operation Command."]
    #[inline(always)]
    pub const fn set_moc(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val as u32) & 0x03) << 2usize);
    }
    #[doc = "CSR Clock Range."]
    #[must_use]
    #[inline(always)]
    pub const fn cr(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x0f;
        val as u8
    }
    #[doc = "CSR Clock Range."]
    #[inline(always)]
    pub const fn set_cr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
    }
    #[doc = "Number of Training Clocks This field controls the number of trailing clock cycles generated on MDC after the end of transmission of MDIO frame."]
    #[must_use]
    #[inline(always)]
    pub const fn ntc(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x07;
        val as u8
    }
    #[doc = "Number of Training Clocks This field controls the number of trailing clock cycles generated on MDC after the end of transmission of MDIO frame."]
    #[inline(always)]
    pub const fn set_ntc(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
    }
    #[doc = "Register/Device Address These bits select the PHY register in selected PHY device."]
    #[must_use]
    #[inline(always)]
    pub const fn rda(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x1f;
        val as u8
    }
    #[doc = "Register/Device Address These bits select the PHY register in selected PHY device."]
    #[inline(always)]
    pub const fn set_rda(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 16usize)) | (((val as u32) & 0x1f) << 16usize);
    }
    #[doc = "Physical Layer Address This field indicates which PHY devices (out of 32 devices) the MAC is accessing."]
    #[must_use]
    #[inline(always)]
    pub const fn pa(&self) -> u8 {
        let val = (self.0 >> 21usize) & 0x1f;
        val as u8
    }
    #[doc = "Physical Layer Address This field indicates which PHY devices (out of 32 devices) the MAC is accessing."]
    #[inline(always)]
    pub const fn set_pa(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 21usize)) | (((val as u32) & 0x1f) << 21usize);
    }
    #[doc = "Back to Back transactions When this bit is set and the NTC has value greater than 0, then the MAC will inform the completion of a read or write command at the end of frame transfer (before the trailing clocks are transmitted)."]
    #[must_use]
    #[inline(always)]
    pub const fn btb(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Back to Back transactions When this bit is set and the NTC has value greater than 0, then the MAC will inform the completion of a read or write command at the end of frame transfer (before the trailing clocks are transmitted)."]
    #[inline(always)]
    pub const fn set_btb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Preamble Suppression Enable When this bit is set, the SMA will suppress the 32-bit preamble and transmit MDIO frames with only 1 preamble bit."]
    #[must_use]
    #[inline(always)]
    pub const fn pse(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Preamble Suppression Enable When this bit is set, the SMA will suppress the 32-bit preamble and transmit MDIO frames with only 1 preamble bit."]
    #[inline(always)]
    pub const fn set_pse(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
}
impl Default for MacMdioAddr {
    #[inline(always)]
    fn default() -> MacMdioAddr {
        MacMdioAddr(0)
    }
}
impl core::fmt::Debug for MacMdioAddr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacMdioAddr")
            .field("mb", &self.mb())
            .field("moc", &self.moc())
            .field("cr", &self.cr())
            .field("ntc", &self.ntc())
            .field("rda", &self.rda())
            .field("pa", &self.pa())
            .field("btb", &self.btb())
            .field("pse", &self.pse())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacMdioAddr {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MacMdioAddr {{ mb: {=bool:?}, moc: {=u8:?}, cr: {=u8:?}, ntc: {=u8:?}, rda: {=u8:?}, pa: {=u8:?}, btb: {=bool:?}, pse: {=bool:?} }}" , self . mb () , self . moc () , self . cr () , self . ntc () , self . rda () , self . pa () , self . btb () , self . pse ())
    }
}
#[doc = "MDIO Data register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacMdioData(pub u32);
impl MacMdioData {
    #[doc = "MII Data This field contains the 16-bit data value read from the PHY after a Management Read operation or the 16-bit data value to be written to the PHY before a Management Write operation."]
    #[must_use]
    #[inline(always)]
    pub const fn md(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "MII Data This field contains the 16-bit data value read from the PHY after a Management Read operation or the 16-bit data value to be written to the PHY before a Management Write operation."]
    #[inline(always)]
    pub const fn set_md(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for MacMdioData {
    #[inline(always)]
    fn default() -> MacMdioData {
        MacMdioData(0)
    }
}
impl core::fmt::Debug for MacMdioData {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacMdioData")
            .field("md", &self.md())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacMdioData {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MacMdioData {{ md: {=u16:?} }}", self.md())
    }
}
#[doc = "no description available."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacPmtCrtlStat(pub u32);
impl MacPmtCrtlStat {
    #[doc = "Transmit LPI Entry When this bit is set, it indicates that the MAC Transmitter has entered the LPI state because of the setting of the LPIEN bit."]
    #[must_use]
    #[inline(always)]
    pub const fn pwrdwn(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit LPI Entry When this bit is set, it indicates that the MAC Transmitter has entered the LPI state because of the setting of the LPIEN bit."]
    #[inline(always)]
    pub const fn set_pwrdwn(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Magic Packet Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn mgkpkten(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Magic Packet Enable."]
    #[inline(always)]
    pub const fn set_mgkpkten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Remote Wake-Up Packet Enable When this bit is set, a power management event is generated when the MAC receives a remote wake-up packet."]
    #[must_use]
    #[inline(always)]
    pub const fn rwkpkten(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Remote Wake-Up Packet Enable When this bit is set, a power management event is generated when the MAC receives a remote wake-up packet."]
    #[inline(always)]
    pub const fn set_rwkpkten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Magic Packet Received."]
    #[must_use]
    #[inline(always)]
    pub const fn mgkprcvd(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Magic Packet Received."]
    #[inline(always)]
    pub const fn set_mgkprcvd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Remote Wake-Up Packet Received."]
    #[must_use]
    #[inline(always)]
    pub const fn rwkprcvd(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Remote Wake-Up Packet Received."]
    #[inline(always)]
    pub const fn set_rwkprcvd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Global Unicast When this bit set, any unicast packet filtered by the MAC (DAF) address recognition is detected as a remote wake-up packet."]
    #[must_use]
    #[inline(always)]
    pub const fn glblucast(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Global Unicast When this bit set, any unicast packet filtered by the MAC (DAF) address recognition is detected as a remote wake-up packet."]
    #[inline(always)]
    pub const fn set_glblucast(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Remote Wake-up Packet Forwarding Enable When this bit is set along with RWKPKTEN, the MAC receiver drops all received frames until it receives the expected wake-up frame."]
    #[must_use]
    #[inline(always)]
    pub const fn rwkpfe(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Remote Wake-up Packet Forwarding Enable When this bit is set along with RWKPKTEN, the MAC receiver drops all received frames until it receives the expected wake-up frame."]
    #[inline(always)]
    pub const fn set_rwkpfe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Remote Wake-up FIFO Pointer This field gives the current value (0 to 7) of the Remote Wake-up Packet Filter register pointer."]
    #[must_use]
    #[inline(always)]
    pub const fn rwkptr(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0x1f;
        val as u8
    }
    #[doc = "Remote Wake-up FIFO Pointer This field gives the current value (0 to 7) of the Remote Wake-up Packet Filter register pointer."]
    #[inline(always)]
    pub const fn set_rwkptr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 24usize)) | (((val as u32) & 0x1f) << 24usize);
    }
    #[doc = "Remote Wake-Up Packet Filter Register Pointer Reset When this bit is set, the remote wake-up packet filter register pointer is reset to 3'b000."]
    #[must_use]
    #[inline(always)]
    pub const fn rwkfiltrst(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Remote Wake-Up Packet Filter Register Pointer Reset When this bit is set, the remote wake-up packet filter register pointer is reset to 3'b000."]
    #[inline(always)]
    pub const fn set_rwkfiltrst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for MacPmtCrtlStat {
    #[inline(always)]
    fn default() -> MacPmtCrtlStat {
        MacPmtCrtlStat(0)
    }
}
impl core::fmt::Debug for MacPmtCrtlStat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacPmtCrtlStat")
            .field("pwrdwn", &self.pwrdwn())
            .field("mgkpkten", &self.mgkpkten())
            .field("rwkpkten", &self.rwkpkten())
            .field("mgkprcvd", &self.mgkprcvd())
            .field("rwkprcvd", &self.rwkprcvd())
            .field("glblucast", &self.glblucast())
            .field("rwkpfe", &self.rwkpfe())
            .field("rwkptr", &self.rwkptr())
            .field("rwkfiltrst", &self.rwkfiltrst())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacPmtCrtlStat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MacPmtCrtlStat {{ pwrdwn: {=bool:?}, mgkpkten: {=bool:?}, rwkpkten: {=bool:?}, mgkprcvd: {=bool:?}, rwkprcvd: {=bool:?}, glblucast: {=bool:?}, rwkpfe: {=bool:?}, rwkptr: {=u8:?}, rwkfiltrst: {=bool:?} }}" , self . pwrdwn () , self . mgkpkten () , self . rwkpkten () , self . mgkprcvd () , self . rwkprcvd () , self . glblucast () , self . rwkpfe () , self . rwkptr () , self . rwkfiltrst ())
    }
}
#[doc = "Receive flow control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacRxFlowCtrl(pub u32);
impl MacRxFlowCtrl {
    #[doc = "Receive Flow Control Enable When this bit is set and the MAC is operating in full-duplex mode, the MAC decodes the received Pause packet and disables its transmitter for a specified (Pause) time."]
    #[must_use]
    #[inline(always)]
    pub const fn rfe(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Receive Flow Control Enable When this bit is set and the MAC is operating in full-duplex mode, the MAC decodes the received Pause packet and disables its transmitter for a specified (Pause) time."]
    #[inline(always)]
    pub const fn set_rfe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Unicast Pause Packet Detect A pause packet is processed when it has the unique multicast address specified in the IEEE 802."]
    #[must_use]
    #[inline(always)]
    pub const fn up(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Unicast Pause Packet Detect A pause packet is processed when it has the unique multicast address specified in the IEEE 802."]
    #[inline(always)]
    pub const fn set_up(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
}
impl Default for MacRxFlowCtrl {
    #[inline(always)]
    fn default() -> MacRxFlowCtrl {
        MacRxFlowCtrl(0)
    }
}
impl core::fmt::Debug for MacRxFlowCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacRxFlowCtrl")
            .field("rfe", &self.rfe())
            .field("up", &self.up())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacRxFlowCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MacRxFlowCtrl {{ rfe: {=bool:?}, up: {=bool:?} }}",
            self.rfe(),
            self.up()
        )
    }
}
#[doc = "Receive Queue Control 0 register 0x0000."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacRxqCtrl0(pub u32);
impl MacRxqCtrl0 {
    #[doc = "Receive Queue 0 Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn rxq0en(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x03;
        val as u8
    }
    #[doc = "Receive Queue 0 Enable."]
    #[inline(always)]
    pub const fn set_rxq0en(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
    }
    #[doc = "Receive Queue 1 Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn rxq1en(&self) -> u8 {
        let val = (self.0 >> 2usize) & 0x03;
        val as u8
    }
    #[doc = "Receive Queue 1 Enable."]
    #[inline(always)]
    pub const fn set_rxq1en(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val as u32) & 0x03) << 2usize);
    }
}
impl Default for MacRxqCtrl0 {
    #[inline(always)]
    fn default() -> MacRxqCtrl0 {
        MacRxqCtrl0(0)
    }
}
impl core::fmt::Debug for MacRxqCtrl0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacRxqCtrl0")
            .field("rxq0en", &self.rxq0en())
            .field("rxq1en", &self.rxq1en())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacRxqCtrl0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MacRxqCtrl0 {{ rxq0en: {=u8:?}, rxq1en: {=u8:?} }}",
            self.rxq0en(),
            self.rxq1en()
        )
    }
}
#[doc = "Receive Queue Control 0 register 0x0000."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacRxqCtrl1(pub u32);
impl MacRxqCtrl1 {
    #[doc = "AV Untagged Control Packets Queue."]
    #[must_use]
    #[inline(always)]
    pub const fn avcpq(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x07;
        val as u8
    }
    #[doc = "AV Untagged Control Packets Queue."]
    #[inline(always)]
    pub const fn set_avcpq(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
    }
    #[doc = "AV PTP Packets Queue."]
    #[must_use]
    #[inline(always)]
    pub const fn avptpq(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x07;
        val as u8
    }
    #[doc = "AV PTP Packets Queue."]
    #[inline(always)]
    pub const fn set_avptpq(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 4usize)) | (((val as u32) & 0x07) << 4usize);
    }
    #[doc = "Untagged Packet Queue."]
    #[must_use]
    #[inline(always)]
    pub const fn upq(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0x07;
        val as u8
    }
    #[doc = "Untagged Packet Queue."]
    #[inline(always)]
    pub const fn set_upq(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 12usize)) | (((val as u32) & 0x07) << 12usize);
    }
    #[doc = "Multicast and Broadcast Queue."]
    #[must_use]
    #[inline(always)]
    pub const fn mcbcq(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x07;
        val as u8
    }
    #[doc = "Multicast and Broadcast Queue."]
    #[inline(always)]
    pub const fn set_mcbcq(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 16usize)) | (((val as u32) & 0x07) << 16usize);
    }
    #[doc = "Multicast and Broadcast Queue Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn mcbcqen(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Multicast and Broadcast Queue Enable."]
    #[inline(always)]
    pub const fn set_mcbcqen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
}
impl Default for MacRxqCtrl1 {
    #[inline(always)]
    fn default() -> MacRxqCtrl1 {
        MacRxqCtrl1(0)
    }
}
impl core::fmt::Debug for MacRxqCtrl1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacRxqCtrl1")
            .field("avcpq", &self.avcpq())
            .field("avptpq", &self.avptpq())
            .field("upq", &self.upq())
            .field("mcbcq", &self.mcbcq())
            .field("mcbcqen", &self.mcbcqen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacRxqCtrl1 {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MacRxqCtrl1 {{ avcpq: {=u8:?}, avptpq: {=u8:?}, upq: {=u8:?}, mcbcq: {=u8:?}, mcbcqen: {=bool:?} }}" , self . avcpq () , self . avptpq () , self . upq () , self . mcbcq () , self . mcbcqen ())
    }
}
#[doc = "Receive Queue Control 0 register 0x0000."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacRxqCtrl2(pub u32);
impl MacRxqCtrl2 {
    #[doc = "Priorities Selected in the Receive Queue 0."]
    #[must_use]
    #[inline(always)]
    pub const fn psrq0(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Priorities Selected in the Receive Queue 0."]
    #[inline(always)]
    pub const fn set_psrq0(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Priorities Selected in the Receive Queue 1."]
    #[must_use]
    #[inline(always)]
    pub const fn psrq1(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0xff;
        val as u8
    }
    #[doc = "Priorities Selected in the Receive Queue 1."]
    #[inline(always)]
    pub const fn set_psrq1(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
    }
    #[doc = "Priorities Selected in the Receive Queue 2."]
    #[must_use]
    #[inline(always)]
    pub const fn psrq2(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0xff;
        val as u8
    }
    #[doc = "Priorities Selected in the Receive Queue 2."]
    #[inline(always)]
    pub const fn set_psrq2(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
    }
    #[doc = "Priorities Selected in the Receive Queue 3."]
    #[must_use]
    #[inline(always)]
    pub const fn psrq3(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0xff;
        val as u8
    }
    #[doc = "Priorities Selected in the Receive Queue 3."]
    #[inline(always)]
    pub const fn set_psrq3(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
    }
}
impl Default for MacRxqCtrl2 {
    #[inline(always)]
    fn default() -> MacRxqCtrl2 {
        MacRxqCtrl2(0)
    }
}
impl core::fmt::Debug for MacRxqCtrl2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacRxqCtrl2")
            .field("psrq0", &self.psrq0())
            .field("psrq1", &self.psrq1())
            .field("psrq2", &self.psrq2())
            .field("psrq3", &self.psrq3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacRxqCtrl2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MacRxqCtrl2 {{ psrq0: {=u8:?}, psrq1: {=u8:?}, psrq2: {=u8:?}, psrq3: {=u8:?} }}",
            self.psrq0(),
            self.psrq1(),
            self.psrq2(),
            self.psrq3()
        )
    }
}
#[doc = "Receive Transmit Status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacRxtxStat(pub u32);
impl MacRxtxStat {
    #[doc = "PHY Interrupt Enable When this bit is set, it enables the assertion of the interrupt signal because of the setting of PHYIS bit in MAC Interrupt Status register Table 731."]
    #[must_use]
    #[inline(always)]
    pub const fn tjt(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "PHY Interrupt Enable When this bit is set, it enables the assertion of the interrupt signal because of the setting of PHYIS bit in MAC Interrupt Status register Table 731."]
    #[inline(always)]
    pub const fn set_tjt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "No Carrier When the DTXSTS bit is set in the MTL Operation Mode register Table 758, this bit indicates that the carrier signal from the PHY is not present at the end of preamble transmission."]
    #[must_use]
    #[inline(always)]
    pub const fn ncarr(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "No Carrier When the DTXSTS bit is set in the MTL Operation Mode register Table 758, this bit indicates that the carrier signal from the PHY is not present at the end of preamble transmission."]
    #[inline(always)]
    pub const fn set_ncarr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Loss of Carrier When the DTXSTS bit is set in the MTL Operation Mode register Table 758, this bit indicates that the loss of carrier occurred during packet transmission, that is, the PHY Carrier signal was inactive for one or more transmission clock periods during packet transmission."]
    #[must_use]
    #[inline(always)]
    pub const fn lcarr(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Loss of Carrier When the DTXSTS bit is set in the MTL Operation Mode register Table 758, this bit indicates that the loss of carrier occurred during packet transmission, that is, the PHY Carrier signal was inactive for one or more transmission clock periods during packet transmission."]
    #[inline(always)]
    pub const fn set_lcarr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Excessive Deferral When the DTXSTS bit is set in the MTL Operation Mode register Table 758 and the DC bit is set in the MAC Configuration register Table 758, this bit indicates that the transmission ended because of excessive deferral of over 24,288 bit times (155,680 when Jumbo packet is enabled)."]
    #[must_use]
    #[inline(always)]
    pub const fn exdef(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Excessive Deferral When the DTXSTS bit is set in the MTL Operation Mode register Table 758 and the DC bit is set in the MAC Configuration register Table 758, this bit indicates that the transmission ended because of excessive deferral of over 24,288 bit times (155,680 when Jumbo packet is enabled)."]
    #[inline(always)]
    pub const fn set_exdef(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Late Collision When the DTXSTS bit is set in the MTL Operation Mode register Table 758, this bit indicates that the packet transmission aborted because a collision occurred after the collision window (64 bytes including Preamble in MII mode)."]
    #[must_use]
    #[inline(always)]
    pub const fn lcol(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Late Collision When the DTXSTS bit is set in the MTL Operation Mode register Table 758, this bit indicates that the packet transmission aborted because a collision occurred after the collision window (64 bytes including Preamble in MII mode)."]
    #[inline(always)]
    pub const fn set_lcol(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Excessive Collisions When the DTXSTS bit is set in the MTL Operation Mode register Table 758, this bit indicates that the transmission aborted after 16 successive collisions while attempting to transmit the current packet."]
    #[must_use]
    #[inline(always)]
    pub const fn excol(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Excessive Collisions When the DTXSTS bit is set in the MTL Operation Mode register Table 758, this bit indicates that the transmission aborted after 16 successive collisions while attempting to transmit the current packet."]
    #[inline(always)]
    pub const fn set_excol(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Receive Watchdog Timeout This bit is set when a packet with length greater than 2,048 bytes is received (10,240 bytes when Jumbo Packet mode is enabled) and the WD bit is reset in the MAC Configuration register Table 722."]
    #[must_use]
    #[inline(always)]
    pub const fn rwt(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Receive Watchdog Timeout This bit is set when a packet with length greater than 2,048 bytes is received (10,240 bytes when Jumbo Packet mode is enabled) and the WD bit is reset in the MAC Configuration register Table 722."]
    #[inline(always)]
    pub const fn set_rwt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
}
impl Default for MacRxtxStat {
    #[inline(always)]
    fn default() -> MacRxtxStat {
        MacRxtxStat(0)
    }
}
impl core::fmt::Debug for MacRxtxStat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacRxtxStat")
            .field("tjt", &self.tjt())
            .field("ncarr", &self.ncarr())
            .field("lcarr", &self.lcarr())
            .field("exdef", &self.exdef())
            .field("lcol", &self.lcol())
            .field("excol", &self.excol())
            .field("rwt", &self.rwt())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacRxtxStat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MacRxtxStat {{ tjt: {=bool:?}, ncarr: {=bool:?}, lcarr: {=bool:?}, exdef: {=bool:?}, lcol: {=bool:?}, excol: {=bool:?}, rwt: {=bool:?} }}" , self . tjt () , self . ncarr () , self . lcarr () , self . exdef () , self . lcol () , self . excol () , self . rwt ())
    }
}
#[doc = "Sub-second increment register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacSubScndIncr(pub u32);
impl MacSubScndIncr {
    #[doc = "Sub-second increment value."]
    #[must_use]
    #[inline(always)]
    pub const fn ssinc(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0xff;
        val as u8
    }
    #[doc = "Sub-second increment value."]
    #[inline(always)]
    pub const fn set_ssinc(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
    }
}
impl Default for MacSubScndIncr {
    #[inline(always)]
    fn default() -> MacSubScndIncr {
        MacSubScndIncr(0)
    }
}
impl core::fmt::Debug for MacSubScndIncr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacSubScndIncr")
            .field("ssinc", &self.ssinc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacSubScndIncr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MacSubScndIncr {{ ssinc: {=u8:?} }}", self.ssinc())
    }
}
#[doc = "no description available."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacSysTimeHwordScnd(pub u32);
impl MacSysTimeHwordScnd {
    #[doc = "Time stamp higher word Contains the most significant 16-bits of the Time stamp seconds value."]
    #[must_use]
    #[inline(always)]
    pub const fn tshwr(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Time stamp higher word Contains the most significant 16-bits of the Time stamp seconds value."]
    #[inline(always)]
    pub const fn set_tshwr(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for MacSysTimeHwordScnd {
    #[inline(always)]
    fn default() -> MacSysTimeHwordScnd {
        MacSysTimeHwordScnd(0)
    }
}
impl core::fmt::Debug for MacSysTimeHwordScnd {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacSysTimeHwordScnd")
            .field("tshwr", &self.tshwr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacSysTimeHwordScnd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MacSysTimeHwordScnd {{ tshwr: {=u16:?} }}", self.tshwr())
    }
}
#[doc = "System time nanoseconds register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacSysTimeNscnd(pub u32);
impl MacSysTimeNscnd {
    #[doc = "Time stamp sub seconds The value in this field has the sub second representation of time, with an accuracy of 0."]
    #[must_use]
    #[inline(always)]
    pub const fn tsss(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x7fff_ffff;
        val as u32
    }
    #[doc = "Time stamp sub seconds The value in this field has the sub second representation of time, with an accuracy of 0."]
    #[inline(always)]
    pub const fn set_tsss(&mut self, val: u32) {
        self.0 = (self.0 & !(0x7fff_ffff << 0usize)) | (((val as u32) & 0x7fff_ffff) << 0usize);
    }
}
impl Default for MacSysTimeNscnd {
    #[inline(always)]
    fn default() -> MacSysTimeNscnd {
        MacSysTimeNscnd(0)
    }
}
impl core::fmt::Debug for MacSysTimeNscnd {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacSysTimeNscnd")
            .field("tsss", &self.tsss())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacSysTimeNscnd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MacSysTimeNscnd {{ tsss: {=u32:?} }}", self.tsss())
    }
}
#[doc = "no description available."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacSysTimeNscndUpd(pub u32);
impl MacSysTimeNscndUpd {
    #[doc = "Time stamp sub seconds The value in this field has the sub second representation of time, with an accuracy of 0."]
    #[must_use]
    #[inline(always)]
    pub const fn tsss(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x7fff_ffff;
        val as u32
    }
    #[doc = "Time stamp sub seconds The value in this field has the sub second representation of time, with an accuracy of 0."]
    #[inline(always)]
    pub const fn set_tsss(&mut self, val: u32) {
        self.0 = (self.0 & !(0x7fff_ffff << 0usize)) | (((val as u32) & 0x7fff_ffff) << 0usize);
    }
    #[doc = "Add or subtract time When this bit is set, the time value is subtracted with the contents of the update register."]
    #[must_use]
    #[inline(always)]
    pub const fn addsub(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Add or subtract time When this bit is set, the time value is subtracted with the contents of the update register."]
    #[inline(always)]
    pub const fn set_addsub(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for MacSysTimeNscndUpd {
    #[inline(always)]
    fn default() -> MacSysTimeNscndUpd {
        MacSysTimeNscndUpd(0)
    }
}
impl core::fmt::Debug for MacSysTimeNscndUpd {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacSysTimeNscndUpd")
            .field("tsss", &self.tsss())
            .field("addsub", &self.addsub())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacSysTimeNscndUpd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MacSysTimeNscndUpd {{ tsss: {=u32:?}, addsub: {=bool:?} }}",
            self.tsss(),
            self.addsub()
        )
    }
}
#[doc = "Time stamp status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacSysTimestmpStat(pub u32);
impl MacSysTimestmpStat {
    #[doc = "Time stamp seconds overflow When set, indicates that the seconds value of the Time stamp has overflowed beyond 0xFFFF_FFFF."]
    #[must_use]
    #[inline(always)]
    pub const fn tssovf(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Time stamp seconds overflow When set, indicates that the seconds value of the Time stamp has overflowed beyond 0xFFFF_FFFF."]
    #[inline(always)]
    pub const fn set_tssovf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
}
impl Default for MacSysTimestmpStat {
    #[inline(always)]
    fn default() -> MacSysTimestmpStat {
        MacSysTimestmpStat(0)
    }
}
impl core::fmt::Debug for MacSysTimestmpStat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacSysTimestmpStat")
            .field("tssovf", &self.tssovf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacSysTimestmpStat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MacSysTimestmpStat {{ tssovf: {=bool:?} }}",
            self.tssovf()
        )
    }
}
#[doc = "Time stamp control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacTimestampCtrl(pub u32);
impl MacTimestampCtrl {
    #[doc = "Enable Timestamp When this bit is set, the timestamp is added for Transmit and Receive packets."]
    #[must_use]
    #[inline(always)]
    pub const fn tsena(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Timestamp When this bit is set, the timestamp is added for Transmit and Receive packets."]
    #[inline(always)]
    pub const fn set_tsena(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Fine or Coarse Timestamp Update When this bit is set, the Fine method is used to update system timestamp."]
    #[must_use]
    #[inline(always)]
    pub const fn tscfupdt(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Fine or Coarse Timestamp Update When this bit is set, the Fine method is used to update system timestamp."]
    #[inline(always)]
    pub const fn set_tscfupdt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Initialize Timestamp When this bit is set, the system time is initialized (overwritten) with the value specified in the MAC Register 80 (System Time Seconds Update."]
    #[must_use]
    #[inline(always)]
    pub const fn tsinit(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Initialize Timestamp When this bit is set, the system time is initialized (overwritten) with the value specified in the MAC Register 80 (System Time Seconds Update."]
    #[inline(always)]
    pub const fn set_tsinit(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Update Timestamp When this bit is set, the system time is updated (added or subtracted) with the value specified in MAC System Time Seconds Update Table 753 and MAC System Time Nanoseconds Update Table 754."]
    #[must_use]
    #[inline(always)]
    pub const fn tsupdt(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Update Timestamp When this bit is set, the system time is updated (added or subtracted) with the value specified in MAC System Time Seconds Update Table 753 and MAC System Time Nanoseconds Update Table 754."]
    #[inline(always)]
    pub const fn set_tsupdt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Enable Timestamp Interrupt Trigger When this bit is set, the timestamp interrupt is generated when the System Time becomes greater than the value written in the Target Time register."]
    #[must_use]
    #[inline(always)]
    pub const fn tstrig(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Timestamp Interrupt Trigger When this bit is set, the timestamp interrupt is generated when the System Time becomes greater than the value written in the Target Time register."]
    #[inline(always)]
    pub const fn set_tstrig(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Update Addend Register When this bit is set, the content of the Timestamp Addend register is updated in the PTP block for fine correction."]
    #[must_use]
    #[inline(always)]
    pub const fn taddreg(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Update Addend Register When this bit is set, the content of the Timestamp Addend register is updated in the PTP block for fine correction."]
    #[inline(always)]
    pub const fn set_taddreg(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Enable Timestamp for All Packets When this bit is set, the timestamp snapshot is enabled for all packets received by the MAC."]
    #[must_use]
    #[inline(always)]
    pub const fn tsenall(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Timestamp for All Packets When this bit is set, the timestamp snapshot is enabled for all packets received by the MAC."]
    #[inline(always)]
    pub const fn set_tsenall(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Timestamp Digital or Binary Rollover Control When this bit is set, the Timestamp Low register rolls over after 0x3B9AC9FF value (that is, 1 nanosecond accuracy) and increments the timestamp (High) seconds."]
    #[must_use]
    #[inline(always)]
    pub const fn tsctrlssr(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Timestamp Digital or Binary Rollover Control When this bit is set, the Timestamp Low register rolls over after 0x3B9AC9FF value (that is, 1 nanosecond accuracy) and increments the timestamp (High) seconds."]
    #[inline(always)]
    pub const fn set_tsctrlssr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Enable PTP Packet Processing for Version 2 Format When this bit is set, the IEEE 1588 version 2 format is used to process the PTP packets."]
    #[must_use]
    #[inline(always)]
    pub const fn tsver2ena(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Enable PTP Packet Processing for Version 2 Format When this bit is set, the IEEE 1588 version 2 format is used to process the PTP packets."]
    #[inline(always)]
    pub const fn set_tsver2ena(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Enable Processing of PTP over Ethernet Packets When this bit is set, the MAC receiver processes the PTP packets encapsulated directly in the Ethernet packets."]
    #[must_use]
    #[inline(always)]
    pub const fn tsipena(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Processing of PTP over Ethernet Packets When this bit is set, the MAC receiver processes the PTP packets encapsulated directly in the Ethernet packets."]
    #[inline(always)]
    pub const fn set_tsipena(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Enable Processing of PTP Packets Sent over 1Pv6-UDP When this bit is set, the MAC receiver processes the PTP packets encapsulated in IPv6-UDP packets."]
    #[must_use]
    #[inline(always)]
    pub const fn tsipv6ena(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Processing of PTP Packets Sent over 1Pv6-UDP When this bit is set, the MAC receiver processes the PTP packets encapsulated in IPv6-UDP packets."]
    #[inline(always)]
    pub const fn set_tsipv6ena(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Enable Processing of PTP Packets Sent over IPv4-UDP When this bit is set, the MAC receiver processes the PTP packets encapsulated in IPv4-UDP packets."]
    #[must_use]
    #[inline(always)]
    pub const fn tsipv4ena(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Processing of PTP Packets Sent over IPv4-UDP When this bit is set, the MAC receiver processes the PTP packets encapsulated in IPv4-UDP packets."]
    #[inline(always)]
    pub const fn set_tsipv4ena(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Enable Timestamp Snapshot for Event Messages When this bit is set, the timestamp snapshot is taken only for event messages (SYNC, Delay_Req, Pdelay_Req, or Pdelay_Resp)."]
    #[must_use]
    #[inline(always)]
    pub const fn tsevtena(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Timestamp Snapshot for Event Messages When this bit is set, the timestamp snapshot is taken only for event messages (SYNC, Delay_Req, Pdelay_Req, or Pdelay_Resp)."]
    #[inline(always)]
    pub const fn set_tsevtena(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Enable Snapshot for Messages Relevant to Master When this bit is set, the snapshot is taken only for the messages that are relevant to the master node."]
    #[must_use]
    #[inline(always)]
    pub const fn tsmstrena(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Snapshot for Messages Relevant to Master When this bit is set, the snapshot is taken only for the messages that are relevant to the master node."]
    #[inline(always)]
    pub const fn set_tsmstrena(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Select PTP packets for Taking Snapshots These bits, along with Bits 15 and 14, decide the set of PTP packet types for which snapshot needs to be taken."]
    #[must_use]
    #[inline(always)]
    pub const fn snaptypsel(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x03;
        val as u8
    }
    #[doc = "Select PTP packets for Taking Snapshots These bits, along with Bits 15 and 14, decide the set of PTP packet types for which snapshot needs to be taken."]
    #[inline(always)]
    pub const fn set_snaptypsel(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 16usize)) | (((val as u32) & 0x03) << 16usize);
    }
    #[doc = "Enable MAC Address for PTP Packet Filtering When this bit is set, the DA MAC address (that matches any MAC Address register) is used to filter the PTP packets when PTP is directly sent over Ethernet."]
    #[must_use]
    #[inline(always)]
    pub const fn tsenmacaddr(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Enable MAC Address for PTP Packet Filtering When this bit is set, the DA MAC address (that matches any MAC Address register) is used to filter the PTP packets when PTP is directly sent over Ethernet."]
    #[inline(always)]
    pub const fn set_tsenmacaddr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Transmit Timestamp Status Mode When this bit is set, the MAC overwrites the earlier transmit timestamp status even if it is not read by the software."]
    #[must_use]
    #[inline(always)]
    pub const fn txttsstsm(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit Timestamp Status Mode When this bit is set, the MAC overwrites the earlier transmit timestamp status even if it is not read by the software."]
    #[inline(always)]
    pub const fn set_txttsstsm(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "AV 802."]
    #[must_use]
    #[inline(always)]
    pub const fn av8021asmen(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "AV 802."]
    #[inline(always)]
    pub const fn set_av8021asmen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
}
impl Default for MacTimestampCtrl {
    #[inline(always)]
    fn default() -> MacTimestampCtrl {
        MacTimestampCtrl(0)
    }
}
impl core::fmt::Debug for MacTimestampCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacTimestampCtrl")
            .field("tsena", &self.tsena())
            .field("tscfupdt", &self.tscfupdt())
            .field("tsinit", &self.tsinit())
            .field("tsupdt", &self.tsupdt())
            .field("tstrig", &self.tstrig())
            .field("taddreg", &self.taddreg())
            .field("tsenall", &self.tsenall())
            .field("tsctrlssr", &self.tsctrlssr())
            .field("tsver2ena", &self.tsver2ena())
            .field("tsipena", &self.tsipena())
            .field("tsipv6ena", &self.tsipv6ena())
            .field("tsipv4ena", &self.tsipv4ena())
            .field("tsevtena", &self.tsevtena())
            .field("tsmstrena", &self.tsmstrena())
            .field("snaptypsel", &self.snaptypsel())
            .field("tsenmacaddr", &self.tsenmacaddr())
            .field("txttsstsm", &self.txttsstsm())
            .field("av8021asmen", &self.av8021asmen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacTimestampCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MacTimestampCtrl {{ tsena: {=bool:?}, tscfupdt: {=bool:?}, tsinit: {=bool:?}, tsupdt: {=bool:?}, tstrig: {=bool:?}, taddreg: {=bool:?}, tsenall: {=bool:?}, tsctrlssr: {=bool:?}, tsver2ena: {=bool:?}, tsipena: {=bool:?}, tsipv6ena: {=bool:?}, tsipv4ena: {=bool:?}, tsevtena: {=bool:?}, tsmstrena: {=bool:?}, snaptypsel: {=u8:?}, tsenmacaddr: {=bool:?}, txttsstsm: {=bool:?}, av8021asmen: {=bool:?} }}" , self . tsena () , self . tscfupdt () , self . tsinit () , self . tsupdt () , self . tstrig () , self . taddreg () , self . tsenall () , self . tsctrlssr () , self . tsver2ena () , self . tsipena () , self . tsipv6ena () , self . tsipv4ena () , self . tsevtena () , self . tsmstrena () , self . snaptypsel () , self . tsenmacaddr () , self . txttsstsm () , self . av8021asmen ())
    }
}
#[doc = "Transmit flow control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacTxFlowCtrlQ(pub u32);
impl MacTxFlowCtrlQ {
    #[doc = "Flow Control Busy/Backpressure Activate This register field can be read by the application (Read), can be set to 1 by the application with a register write of 1 (Write Set), and is cleared to 0 by the core (Self Clear)."]
    #[must_use]
    #[inline(always)]
    pub const fn fcb(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Flow Control Busy/Backpressure Activate This register field can be read by the application (Read), can be set to 1 by the application with a register write of 1 (Write Set), and is cleared to 0 by the core (Self Clear)."]
    #[inline(always)]
    pub const fn set_fcb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Transmit Flow Control Enable In Full-Duplex mode, when this bit is set, the MAC enables the flow control operation to transmit Pause frames."]
    #[must_use]
    #[inline(always)]
    pub const fn tfe(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit Flow Control Enable In Full-Duplex mode, when this bit is set, the MAC enables the flow control operation to transmit Pause frames."]
    #[inline(always)]
    pub const fn set_tfe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Pause Low Threshold This field configures the threshold of the PAUSE timer at which the input flow control signal is checked for automatic retransmission of PAUSE Frame."]
    #[must_use]
    #[inline(always)]
    pub const fn plt(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x07;
        val as u8
    }
    #[doc = "Pause Low Threshold This field configures the threshold of the PAUSE timer at which the input flow control signal is checked for automatic retransmission of PAUSE Frame."]
    #[inline(always)]
    pub const fn set_plt(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 4usize)) | (((val as u32) & 0x07) << 4usize);
    }
    #[doc = "Disable Zero-Quanta Pause When set, this bit disables the automatic generation of Zero-Quanta Pause Control frames on the deassertion of the flow-control signal from the FIFO layer."]
    #[must_use]
    #[inline(always)]
    pub const fn dzpq(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Disable Zero-Quanta Pause When set, this bit disables the automatic generation of Zero-Quanta Pause Control frames on the deassertion of the flow-control signal from the FIFO layer."]
    #[inline(always)]
    pub const fn set_dzpq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Pause time This field holds the value to be used in the Pause Time field in the transmit control frame."]
    #[must_use]
    #[inline(always)]
    pub const fn pt(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Pause time This field holds the value to be used in the Pause Time field in the transmit control frame."]
    #[inline(always)]
    pub const fn set_pt(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for MacTxFlowCtrlQ {
    #[inline(always)]
    fn default() -> MacTxFlowCtrlQ {
        MacTxFlowCtrlQ(0)
    }
}
impl core::fmt::Debug for MacTxFlowCtrlQ {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacTxFlowCtrlQ")
            .field("fcb", &self.fcb())
            .field("tfe", &self.tfe())
            .field("plt", &self.plt())
            .field("dzpq", &self.dzpq())
            .field("pt", &self.pt())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacTxFlowCtrlQ {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MacTxFlowCtrlQ {{ fcb: {=bool:?}, tfe: {=bool:?}, plt: {=u8:?}, dzpq: {=bool:?}, pt: {=u16:?} }}" , self . fcb () , self . tfe () , self . plt () , self . dzpq () , self . pt ())
    }
}
#[doc = "Tx timestamp status nanoseconds."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacTxTimestampStatusNanoseconds(pub u32);
impl MacTxTimestampStatusNanoseconds {
    #[doc = "Transmit timestamp status low."]
    #[must_use]
    #[inline(always)]
    pub const fn txtsstslo(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x7fff_ffff;
        val as u32
    }
    #[doc = "Transmit timestamp status low."]
    #[inline(always)]
    pub const fn set_txtsstslo(&mut self, val: u32) {
        self.0 = (self.0 & !(0x7fff_ffff << 0usize)) | (((val as u32) & 0x7fff_ffff) << 0usize);
    }
    #[doc = "Transmit timestamp status missed."]
    #[must_use]
    #[inline(always)]
    pub const fn txtsstsmis(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit timestamp status missed."]
    #[inline(always)]
    pub const fn set_txtsstsmis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for MacTxTimestampStatusNanoseconds {
    #[inline(always)]
    fn default() -> MacTxTimestampStatusNanoseconds {
        MacTxTimestampStatusNanoseconds(0)
    }
}
impl core::fmt::Debug for MacTxTimestampStatusNanoseconds {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacTxTimestampStatusNanoseconds")
            .field("txtsstslo", &self.txtsstslo())
            .field("txtsstsmis", &self.txtsstsmis())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacTxTimestampStatusNanoseconds {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MacTxTimestampStatusNanoseconds {{ txtsstslo: {=u32:?}, txtsstsmis: {=bool:?} }}",
            self.txtsstslo(),
            self.txtsstsmis()
        )
    }
}
#[doc = "no description available."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacTxqPrioMap(pub u32);
impl MacTxqPrioMap {
    #[doc = "Priorities Selected in Transmit Queue 0 This field holds the priorities assigned to Tx Queue 0 by the software."]
    #[must_use]
    #[inline(always)]
    pub const fn pstq0(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Priorities Selected in Transmit Queue 0 This field holds the priorities assigned to Tx Queue 0 by the software."]
    #[inline(always)]
    pub const fn set_pstq0(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Priorities Selected in Transmit Queue 1 This bit is similar to the PSTQ0 bit."]
    #[must_use]
    #[inline(always)]
    pub const fn pstq1(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0xff;
        val as u8
    }
    #[doc = "Priorities Selected in Transmit Queue 1 This bit is similar to the PSTQ0 bit."]
    #[inline(always)]
    pub const fn set_pstq1(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
    }
}
impl Default for MacTxqPrioMap {
    #[inline(always)]
    fn default() -> MacTxqPrioMap {
        MacTxqPrioMap(0)
    }
}
impl core::fmt::Debug for MacTxqPrioMap {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacTxqPrioMap")
            .field("pstq0", &self.pstq0())
            .field("pstq1", &self.pstq1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacTxqPrioMap {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MacTxqPrioMap {{ pstq0: {=u8:?}, pstq1: {=u8:?} }}",
            self.pstq0(),
            self.pstq1()
        )
    }
}
#[doc = "MAC version register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacVersion(pub u32);
impl MacVersion {
    #[doc = "NXP defined version."]
    #[must_use]
    #[inline(always)]
    pub const fn snpver(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "NXP defined version."]
    #[inline(always)]
    pub const fn set_snpver(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "User defined version."]
    #[must_use]
    #[inline(always)]
    pub const fn userver(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0xff;
        val as u8
    }
    #[doc = "User defined version."]
    #[inline(always)]
    pub const fn set_userver(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
    }
}
impl Default for MacVersion {
    #[inline(always)]
    fn default() -> MacVersion {
        MacVersion(0)
    }
}
impl core::fmt::Debug for MacVersion {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacVersion")
            .field("snpver", &self.snpver())
            .field("userver", &self.userver())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacVersion {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MacVersion {{ snpver: {=u8:?}, userver: {=u8:?} }}",
            self.snpver(),
            self.userver()
        )
    }
}
#[doc = "MAC vlan tag register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacVlanTag(pub u32);
impl MacVlanTag {
    #[doc = "VLAN Tag Identifier for Receive Packets."]
    #[must_use]
    #[inline(always)]
    pub const fn vl(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "VLAN Tag Identifier for Receive Packets."]
    #[inline(always)]
    pub const fn set_vl(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Enable 12-Bit VLAN Tag Comparison."]
    #[must_use]
    #[inline(always)]
    pub const fn etv(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Enable 12-Bit VLAN Tag Comparison."]
    #[inline(always)]
    pub const fn set_etv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "VLAN Tag Inverse Match Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn vtim(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "VLAN Tag Inverse Match Enable."]
    #[inline(always)]
    pub const fn set_vtim(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Enable S-VLAN."]
    #[must_use]
    #[inline(always)]
    pub const fn esvl(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Enable S-VLAN."]
    #[inline(always)]
    pub const fn set_esvl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Enable Receive S-VLAN Match."]
    #[must_use]
    #[inline(always)]
    pub const fn ersvlm(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Receive S-VLAN Match."]
    #[inline(always)]
    pub const fn set_ersvlm(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Disable VLAN Type Check."]
    #[must_use]
    #[inline(always)]
    pub const fn dovltc(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Disable VLAN Type Check."]
    #[inline(always)]
    pub const fn set_dovltc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Enable VLAN Tag Stripping on Receive."]
    #[must_use]
    #[inline(always)]
    pub const fn evls(&self) -> u8 {
        let val = (self.0 >> 21usize) & 0x03;
        val as u8
    }
    #[doc = "Enable VLAN Tag Stripping on Receive."]
    #[inline(always)]
    pub const fn set_evls(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 21usize)) | (((val as u32) & 0x03) << 21usize);
    }
    #[doc = "Enable VLAN Tag in Rx status."]
    #[must_use]
    #[inline(always)]
    pub const fn evlrxs(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Enable VLAN Tag in Rx status."]
    #[inline(always)]
    pub const fn set_evlrxs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Disable VLAN Type Check."]
    #[must_use]
    #[inline(always)]
    pub const fn vthm(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Disable VLAN Type Check."]
    #[inline(always)]
    pub const fn set_vthm(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Enable Double VLAN Processing."]
    #[must_use]
    #[inline(always)]
    pub const fn edvlp(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Double VLAN Processing."]
    #[inline(always)]
    pub const fn set_edvlp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Enable Inner VLAN Tag."]
    #[must_use]
    #[inline(always)]
    pub const fn erivlt(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Inner VLAN Tag."]
    #[inline(always)]
    pub const fn set_erivlt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "Enable Inner VLAN Tag Stripping on Receive."]
    #[must_use]
    #[inline(always)]
    pub const fn eivls(&self) -> u8 {
        let val = (self.0 >> 28usize) & 0x03;
        val as u8
    }
    #[doc = "Enable Inner VLAN Tag Stripping on Receive."]
    #[inline(always)]
    pub const fn set_eivls(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 28usize)) | (((val as u32) & 0x03) << 28usize);
    }
    #[doc = "Enable Inner VLAN Tag in Rx Status."]
    #[must_use]
    #[inline(always)]
    pub const fn eivlrxs(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Inner VLAN Tag in Rx Status."]
    #[inline(always)]
    pub const fn set_eivlrxs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for MacVlanTag {
    #[inline(always)]
    fn default() -> MacVlanTag {
        MacVlanTag(0)
    }
}
impl core::fmt::Debug for MacVlanTag {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacVlanTag")
            .field("vl", &self.vl())
            .field("etv", &self.etv())
            .field("vtim", &self.vtim())
            .field("esvl", &self.esvl())
            .field("ersvlm", &self.ersvlm())
            .field("dovltc", &self.dovltc())
            .field("evls", &self.evls())
            .field("evlrxs", &self.evlrxs())
            .field("vthm", &self.vthm())
            .field("edvlp", &self.edvlp())
            .field("erivlt", &self.erivlt())
            .field("eivls", &self.eivls())
            .field("eivlrxs", &self.eivlrxs())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacVlanTag {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MacVlanTag {{ vl: {=u16:?}, etv: {=bool:?}, vtim: {=bool:?}, esvl: {=bool:?}, ersvlm: {=bool:?}, dovltc: {=bool:?}, evls: {=u8:?}, evlrxs: {=bool:?}, vthm: {=bool:?}, edvlp: {=bool:?}, erivlt: {=bool:?}, eivls: {=u8:?}, eivlrxs: {=bool:?} }}" , self . vl () , self . etv () , self . vtim () , self . esvl () , self . ersvlm () , self . dovltc () , self . evls () , self . evlrxs () , self . vthm () , self . edvlp () , self . erivlt () , self . eivls () , self . eivlrxs ())
    }
}
#[doc = "MAC watchdog Timeout register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MacWdTimerout(pub u32);
impl MacWdTimerout {
    #[doc = "Watchdog Timeout When the PWE bit is set and the WD bit of the MAC Configuration register Table 722 is reset, this field is used as watchdog timeout for a received packet."]
    #[must_use]
    #[inline(always)]
    pub const fn wto(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Watchdog Timeout When the PWE bit is set and the WD bit of the MAC Configuration register Table 722 is reset, this field is used as watchdog timeout for a received packet."]
    #[inline(always)]
    pub const fn set_wto(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Programmable Watchdog Enable When this bit is set and the WD bit of the MAC Configuration register Table 722 is reset, the WTO field is used as watchdog timeout for a received packet."]
    #[must_use]
    #[inline(always)]
    pub const fn pwe(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Programmable Watchdog Enable When this bit is set and the WD bit of the MAC Configuration register Table 722 is reset, the WTO field is used as watchdog timeout for a received packet."]
    #[inline(always)]
    pub const fn set_pwe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
}
impl Default for MacWdTimerout {
    #[inline(always)]
    fn default() -> MacWdTimerout {
        MacWdTimerout(0)
    }
}
impl core::fmt::Debug for MacWdTimerout {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MacWdTimerout")
            .field("wto", &self.wto())
            .field("pwe", &self.pwe())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MacWdTimerout {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MacWdTimerout {{ wto: {=u8:?}, pwe: {=bool:?} }}",
            self.wto(),
            self.pwe()
        )
    }
}
#[doc = "MTL Interrupt Status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlIntrStat(pub u32);
impl MtlIntrStat {
    #[doc = "Queue 0 Interrupt status This bit indicates that there is an interrupt from Queue 0."]
    #[must_use]
    #[inline(always)]
    pub const fn q0is(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Queue 0 Interrupt status This bit indicates that there is an interrupt from Queue 0."]
    #[inline(always)]
    pub const fn set_q0is(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Queue 1 Interrupt status This bit indicates that there is an interrupt from Queue 1."]
    #[must_use]
    #[inline(always)]
    pub const fn q1is(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Queue 1 Interrupt status This bit indicates that there is an interrupt from Queue 1."]
    #[inline(always)]
    pub const fn set_q1is(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
}
impl Default for MtlIntrStat {
    #[inline(always)]
    fn default() -> MtlIntrStat {
        MtlIntrStat(0)
    }
}
impl core::fmt::Debug for MtlIntrStat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlIntrStat")
            .field("q0is", &self.q0is())
            .field("q1is", &self.q1is())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlIntrStat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MtlIntrStat {{ q0is: {=bool:?}, q1is: {=bool:?} }}",
            self.q0is(),
            self.q1is()
        )
    }
}
#[doc = "MTL Operation Mode Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlOpMode(pub u32);
impl MtlOpMode {
    #[doc = "Drop Transmit Status When this bit is set, the Tx packet status received from the MAC is dropped in the MTL."]
    #[must_use]
    #[inline(always)]
    pub const fn dtxsts(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Drop Transmit Status When this bit is set, the Tx packet status received from the MAC is dropped in the MTL."]
    #[inline(always)]
    pub const fn set_dtxsts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Receive Arbitration Algorithm This field is used to select the arbitration algorithm for the Rx side."]
    #[must_use]
    #[inline(always)]
    pub const fn raa(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Receive Arbitration Algorithm This field is used to select the arbitration algorithm for the Rx side."]
    #[inline(always)]
    pub const fn set_raa(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Tx Scheduling Algorithm This field indicates the algorithm for Tx scheduling: 0x00: WRR algorithm 0x1: Reserved 0x2: Reserved 0x3: Strict priority algorithm."]
    #[must_use]
    #[inline(always)]
    pub const fn schalg(&self) -> u8 {
        let val = (self.0 >> 5usize) & 0x03;
        val as u8
    }
    #[doc = "Tx Scheduling Algorithm This field indicates the algorithm for Tx scheduling: 0x00: WRR algorithm 0x1: Reserved 0x2: Reserved 0x3: Strict priority algorithm."]
    #[inline(always)]
    pub const fn set_schalg(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 5usize)) | (((val as u32) & 0x03) << 5usize);
    }
    #[doc = "Counters Preset When this bit is set, MTL TxQ0 Underflow register (Table 762) and MTL_TxQ1_Underflow (Table 762) registers are initialized/preset to 0x7F0."]
    #[must_use]
    #[inline(always)]
    pub const fn cntprst(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Counters Preset When this bit is set, MTL TxQ0 Underflow register (Table 762) and MTL_TxQ1_Underflow (Table 762) registers are initialized/preset to 0x7F0."]
    #[inline(always)]
    pub const fn set_cntprst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Counters Reset When this bit is set, all counters are reset."]
    #[must_use]
    #[inline(always)]
    pub const fn cntclr(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Counters Reset When this bit is set, all counters are reset."]
    #[inline(always)]
    pub const fn set_cntclr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
}
impl Default for MtlOpMode {
    #[inline(always)]
    fn default() -> MtlOpMode {
        MtlOpMode(0)
    }
}
impl core::fmt::Debug for MtlOpMode {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlOpMode")
            .field("dtxsts", &self.dtxsts())
            .field("raa", &self.raa())
            .field("schalg", &self.schalg())
            .field("cntprst", &self.cntprst())
            .field("cntclr", &self.cntclr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlOpMode {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MtlOpMode {{ dtxsts: {=bool:?}, raa: {=bool:?}, schalg: {=u8:?}, cntprst: {=bool:?}, cntclr: {=bool:?} }}" , self . dtxsts () , self . raa () , self . schalg () , self . cntprst () , self . cntclr ())
    }
}
#[doc = "MTL RxQx Control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlRxQxCtrl(pub u32);
impl MtlRxQxCtrl {
    #[doc = "Receive Queue Weight This field indicates the weight assigned to the Rx Queue 0."]
    #[must_use]
    #[inline(always)]
    pub const fn rxq_wegt(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x07;
        val as u8
    }
    #[doc = "Receive Queue Weight This field indicates the weight assigned to the Rx Queue 0."]
    #[inline(always)]
    pub const fn set_rxq_wegt(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
    }
    #[doc = "Receive Queue Packet Arbitration When this bit is set, the The ethernet block drives the packet data to the ARI interface such that the entire packet data of currently-selected queue is transmitted before switching to other queue."]
    #[must_use]
    #[inline(always)]
    pub const fn rxq_frm_arbit(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Receive Queue Packet Arbitration When this bit is set, the The ethernet block drives the packet data to the ARI interface such that the entire packet data of currently-selected queue is transmitted before switching to other queue."]
    #[inline(always)]
    pub const fn set_rxq_frm_arbit(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
}
impl Default for MtlRxQxCtrl {
    #[inline(always)]
    fn default() -> MtlRxQxCtrl {
        MtlRxQxCtrl(0)
    }
}
impl core::fmt::Debug for MtlRxQxCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlRxQxCtrl")
            .field("rxq_wegt", &self.rxq_wegt())
            .field("rxq_frm_arbit", &self.rxq_frm_arbit())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlRxQxCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MtlRxQxCtrl {{ rxq_wegt: {=u8:?}, rxq_frm_arbit: {=bool:?} }}",
            self.rxq_wegt(),
            self.rxq_frm_arbit()
        )
    }
}
#[doc = "MTL RxQx Debug register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlRxQxDbg(pub u32);
impl MtlRxQxDbg {
    #[doc = "MTL Rx Queue Write Controller Active Status When high, this bit indicates that the MTL Rx queue Write controller is active, and it is transferring a received packet to the Rx Queue."]
    #[must_use]
    #[inline(always)]
    pub const fn rwcsts(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "MTL Rx Queue Write Controller Active Status When high, this bit indicates that the MTL Rx queue Write controller is active, and it is transferring a received packet to the Rx Queue."]
    #[inline(always)]
    pub const fn set_rwcsts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "MTL Rx Queue Read Controller State This field gives the state of the Rx queue Read controller: 00: Idle state 01: Reading packet data 10: Reading packet status (or timestamp) 11: Flushing the packet data and status."]
    #[must_use]
    #[inline(always)]
    pub const fn rrcsts(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x03;
        val as u8
    }
    #[doc = "MTL Rx Queue Read Controller State This field gives the state of the Rx queue Read controller: 00: Idle state 01: Reading packet data 10: Reading packet status (or timestamp) 11: Flushing the packet data and status."]
    #[inline(always)]
    pub const fn set_rrcsts(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 1usize)) | (((val as u32) & 0x03) << 1usize);
    }
    #[doc = "MTL Rx Queue Fill-Level Status This field gives the status of the fill-level of the Rx Queue: 0x0: Rx Queue empty 0x1: Rx Queue fill-level below flow-control deactivate threshold 0x2: Rx Queue fill-level above flow-control activate threshold 0x3: Rx Queue full."]
    #[must_use]
    #[inline(always)]
    pub const fn rxqsts(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x03;
        val as u8
    }
    #[doc = "MTL Rx Queue Fill-Level Status This field gives the status of the fill-level of the Rx Queue: 0x0: Rx Queue empty 0x1: Rx Queue fill-level below flow-control deactivate threshold 0x2: Rx Queue fill-level above flow-control activate threshold 0x3: Rx Queue full."]
    #[inline(always)]
    pub const fn set_rxqsts(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val as u32) & 0x03) << 4usize);
    }
    #[doc = "Number of Packets in Receive Queue This field indicates the current number of packets in the Rx Queue."]
    #[must_use]
    #[inline(always)]
    pub const fn prxq(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0x3fff;
        val as u16
    }
    #[doc = "Number of Packets in Receive Queue This field indicates the current number of packets in the Rx Queue."]
    #[inline(always)]
    pub const fn set_prxq(&mut self, val: u16) {
        self.0 = (self.0 & !(0x3fff << 16usize)) | (((val as u32) & 0x3fff) << 16usize);
    }
}
impl Default for MtlRxQxDbg {
    #[inline(always)]
    fn default() -> MtlRxQxDbg {
        MtlRxQxDbg(0)
    }
}
impl core::fmt::Debug for MtlRxQxDbg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlRxQxDbg")
            .field("rwcsts", &self.rwcsts())
            .field("rrcsts", &self.rrcsts())
            .field("rxqsts", &self.rxqsts())
            .field("prxq", &self.prxq())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlRxQxDbg {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MtlRxQxDbg {{ rwcsts: {=bool:?}, rrcsts: {=u8:?}, rxqsts: {=u8:?}, prxq: {=u16:?} }}",
            self.rwcsts(),
            self.rrcsts(),
            self.rxqsts(),
            self.prxq()
        )
    }
}
#[doc = "MTL RxQx Missed Packet Overflow Counter register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlRxQxMisspktOvrflwCnt(pub u32);
impl MtlRxQxMisspktOvrflwCnt {
    #[doc = "Overflow Packet Counter This field indicates the number of packets discarded by the Ethernet block because of Receive queue overflow."]
    #[must_use]
    #[inline(always)]
    pub const fn ovfpktcnt(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x07ff;
        val as u16
    }
    #[doc = "Overflow Packet Counter This field indicates the number of packets discarded by the Ethernet block because of Receive queue overflow."]
    #[inline(always)]
    pub const fn set_ovfpktcnt(&mut self, val: u16) {
        self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
    }
    #[doc = "Overflow Counter Overflow Bit When set, this bit indicates that the Rx Queue Overflow Packet Counter field crossed the maximum limit."]
    #[must_use]
    #[inline(always)]
    pub const fn ovfcntovf(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Overflow Counter Overflow Bit When set, this bit indicates that the Rx Queue Overflow Packet Counter field crossed the maximum limit."]
    #[inline(always)]
    pub const fn set_ovfcntovf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
}
impl Default for MtlRxQxMisspktOvrflwCnt {
    #[inline(always)]
    fn default() -> MtlRxQxMisspktOvrflwCnt {
        MtlRxQxMisspktOvrflwCnt(0)
    }
}
impl core::fmt::Debug for MtlRxQxMisspktOvrflwCnt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlRxQxMisspktOvrflwCnt")
            .field("ovfpktcnt", &self.ovfpktcnt())
            .field("ovfcntovf", &self.ovfcntovf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlRxQxMisspktOvrflwCnt {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MtlRxQxMisspktOvrflwCnt {{ ovfpktcnt: {=u16:?}, ovfcntovf: {=bool:?} }}",
            self.ovfpktcnt(),
            self.ovfcntovf()
        )
    }
}
#[doc = "MTL RxQx Operation Mode register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlRxQxOpMode(pub u32);
impl MtlRxQxOpMode {
    #[doc = "Receive Queue Threshold Control These bits control the threshold level of the MTL Rx queue (in bytes): 00: 64 01: 32 10: 96 11: 128 The packet received is transferred to the application or DMA when the packet size within the MTL Rx queue is larger than the threshold."]
    #[must_use]
    #[inline(always)]
    pub const fn rtc(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x03;
        val as u8
    }
    #[doc = "Receive Queue Threshold Control These bits control the threshold level of the MTL Rx queue (in bytes): 00: 64 01: 32 10: 96 11: 128 The packet received is transferred to the application or DMA when the packet size within the MTL Rx queue is larger than the threshold."]
    #[inline(always)]
    pub const fn set_rtc(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
    }
    #[doc = "Forward Undersized Good Packets When this bit is set, the Rx queue forwards the undersized good packets (packets with no error and length less than 64 bytes), including pad-bytes and CRC."]
    #[must_use]
    #[inline(always)]
    pub const fn fup(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Forward Undersized Good Packets When this bit is set, the Rx queue forwards the undersized good packets (packets with no error and length less than 64 bytes), including pad-bytes and CRC."]
    #[inline(always)]
    pub const fn set_fup(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Forward Error Packets When this bit is reset, the Rx queue drops packets with error status (CRC error, Mll_ER, watchdog timeout, or overflow)."]
    #[must_use]
    #[inline(always)]
    pub const fn fep(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Forward Error Packets When this bit is reset, the Rx queue drops packets with error status (CRC error, Mll_ER, watchdog timeout, or overflow)."]
    #[inline(always)]
    pub const fn set_fep(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Receive Queue Store and Forward When this bit is set, the ethernet block on this chip reads a packet from the Rx queue only after the complete packet has been written to it, ignoring the RTC field of this register."]
    #[must_use]
    #[inline(always)]
    pub const fn rsf(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Receive Queue Store and Forward When this bit is set, the ethernet block on this chip reads a packet from the Rx queue only after the complete packet has been written to it, ignoring the RTC field of this register."]
    #[inline(always)]
    pub const fn set_rsf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Disable Dropping of TCP/IP Checksum Error Packets When this bit is set, the MAC does not drop the packets which only have the errors detected by the Receive Checksum Offload engine."]
    #[must_use]
    #[inline(always)]
    pub const fn dis_tcp_ef(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Disable Dropping of TCP/IP Checksum Error Packets When this bit is set, the MAC does not drop the packets which only have the errors detected by the Receive Checksum Offload engine."]
    #[inline(always)]
    pub const fn set_dis_tcp_ef(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "This field indicates the size of the allocated Receive queues in blocks of 256 bytes."]
    #[must_use]
    #[inline(always)]
    pub const fn rqs(&self) -> u8 {
        let val = (self.0 >> 20usize) & 0x07;
        val as u8
    }
    #[doc = "This field indicates the size of the allocated Receive queues in blocks of 256 bytes."]
    #[inline(always)]
    pub const fn set_rqs(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 20usize)) | (((val as u32) & 0x07) << 20usize);
    }
}
impl Default for MtlRxQxOpMode {
    #[inline(always)]
    fn default() -> MtlRxQxOpMode {
        MtlRxQxOpMode(0)
    }
}
impl core::fmt::Debug for MtlRxQxOpMode {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlRxQxOpMode")
            .field("rtc", &self.rtc())
            .field("fup", &self.fup())
            .field("fep", &self.fep())
            .field("rsf", &self.rsf())
            .field("dis_tcp_ef", &self.dis_tcp_ef())
            .field("rqs", &self.rqs())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlRxQxOpMode {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MtlRxQxOpMode {{ rtc: {=u8:?}, fup: {=bool:?}, fep: {=bool:?}, rsf: {=bool:?}, dis_tcp_ef: {=bool:?}, rqs: {=u8:?} }}" , self . rtc () , self . fup () , self . fep () , self . rsf () , self . dis_tcp_ef () , self . rqs ())
    }
}
#[doc = "MTL Receive Queue and DMA Channel Mapping register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlRxqDmaMap(pub u32);
impl MtlRxqDmaMap {
    #[doc = "Queue 0 Mapped to DMA Channel This field controls the routing of the packet received in Queue 0 to the DMA channel: 0: DMA Channel 0 1: DMA Channel 1 This field is valid when the Q0DDMACH field is reset."]
    #[must_use]
    #[inline(always)]
    pub const fn q0mdmach(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Queue 0 Mapped to DMA Channel This field controls the routing of the packet received in Queue 0 to the DMA channel: 0: DMA Channel 0 1: DMA Channel 1 This field is valid when the Q0DDMACH field is reset."]
    #[inline(always)]
    pub const fn set_q0mdmach(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Queue 0 Enabled for DA-based DMA Channel Selection When set, this bit indicates that the packets received in Queue 0 are routed to a particular DMA channel as decided in the MAC Receiver based on the DMA channel number programmed in the L3-L4 filter registers, or the Ethernet DA address."]
    #[must_use]
    #[inline(always)]
    pub const fn q0ddmach(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Queue 0 Enabled for DA-based DMA Channel Selection When set, this bit indicates that the packets received in Queue 0 are routed to a particular DMA channel as decided in the MAC Receiver based on the DMA channel number programmed in the L3-L4 filter registers, or the Ethernet DA address."]
    #[inline(always)]
    pub const fn set_q0ddmach(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Queue 1 Mapped to DMA Channel This field controls the routing of the received packet in Queue 1 to the DMA channel: 0: DMA Channel 0 1: DMA Channel 1 This field is valid when the Q1DDMACH field is reset."]
    #[must_use]
    #[inline(always)]
    pub const fn q1mdmach(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Queue 1 Mapped to DMA Channel This field controls the routing of the received packet in Queue 1 to the DMA channel: 0: DMA Channel 0 1: DMA Channel 1 This field is valid when the Q1DDMACH field is reset."]
    #[inline(always)]
    pub const fn set_q1mdmach(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Queue 1 Enabled for DA-based DMA Channel Selection When set, this bit indicates that the packets received in Queue 1 are routed to a particular DMA channel as decided in the MAC Receiver based on the DMA channel number programmed in the L3-L4 filter registers, or the Ethernet DA address."]
    #[must_use]
    #[inline(always)]
    pub const fn q1ddmach(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Queue 1 Enabled for DA-based DMA Channel Selection When set, this bit indicates that the packets received in Queue 1 are routed to a particular DMA channel as decided in the MAC Receiver based on the DMA channel number programmed in the L3-L4 filter registers, or the Ethernet DA address."]
    #[inline(always)]
    pub const fn set_q1ddmach(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
}
impl Default for MtlRxqDmaMap {
    #[inline(always)]
    fn default() -> MtlRxqDmaMap {
        MtlRxqDmaMap(0)
    }
}
impl core::fmt::Debug for MtlRxqDmaMap {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlRxqDmaMap")
            .field("q0mdmach", &self.q0mdmach())
            .field("q0ddmach", &self.q0ddmach())
            .field("q1mdmach", &self.q1mdmach())
            .field("q1ddmach", &self.q1ddmach())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlRxqDmaMap {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MtlRxqDmaMap {{ q0mdmach: {=bool:?}, q0ddmach: {=bool:?}, q1mdmach: {=bool:?}, q1ddmach: {=bool:?} }}" , self . q0mdmach () , self . q0ddmach () , self . q1mdmach () , self . q1ddmach ())
    }
}
#[doc = "MTL TxQx Debug register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlTxQxDbg(pub u32);
impl MtlTxQxDbg {
    #[doc = "Transmit Queue in Pause When this bit is high and the Rx flow control is enabled, it indicates that the Tx Queue is in the Pause condition (in the full-duplex only mode) because of the following: - Reception of the PFC packet for the priorities assigned to the Tx Queue when PFC is enabled - Reception of 802."]
    #[must_use]
    #[inline(always)]
    pub const fn txqpaused(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit Queue in Pause When this bit is high and the Rx flow control is enabled, it indicates that the Tx Queue is in the Pause condition (in the full-duplex only mode) because of the following: - Reception of the PFC packet for the priorities assigned to the Tx Queue when PFC is enabled - Reception of 802."]
    #[inline(always)]
    pub const fn set_txqpaused(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "MTL Tx Queue Read Controller Status This field indicates the state of the Tx Queue Read Controller: 00: Idle state 01: Read state (transferring data to the MAC transmitter) 10: Waiting for pending Tx Status from the MAC transmitter 11: Flushing the Tx queue because of the Packet Abort request from the MAC."]
    #[must_use]
    #[inline(always)]
    pub const fn trcsts(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x03;
        val as u8
    }
    #[doc = "MTL Tx Queue Read Controller Status This field indicates the state of the Tx Queue Read Controller: 00: Idle state 01: Read state (transferring data to the MAC transmitter) 10: Waiting for pending Tx Status from the MAC transmitter 11: Flushing the Tx queue because of the Packet Abort request from the MAC."]
    #[inline(always)]
    pub const fn set_trcsts(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 1usize)) | (((val as u32) & 0x03) << 1usize);
    }
    #[doc = "MTL Tx Queue Write Controller Status When high, this bit indicates that the MTL Tx Queue Write Controller is active, and it is transferring the data to the Tx Queue."]
    #[must_use]
    #[inline(always)]
    pub const fn twcsts(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "MTL Tx Queue Write Controller Status When high, this bit indicates that the MTL Tx Queue Write Controller is active, and it is transferring the data to the Tx Queue."]
    #[inline(always)]
    pub const fn set_twcsts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "MTL Tx Queue Not Empty Status When this bit is high, it indicates that the MTL Tx Queue is not empty and some data is left for transmission."]
    #[must_use]
    #[inline(always)]
    pub const fn txqsts(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "MTL Tx Queue Not Empty Status When this bit is high, it indicates that the MTL Tx Queue is not empty and some data is left for transmission."]
    #[inline(always)]
    pub const fn set_txqsts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "MTL Tx Status FIFO Full Status When high, this bit indicates that the MTL Tx Status FIFO is full."]
    #[must_use]
    #[inline(always)]
    pub const fn txstsfsts(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "MTL Tx Status FIFO Full Status When high, this bit indicates that the MTL Tx Status FIFO is full."]
    #[inline(always)]
    pub const fn set_txstsfsts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Number of Packets in the Transmit Queue This field indicates the current number of packets in the Tx Queue."]
    #[must_use]
    #[inline(always)]
    pub const fn ptxq(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x07;
        val as u8
    }
    #[doc = "Number of Packets in the Transmit Queue This field indicates the current number of packets in the Tx Queue."]
    #[inline(always)]
    pub const fn set_ptxq(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 16usize)) | (((val as u32) & 0x07) << 16usize);
    }
    #[doc = "Number of Status Words in Tx Status FIFO of Queue This field indicates the current number of status in the Tx Status FIFO of this queue."]
    #[must_use]
    #[inline(always)]
    pub const fn stsxstsf(&self) -> u8 {
        let val = (self.0 >> 20usize) & 0x07;
        val as u8
    }
    #[doc = "Number of Status Words in Tx Status FIFO of Queue This field indicates the current number of status in the Tx Status FIFO of this queue."]
    #[inline(always)]
    pub const fn set_stsxstsf(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 20usize)) | (((val as u32) & 0x07) << 20usize);
    }
}
impl Default for MtlTxQxDbg {
    #[inline(always)]
    fn default() -> MtlTxQxDbg {
        MtlTxQxDbg(0)
    }
}
impl core::fmt::Debug for MtlTxQxDbg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlTxQxDbg")
            .field("txqpaused", &self.txqpaused())
            .field("trcsts", &self.trcsts())
            .field("twcsts", &self.twcsts())
            .field("txqsts", &self.txqsts())
            .field("txstsfsts", &self.txstsfsts())
            .field("ptxq", &self.ptxq())
            .field("stsxstsf", &self.stsxstsf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlTxQxDbg {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MtlTxQxDbg {{ txqpaused: {=bool:?}, trcsts: {=u8:?}, twcsts: {=bool:?}, txqsts: {=bool:?}, txstsfsts: {=bool:?}, ptxq: {=u8:?}, stsxstsf: {=u8:?} }}" , self . txqpaused () , self . trcsts () , self . twcsts () , self . txqsts () , self . txstsfsts () , self . ptxq () , self . stsxstsf ())
    }
}
#[doc = "MTL TxQx ETS control register, only TxQ1 support."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlTxQxEtsCtrl(pub u32);
impl MtlTxQxEtsCtrl {
    #[doc = "AV Algorithm."]
    #[must_use]
    #[inline(always)]
    pub const fn avalg(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "AV Algorithm."]
    #[inline(always)]
    pub const fn set_avalg(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Credit Control."]
    #[must_use]
    #[inline(always)]
    pub const fn cc(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Credit Control."]
    #[inline(always)]
    pub const fn set_cc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Credit Control."]
    #[must_use]
    #[inline(always)]
    pub const fn slc(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x07;
        val as u8
    }
    #[doc = "Credit Control."]
    #[inline(always)]
    pub const fn set_slc(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 4usize)) | (((val as u32) & 0x07) << 4usize);
    }
}
impl Default for MtlTxQxEtsCtrl {
    #[inline(always)]
    fn default() -> MtlTxQxEtsCtrl {
        MtlTxQxEtsCtrl(0)
    }
}
impl core::fmt::Debug for MtlTxQxEtsCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlTxQxEtsCtrl")
            .field("avalg", &self.avalg())
            .field("cc", &self.cc())
            .field("slc", &self.slc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlTxQxEtsCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MtlTxQxEtsCtrl {{ avalg: {=bool:?}, cc: {=bool:?}, slc: {=u8:?} }}",
            self.avalg(),
            self.cc(),
            self.slc()
        )
    }
}
#[doc = "MTL TxQx ETS Status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlTxQxEtsStat(pub u32);
impl MtlTxQxEtsStat {
    #[doc = "Average Bits per Slot."]
    #[must_use]
    #[inline(always)]
    pub const fn abs(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "Average Bits per Slot."]
    #[inline(always)]
    pub const fn set_abs(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for MtlTxQxEtsStat {
    #[inline(always)]
    fn default() -> MtlTxQxEtsStat {
        MtlTxQxEtsStat(0)
    }
}
impl core::fmt::Debug for MtlTxQxEtsStat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlTxQxEtsStat")
            .field("abs", &self.abs())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlTxQxEtsStat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MtlTxQxEtsStat {{ abs: {=u32:?} }}", self.abs())
    }
}
#[doc = "MTL TxQx hiCredit register, only TxQ1 support."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlTxQxHiCrdt(pub u32);
impl MtlTxQxHiCrdt {
    #[doc = "hiCredit."]
    #[must_use]
    #[inline(always)]
    pub const fn hc(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x1fff_ffff;
        val as u32
    }
    #[doc = "hiCredit."]
    #[inline(always)]
    pub const fn set_hc(&mut self, val: u32) {
        self.0 = (self.0 & !(0x1fff_ffff << 0usize)) | (((val as u32) & 0x1fff_ffff) << 0usize);
    }
}
impl Default for MtlTxQxHiCrdt {
    #[inline(always)]
    fn default() -> MtlTxQxHiCrdt {
        MtlTxQxHiCrdt(0)
    }
}
impl core::fmt::Debug for MtlTxQxHiCrdt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlTxQxHiCrdt")
            .field("hc", &self.hc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlTxQxHiCrdt {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MtlTxQxHiCrdt {{ hc: {=u32:?} }}", self.hc())
    }
}
#[doc = "no description available."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlTxQxIntctrlStat(pub u32);
impl MtlTxQxIntctrlStat {
    #[doc = "Transmit Queue Underflow Interrupt Status This bit indicates that the Transmit Queue had an underflow while transmitting the packet."]
    #[must_use]
    #[inline(always)]
    pub const fn txunfis(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit Queue Underflow Interrupt Status This bit indicates that the Transmit Queue had an underflow while transmitting the packet."]
    #[inline(always)]
    pub const fn set_txunfis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Average Bits Per Slot Interrupt Status When set, this bit indicates that the MAC has updated the ABS value."]
    #[must_use]
    #[inline(always)]
    pub const fn abpsis(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Average Bits Per Slot Interrupt Status When set, this bit indicates that the MAC has updated the ABS value."]
    #[inline(always)]
    pub const fn set_abpsis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Transmit Queue Underflow Interrupt Enable When this bit is set, the Transmit Queue Underflow interrupt is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn txuie(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit Queue Underflow Interrupt Enable When this bit is set, the Transmit Queue Underflow interrupt is enabled."]
    #[inline(always)]
    pub const fn set_txuie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Average Bits Per Slot Interrupt Enable When this bit is set, the MAC asserts the interrupt when the average bits per slot status is updated."]
    #[must_use]
    #[inline(always)]
    pub const fn abpsie(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Average Bits Per Slot Interrupt Enable When this bit is set, the MAC asserts the interrupt when the average bits per slot status is updated."]
    #[inline(always)]
    pub const fn set_abpsie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Receive Queue Overflow Interrupt Status This bit indicates that the Receive Queue had an overflow while receiving the packet."]
    #[must_use]
    #[inline(always)]
    pub const fn rxovfis(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Receive Queue Overflow Interrupt Status This bit indicates that the Receive Queue had an overflow while receiving the packet."]
    #[inline(always)]
    pub const fn set_rxovfis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Receive Queue Overflow Interrupt Enable When this bit is set, the Receive Queue Overflow interrupt is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn rxoie(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Receive Queue Overflow Interrupt Enable When this bit is set, the Receive Queue Overflow interrupt is enabled."]
    #[inline(always)]
    pub const fn set_rxoie(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
}
impl Default for MtlTxQxIntctrlStat {
    #[inline(always)]
    fn default() -> MtlTxQxIntctrlStat {
        MtlTxQxIntctrlStat(0)
    }
}
impl core::fmt::Debug for MtlTxQxIntctrlStat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlTxQxIntctrlStat")
            .field("txunfis", &self.txunfis())
            .field("abpsis", &self.abpsis())
            .field("txuie", &self.txuie())
            .field("abpsie", &self.abpsie())
            .field("rxovfis", &self.rxovfis())
            .field("rxoie", &self.rxoie())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlTxQxIntctrlStat {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MtlTxQxIntctrlStat {{ txunfis: {=bool:?}, abpsis: {=bool:?}, txuie: {=bool:?}, abpsie: {=bool:?}, rxovfis: {=bool:?}, rxoie: {=bool:?} }}" , self . txunfis () , self . abpsis () , self . txuie () , self . abpsie () , self . rxovfis () , self . rxoie ())
    }
}
#[doc = "MTL TxQx loCredit register, only TxQ1 support."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlTxQxLoCrdt(pub u32);
impl MtlTxQxLoCrdt {
    #[doc = "loCredit."]
    #[must_use]
    #[inline(always)]
    pub const fn lc(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x1fff_ffff;
        val as u32
    }
    #[doc = "loCredit."]
    #[inline(always)]
    pub const fn set_lc(&mut self, val: u32) {
        self.0 = (self.0 & !(0x1fff_ffff << 0usize)) | (((val as u32) & 0x1fff_ffff) << 0usize);
    }
}
impl Default for MtlTxQxLoCrdt {
    #[inline(always)]
    fn default() -> MtlTxQxLoCrdt {
        MtlTxQxLoCrdt(0)
    }
}
impl core::fmt::Debug for MtlTxQxLoCrdt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlTxQxLoCrdt")
            .field("lc", &self.lc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlTxQxLoCrdt {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MtlTxQxLoCrdt {{ lc: {=u32:?} }}", self.lc())
    }
}
#[doc = "MTL TxQx Operation Mode register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlTxQxOpMode(pub u32);
impl MtlTxQxOpMode {
    #[doc = "Flush Transmit Queue When this bit is set, the Tx queue controller logic is reset to its default values."]
    #[must_use]
    #[inline(always)]
    pub const fn ftq(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Flush Transmit Queue When this bit is set, the Tx queue controller logic is reset to its default values."]
    #[inline(always)]
    pub const fn set_ftq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Transmit Store and Forward When this bit is set, the transmission starts when a full packet resides in the MTL Tx queue."]
    #[must_use]
    #[inline(always)]
    pub const fn tsf(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Transmit Store and Forward When this bit is set, the transmission starts when a full packet resides in the MTL Tx queue."]
    #[inline(always)]
    pub const fn set_tsf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Transmit Queue Enable This field is used to enable/disable the transmit queue 0."]
    #[must_use]
    #[inline(always)]
    pub const fn txqen(&self) -> u8 {
        let val = (self.0 >> 2usize) & 0x03;
        val as u8
    }
    #[doc = "Transmit Queue Enable This field is used to enable/disable the transmit queue 0."]
    #[inline(always)]
    pub const fn set_txqen(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val as u32) & 0x03) << 2usize);
    }
    #[doc = "Transmit Threshold Control These bits control the threshold level of the MTL Tx Queue."]
    #[must_use]
    #[inline(always)]
    pub const fn ttc(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x07;
        val as u8
    }
    #[doc = "Transmit Threshold Control These bits control the threshold level of the MTL Tx Queue."]
    #[inline(always)]
    pub const fn set_ttc(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 4usize)) | (((val as u32) & 0x07) << 4usize);
    }
    #[doc = "Transmit Queue Size This field indicates the size of the allocated Transmit queues in blocks of 256 bytes."]
    #[must_use]
    #[inline(always)]
    pub const fn tqs(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x07;
        val as u8
    }
    #[doc = "Transmit Queue Size This field indicates the size of the allocated Transmit queues in blocks of 256 bytes."]
    #[inline(always)]
    pub const fn set_tqs(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 16usize)) | (((val as u32) & 0x07) << 16usize);
    }
}
impl Default for MtlTxQxOpMode {
    #[inline(always)]
    fn default() -> MtlTxQxOpMode {
        MtlTxQxOpMode(0)
    }
}
impl core::fmt::Debug for MtlTxQxOpMode {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlTxQxOpMode")
            .field("ftq", &self.ftq())
            .field("tsf", &self.tsf())
            .field("txqen", &self.txqen())
            .field("ttc", &self.ttc())
            .field("tqs", &self.tqs())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlTxQxOpMode {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "MtlTxQxOpMode {{ ftq: {=bool:?}, tsf: {=bool:?}, txqen: {=u8:?}, ttc: {=u8:?}, tqs: {=u8:?} }}" , self . ftq () , self . tsf () , self . txqen () , self . ttc () , self . tqs ())
    }
}
#[doc = "no description available."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlTxQxQntmWght(pub u32);
impl MtlTxQxQntmWght {
    #[doc = "Average Bits per Slot."]
    #[must_use]
    #[inline(always)]
    pub const fn iscqw(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x001f_ffff;
        val as u32
    }
    #[doc = "Average Bits per Slot."]
    #[inline(always)]
    pub const fn set_iscqw(&mut self, val: u32) {
        self.0 = (self.0 & !(0x001f_ffff << 0usize)) | (((val as u32) & 0x001f_ffff) << 0usize);
    }
}
impl Default for MtlTxQxQntmWght {
    #[inline(always)]
    fn default() -> MtlTxQxQntmWght {
        MtlTxQxQntmWght(0)
    }
}
impl core::fmt::Debug for MtlTxQxQntmWght {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlTxQxQntmWght")
            .field("iscqw", &self.iscqw())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlTxQxQntmWght {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MtlTxQxQntmWght {{ iscqw: {=u32:?} }}", self.iscqw())
    }
}
#[doc = "MTL TxQx SendSlopCredit register, only TxQ1 support."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlTxQxSndslpCrdt(pub u32);
impl MtlTxQxSndslpCrdt {
    #[doc = "sendSlopeCredit."]
    #[must_use]
    #[inline(always)]
    pub const fn ssc(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x3fff;
        val as u16
    }
    #[doc = "sendSlopeCredit."]
    #[inline(always)]
    pub const fn set_ssc(&mut self, val: u16) {
        self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
    }
}
impl Default for MtlTxQxSndslpCrdt {
    #[inline(always)]
    fn default() -> MtlTxQxSndslpCrdt {
        MtlTxQxSndslpCrdt(0)
    }
}
impl core::fmt::Debug for MtlTxQxSndslpCrdt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlTxQxSndslpCrdt")
            .field("ssc", &self.ssc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlTxQxSndslpCrdt {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MtlTxQxSndslpCrdt {{ ssc: {=u16:?} }}", self.ssc())
    }
}
#[doc = "MTL TxQx Underflow register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlTxQxUndrflw(pub u32);
impl MtlTxQxUndrflw {
    #[doc = "Underflow Packet Counter This field indicates the number of packets aborted by the controller because of Tx Queue Underflow."]
    #[must_use]
    #[inline(always)]
    pub const fn uffrmcnt(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x07ff;
        val as u16
    }
    #[doc = "Underflow Packet Counter This field indicates the number of packets aborted by the controller because of Tx Queue Underflow."]
    #[inline(always)]
    pub const fn set_uffrmcnt(&mut self, val: u16) {
        self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
    }
    #[doc = "Overflow Bit for Underflow Packet Counter This bit is set every time the Tx queue Underflow Packet Counter field overflows, that is, it has crossed the maximum count."]
    #[must_use]
    #[inline(always)]
    pub const fn ufcntovf(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Overflow Bit for Underflow Packet Counter This bit is set every time the Tx queue Underflow Packet Counter field overflows, that is, it has crossed the maximum count."]
    #[inline(always)]
    pub const fn set_ufcntovf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
}
impl Default for MtlTxQxUndrflw {
    #[inline(always)]
    fn default() -> MtlTxQxUndrflw {
        MtlTxQxUndrflw(0)
    }
}
impl core::fmt::Debug for MtlTxQxUndrflw {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("MtlTxQxUndrflw")
            .field("uffrmcnt", &self.uffrmcnt())
            .field("ufcntovf", &self.ufcntovf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MtlTxQxUndrflw {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "MtlTxQxUndrflw {{ uffrmcnt: {=u16:?}, ufcntovf: {=bool:?} }}",
            self.uffrmcnt(),
            self.ufcntovf()
        )
    }
}
