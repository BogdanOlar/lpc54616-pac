#[doc = "SPIFI command register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cmd(pub u32);
impl Cmd {
    #[doc = "Except when the POLL bit in this register is 1, this field controls how many data bytes are in the command. 0 indicates that the command does not contain a data field."]
    #[must_use]
    #[inline(always)]
    pub const fn datalen(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x3fff;
        val as u16
    }
    #[doc = "Except when the POLL bit in this register is 1, this field controls how many data bytes are in the command. 0 indicates that the command does not contain a data field."]
    #[inline(always)]
    pub const fn set_datalen(&mut self, val: u16) {
        self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
    }
    #[doc = "This bit should be written as 1 only with an opcode that a) contains an input data field, and b) causes the serial flash device to return byte status repetitively (e.g., a Read Status command). When this bit is 1, the SPIFI hardware continues to read bytes until the test specified by the DATALEN field is met. The hardware tests the bit in each status byte selected by DATALEN bits 2:0, until a bit is found that is equal to DATALEN bit 3. When the test succeeds, the SPIFI captures the byte that meets this test so that it can be read from the Data Register, and terminates the command by raising CS. The end-of-command interrupt can be enabled to inform software when this occurs."]
    #[must_use]
    #[inline(always)]
    pub const fn poll(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "This bit should be written as 1 only with an opcode that a) contains an input data field, and b) causes the serial flash device to return byte status repetitively (e.g., a Read Status command). When this bit is 1, the SPIFI hardware continues to read bytes until the test specified by the DATALEN field is met. The hardware tests the bit in each status byte selected by DATALEN bits 2:0, until a bit is found that is equal to DATALEN bit 3. When the test succeeds, the SPIFI captures the byte that meets this test so that it can be read from the Data Register, and terminates the command by raising CS. The end-of-command interrupt can be enabled to inform software when this occurs."]
    #[inline(always)]
    pub const fn set_poll(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "If the DATALEN field is not zero, this bit controls the direction of the data:."]
    #[must_use]
    #[inline(always)]
    pub const fn dout(&self) -> super::vals::Dout {
        let val = (self.0 >> 15usize) & 0x01;
        super::vals::Dout::from_bits(val as u8)
    }
    #[doc = "If the DATALEN field is not zero, this bit controls the direction of the data:."]
    #[inline(always)]
    pub const fn set_dout(&mut self, val: super::vals::Dout) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val.to_bits() as u32) & 0x01) << 15usize);
    }
    #[doc = "This field controls how many intermediate bytes precede the data. (Each such byte may require 8 or 2 SCK cycles, depending on whether the intermediate field is in serial, 2-bit, or 4-bit format.) Intermediate bytes are output by the SPIFI, and include post-address control information, dummy and delay bytes. See the description of the Intermediate Data register for the contents of such bytes."]
    #[must_use]
    #[inline(always)]
    pub const fn intlen(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x07;
        val as u8
    }
    #[doc = "This field controls how many intermediate bytes precede the data. (Each such byte may require 8 or 2 SCK cycles, depending on whether the intermediate field is in serial, 2-bit, or 4-bit format.) Intermediate bytes are output by the SPIFI, and include post-address control information, dummy and delay bytes. See the description of the Intermediate Data register for the contents of such bytes."]
    #[inline(always)]
    pub const fn set_intlen(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 16usize)) | (((val as u32) & 0x07) << 16usize);
    }
    #[doc = "This field controls how the fields of the command are sent."]
    #[must_use]
    #[inline(always)]
    pub const fn fieldform(&self) -> super::vals::CmdFieldform {
        let val = (self.0 >> 19usize) & 0x03;
        super::vals::CmdFieldform::from_bits(val as u8)
    }
    #[doc = "This field controls how the fields of the command are sent."]
    #[inline(always)]
    pub const fn set_fieldform(&mut self, val: super::vals::CmdFieldform) {
        self.0 = (self.0 & !(0x03 << 19usize)) | (((val.to_bits() as u32) & 0x03) << 19usize);
    }
    #[doc = "This field controls the opcode and address fields."]
    #[must_use]
    #[inline(always)]
    pub const fn frameform(&self) -> super::vals::CmdFrameform {
        let val = (self.0 >> 21usize) & 0x07;
        super::vals::CmdFrameform::from_bits(val as u8)
    }
    #[doc = "This field controls the opcode and address fields."]
    #[inline(always)]
    pub const fn set_frameform(&mut self, val: super::vals::CmdFrameform) {
        self.0 = (self.0 & !(0x07 << 21usize)) | (((val.to_bits() as u32) & 0x07) << 21usize);
    }
    #[doc = "The opcode of the command (not used for some FRAMEFORM values)."]
    #[must_use]
    #[inline(always)]
    pub const fn opcode(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0xff;
        val as u8
    }
    #[doc = "The opcode of the command (not used for some FRAMEFORM values)."]
    #[inline(always)]
    pub const fn set_opcode(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
    }
}
impl Default for Cmd {
    #[inline(always)]
    fn default() -> Cmd {
        Cmd(0)
    }
}
impl core::fmt::Debug for Cmd {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cmd")
            .field("datalen", &self.datalen())
            .field("poll", &self.poll())
            .field("dout", &self.dout())
            .field("intlen", &self.intlen())
            .field("fieldform", &self.fieldform())
            .field("frameform", &self.frameform())
            .field("opcode", &self.opcode())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cmd {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Cmd {{ datalen: {=u16:?}, poll: {=bool:?}, dout: {:?}, intlen: {=u8:?}, fieldform: {:?}, frameform: {:?}, opcode: {=u8:?} }}" , self . datalen () , self . poll () , self . dout () , self . intlen () , self . fieldform () , self . frameform () , self . opcode ())
    }
}
#[doc = "SPIFI control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "This field contains the number of serial clock periods without the processor reading data in memory mode, which will cause the SPIFI hardware to terminate the command by driving the CS pin high and negating the CMD bit in the Status register. (This allows the flash memory to enter a lower-power state.) If the processor reads data from the flash region after a time-out, the command in the Memory Command Register is issued again."]
    #[must_use]
    #[inline(always)]
    pub const fn timeout(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "This field contains the number of serial clock periods without the processor reading data in memory mode, which will cause the SPIFI hardware to terminate the command by driving the CS pin high and negating the CMD bit in the Status register. (This allows the flash memory to enter a lower-power state.) If the processor reads data from the flash region after a time-out, the command in the Memory Command Register is issued again."]
    #[inline(always)]
    pub const fn set_timeout(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "This field controls the minimum CS high time, expressed as a number of serial clock periods minus one."]
    #[must_use]
    #[inline(always)]
    pub const fn cshigh(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x0f;
        val as u8
    }
    #[doc = "This field controls the minimum CS high time, expressed as a number of serial clock periods minus one."]
    #[inline(always)]
    pub const fn set_cshigh(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
    }
    #[doc = "This bit allows conditioning of memory mode prefetches based on the AHB HPROT (instruction/data) access information. A 1 in this register means that the SPIFI will not attempt a speculative prefetch when it encounters data accesses."]
    #[must_use]
    #[inline(always)]
    pub const fn d_prftch_dis(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "This bit allows conditioning of memory mode prefetches based on the AHB HPROT (instruction/data) access information. A 1 in this register means that the SPIFI will not attempt a speculative prefetch when it encounters data accesses."]
    #[inline(always)]
    pub const fn set_d_prftch_dis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "If this bit is 1 when a command ends, the SPIFI will assert its interrupt request output. See INTRQ in the status register for further details."]
    #[must_use]
    #[inline(always)]
    pub const fn inten(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "If this bit is 1 when a command ends, the SPIFI will assert its interrupt request output. See INTRQ in the status register for further details."]
    #[inline(always)]
    pub const fn set_inten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "SPI Mode 3 select."]
    #[must_use]
    #[inline(always)]
    pub const fn mode3(&self) -> super::vals::Mode3 {
        let val = (self.0 >> 23usize) & 0x01;
        super::vals::Mode3::from_bits(val as u8)
    }
    #[doc = "SPI Mode 3 select."]
    #[inline(always)]
    pub const fn set_mode3(&mut self, val: super::vals::Mode3) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val.to_bits() as u32) & 0x01) << 23usize);
    }
    #[doc = "Cache prefetching enable. The SPIFI includes an internal cache. A 1 in this bit disables prefetching of cache lines."]
    #[must_use]
    #[inline(always)]
    pub const fn prftch_dis(&self) -> super::vals::PrftchDis {
        let val = (self.0 >> 27usize) & 0x01;
        super::vals::PrftchDis::from_bits(val as u8)
    }
    #[doc = "Cache prefetching enable. The SPIFI includes an internal cache. A 1 in this bit disables prefetching of cache lines."]
    #[inline(always)]
    pub const fn set_prftch_dis(&mut self, val: super::vals::PrftchDis) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val.to_bits() as u32) & 0x01) << 27usize);
    }
    #[doc = "Select dual protocol."]
    #[must_use]
    #[inline(always)]
    pub const fn dual(&self) -> super::vals::Dual {
        let val = (self.0 >> 28usize) & 0x01;
        super::vals::Dual::from_bits(val as u8)
    }
    #[doc = "Select dual protocol."]
    #[inline(always)]
    pub const fn set_dual(&mut self, val: super::vals::Dual) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val.to_bits() as u32) & 0x01) << 28usize);
    }
    #[doc = "Select active clock edge for input data."]
    #[must_use]
    #[inline(always)]
    pub const fn rfclk(&self) -> super::vals::Rfclk {
        let val = (self.0 >> 29usize) & 0x01;
        super::vals::Rfclk::from_bits(val as u8)
    }
    #[doc = "Select active clock edge for input data."]
    #[inline(always)]
    pub const fn set_rfclk(&mut self, val: super::vals::Rfclk) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val.to_bits() as u32) & 0x01) << 29usize);
    }
    #[doc = "Feedback clock select."]
    #[must_use]
    #[inline(always)]
    pub const fn fbclk(&self) -> super::vals::Fbclk {
        let val = (self.0 >> 30usize) & 0x01;
        super::vals::Fbclk::from_bits(val as u8)
    }
    #[doc = "Feedback clock select."]
    #[inline(always)]
    pub const fn set_fbclk(&mut self, val: super::vals::Fbclk) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val.to_bits() as u32) & 0x01) << 30usize);
    }
    #[doc = "A 1 in this bit enables the DMA Request output from the SPIFI. Set this bit only when a DMA channel is used to transfer data in peripheral mode. Do not set this bit when a DMA channel is used for memory-to-memory transfers from the SPIFI memory area. DMAEN should only be used in Command mode."]
    #[must_use]
    #[inline(always)]
    pub const fn dmaen(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "A 1 in this bit enables the DMA Request output from the SPIFI. Set this bit only when a DMA channel is used to transfer data in peripheral mode. Do not set this bit when a DMA channel is used for memory-to-memory transfers from the SPIFI memory area. DMAEN should only be used in Command mode."]
    #[inline(always)]
    pub const fn set_dmaen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
            .field("timeout", &self.timeout())
            .field("cshigh", &self.cshigh())
            .field("d_prftch_dis", &self.d_prftch_dis())
            .field("inten", &self.inten())
            .field("mode3", &self.mode3())
            .field("prftch_dis", &self.prftch_dis())
            .field("dual", &self.dual())
            .field("rfclk", &self.rfclk())
            .field("fbclk", &self.fbclk())
            .field("dmaen", &self.dmaen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Ctrl {{ timeout: {=u16:?}, cshigh: {=u8:?}, d_prftch_dis: {=bool:?}, inten: {=bool:?}, mode3: {:?}, prftch_dis: {:?}, dual: {:?}, rfclk: {:?}, fbclk: {:?}, dmaen: {=bool:?} }}" , self . timeout () , self . cshigh () , self . d_prftch_dis () , self . inten () , self . mode3 () , self . prftch_dis () , self . dual () , self . rfclk () , self . fbclk () , self . dmaen ())
    }
}
#[doc = "SPIFI memory command register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mcmd(pub u32);
impl Mcmd {
    #[doc = "This bit should be written as 0."]
    #[must_use]
    #[inline(always)]
    pub const fn poll(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "This bit should be written as 0."]
    #[inline(always)]
    pub const fn set_poll(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "This bit should be written as 0."]
    #[must_use]
    #[inline(always)]
    pub const fn dout(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "This bit should be written as 0."]
    #[inline(always)]
    pub const fn set_dout(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "This field controls how many intermediate bytes precede the data. (Each such byte may require 8 or 2 SCK cycles, depending on whether the intermediate field is in serial, 2-bit, or 4-bit format.) Intermediate bytes are output by the SPIFI, and include post-address control information, dummy and delay bytes. See the description of the Intermediate Data register for the contents of such bytes."]
    #[must_use]
    #[inline(always)]
    pub const fn intlen(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x07;
        val as u8
    }
    #[doc = "This field controls how many intermediate bytes precede the data. (Each such byte may require 8 or 2 SCK cycles, depending on whether the intermediate field is in serial, 2-bit, or 4-bit format.) Intermediate bytes are output by the SPIFI, and include post-address control information, dummy and delay bytes. See the description of the Intermediate Data register for the contents of such bytes."]
    #[inline(always)]
    pub const fn set_intlen(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 16usize)) | (((val as u32) & 0x07) << 16usize);
    }
    #[doc = "This field controls how the fields of the command are sent."]
    #[must_use]
    #[inline(always)]
    pub const fn fieldform(&self) -> super::vals::McmdFieldform {
        let val = (self.0 >> 19usize) & 0x03;
        super::vals::McmdFieldform::from_bits(val as u8)
    }
    #[doc = "This field controls how the fields of the command are sent."]
    #[inline(always)]
    pub const fn set_fieldform(&mut self, val: super::vals::McmdFieldform) {
        self.0 = (self.0 & !(0x03 << 19usize)) | (((val.to_bits() as u32) & 0x03) << 19usize);
    }
    #[doc = "This field controls the opcode and address fields."]
    #[must_use]
    #[inline(always)]
    pub const fn frameform(&self) -> super::vals::McmdFrameform {
        let val = (self.0 >> 21usize) & 0x07;
        super::vals::McmdFrameform::from_bits(val as u8)
    }
    #[doc = "This field controls the opcode and address fields."]
    #[inline(always)]
    pub const fn set_frameform(&mut self, val: super::vals::McmdFrameform) {
        self.0 = (self.0 & !(0x07 << 21usize)) | (((val.to_bits() as u32) & 0x07) << 21usize);
    }
    #[doc = "The opcode of the command (not used for some FRAMEFORM values)."]
    #[must_use]
    #[inline(always)]
    pub const fn opcode(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0xff;
        val as u8
    }
    #[doc = "The opcode of the command (not used for some FRAMEFORM values)."]
    #[inline(always)]
    pub const fn set_opcode(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
    }
}
impl Default for Mcmd {
    #[inline(always)]
    fn default() -> Mcmd {
        Mcmd(0)
    }
}
impl core::fmt::Debug for Mcmd {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mcmd")
            .field("poll", &self.poll())
            .field("dout", &self.dout())
            .field("intlen", &self.intlen())
            .field("fieldform", &self.fieldform())
            .field("frameform", &self.frameform())
            .field("opcode", &self.opcode())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mcmd {
    fn format(&self, f: defmt::Formatter) {
        defmt :: write ! (f , "Mcmd {{ poll: {=bool:?}, dout: {=bool:?}, intlen: {=u8:?}, fieldform: {:?}, frameform: {:?}, opcode: {=u8:?} }}" , self . poll () , self . dout () , self . intlen () , self . fieldform () , self . frameform () , self . opcode ())
    }
}
#[doc = "SPIFI status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Stat(pub u32);
impl Stat {
    #[doc = "This bit is set when software successfully writes the Memory Command register, and is cleared by Reset or by writing a 1 to the RESET bit in this register."]
    #[must_use]
    #[inline(always)]
    pub const fn mcinit(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is set when software successfully writes the Memory Command register, and is cleared by Reset or by writing a 1 to the RESET bit in this register."]
    #[inline(always)]
    pub const fn set_mcinit(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "This bit is 1 when the Command register is written. It is cleared by a hardware reset, a write to the RESET bit in this register, or the deassertion of CS which indicates that the command has completed communication with the SPI Flash."]
    #[must_use]
    #[inline(always)]
    pub const fn cmd(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "This bit is 1 when the Command register is written. It is cleared by a hardware reset, a write to the RESET bit in this register, or the deassertion of CS which indicates that the command has completed communication with the SPI Flash."]
    #[inline(always)]
    pub const fn set_cmd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Write a 1 to this bit to abort a current command or memory mode. This bit is cleared when the hardware is ready for a new command to be written to the Command register."]
    #[must_use]
    #[inline(always)]
    pub const fn reset(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Write a 1 to this bit to abort a current command or memory mode. This bit is cleared when the hardware is ready for a new command to be written to the Command register."]
    #[inline(always)]
    pub const fn set_reset(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "This bit reflects the SPIFI interrupt request. Write a 1 to this bit to clear it. This bit is set when a CMD was previously 1 and has been cleared due to the deassertion of CS."]
    #[must_use]
    #[inline(always)]
    pub const fn intrq(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "This bit reflects the SPIFI interrupt request. Write a 1 to this bit to clear it. This bit is set when a CMD was previously 1 and has been cleared due to the deassertion of CS."]
    #[inline(always)]
    pub const fn set_intrq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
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
            .field("mcinit", &self.mcinit())
            .field("cmd", &self.cmd())
            .field("reset", &self.reset())
            .field("intrq", &self.intrq())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Stat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Stat {{ mcinit: {=bool:?}, cmd: {=bool:?}, reset: {=bool:?}, intrq: {=bool:?} }}",
            self.mcinit(),
            self.cmd(),
            self.reset(),
            self.intrq()
        )
    }
}
