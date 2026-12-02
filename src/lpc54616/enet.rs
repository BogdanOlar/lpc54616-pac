#[doc = "no description available."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DmaCh {
    ptr: *mut u8,
}
unsafe impl Send for DmaCh {}
unsafe impl Sync for DmaCh {}
impl DmaCh {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "DMA Channelx Control."]
    #[inline(always)]
    pub const fn dma_c_hx_ctrl(self) -> crate::common::Reg<regs::DmaCHxCtrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "DMA Channelx Transmit Control."]
    #[inline(always)]
    pub const fn dma_c_hx_tx_ctrl(
        self,
    ) -> crate::common::Reg<regs::DmaCHxTxCtrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "DMA Channelx Receive Control."]
    #[inline(always)]
    pub const fn dma_c_hx_rx_ctrl(
        self,
    ) -> crate::common::Reg<regs::DmaCHxRxCtrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn dma_c_hx_txdesc_list_addr(
        self,
    ) -> crate::common::Reg<regs::DmaCHxTxdescListAddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn dma_c_hx_rxdesc_list_addr(
        self,
    ) -> crate::common::Reg<regs::DmaCHxRxdescListAddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn dma_c_hx_txdesc_tail_ptr(
        self,
    ) -> crate::common::Reg<regs::DmaCHxTxdescTailPtr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn dma_c_hx_rxdesc_tail_ptr(
        self,
    ) -> crate::common::Reg<regs::DmaCHxRxdescTailPtr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn dma_c_hx_txdesc_ring_length(
        self,
    ) -> crate::common::Reg<regs::DmaCHxTxdescRingLength, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Channelx Rx descriptor Ring Length."]
    #[inline(always)]
    pub const fn dma_c_hx_rxdesc_ring_length(
        self,
    ) -> crate::common::Reg<regs::DmaCHxRxdescRingLength, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Channelx Interrupt Enable."]
    #[inline(always)]
    pub const fn dma_c_hx_int_en(self) -> crate::common::Reg<regs::DmaCHxIntEn, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "Receive Interrupt Watchdog Timer."]
    #[inline(always)]
    pub const fn dma_c_hx_rx_int_wdtimer(
        self,
    ) -> crate::common::Reg<regs::DmaCHxRxIntWdtimer, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Slot Function Control and Status."]
    #[inline(always)]
    pub const fn dma_c_hx_slot_func_ctrl_stat(
        self,
    ) -> crate::common::Reg<regs::DmaCHxSlotFuncCtrlStat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "Channelx Current Host Transmit descriptor."]
    #[inline(always)]
    pub const fn dma_c_hx_cur_hst_txdesc(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn dma_c_hx_cur_hst_rxdesc(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn dma_c_hx_cur_hst_txbuf(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "Channelx Current Application Receive Buffer Address."]
    #[inline(always)]
    pub const fn dma_c_hx_cur_hst_rxbuf(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "Channelx DMA status register."]
    #[inline(always)]
    pub const fn dma_c_hx_stat(self) -> crate::common::Reg<regs::DmaCHxStat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
}
#[doc = "LPC5460x Ethernet controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Enet {
    ptr: *mut u8,
}
unsafe impl Send for Enet {}
unsafe impl Sync for Enet {}
impl Enet {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "MAC configuration register."]
    #[inline(always)]
    pub const fn mac_config(self) -> crate::common::Reg<regs::MacConfig, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn mac_ext_config(self) -> crate::common::Reg<regs::MacExtConfig, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "MAC frame filter register."]
    #[inline(always)]
    pub const fn mac_frame_filter(
        self,
    ) -> crate::common::Reg<regs::MacFrameFilter, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "MAC watchdog Timeout register."]
    #[inline(always)]
    pub const fn mac_wd_timerout(
        self,
    ) -> crate::common::Reg<regs::MacWdTimerout, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "MAC vlan tag register."]
    #[inline(always)]
    pub const fn mac_vlan_tag(self) -> crate::common::Reg<regs::MacVlanTag, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "Transmit flow control register."]
    #[inline(always)]
    pub const fn mac_tx_flow_ctrl_q(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::MacTxFlowCtrlQ, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize + n * 4usize) as _) }
    }
    #[doc = "Receive flow control register."]
    #[inline(always)]
    pub const fn mac_rx_flow_ctrl(
        self,
    ) -> crate::common::Reg<regs::MacRxFlowCtrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x90usize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn mac_txq_prio_map(
        self,
    ) -> crate::common::Reg<regs::MacTxqPrioMap, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x98usize) as _) }
    }
    #[doc = "Receive Queue Control 0 register 0x0000."]
    #[inline(always)]
    pub const fn mac_rxq_ctrl0(self) -> crate::common::Reg<regs::MacRxqCtrl0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa0usize) as _) }
    }
    #[doc = "Receive Queue Control 0 register 0x0000."]
    #[inline(always)]
    pub const fn mac_rxq_ctrl1(self) -> crate::common::Reg<regs::MacRxqCtrl1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa4usize) as _) }
    }
    #[doc = "Receive Queue Control 0 register 0x0000."]
    #[inline(always)]
    pub const fn mac_rxq_ctrl2(self) -> crate::common::Reg<regs::MacRxqCtrl2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa8usize) as _) }
    }
    #[doc = "Interrupt status register 0x0000."]
    #[inline(always)]
    pub const fn mac_intr_stat(self) -> crate::common::Reg<regs::MacIntrStat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xb0usize) as _) }
    }
    #[doc = "Interrupt enable register 0x0000."]
    #[inline(always)]
    pub const fn mac_intr_en(self) -> crate::common::Reg<regs::MacIntrEn, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xb4usize) as _) }
    }
    #[doc = "Receive Transmit Status register."]
    #[inline(always)]
    pub const fn mac_rxtx_stat(self) -> crate::common::Reg<regs::MacRxtxStat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xb8usize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn mac_pmt_crtl_stat(
        self,
    ) -> crate::common::Reg<regs::MacPmtCrtlStat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xc0usize) as _) }
    }
    #[doc = "Remote wake-up frame filter."]
    #[inline(always)]
    pub const fn mac_rwake_frflt(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xc4usize) as _) }
    }
    #[doc = "LPI Control and Status Register."]
    #[inline(always)]
    pub const fn mac_lpi_ctrl_stat(
        self,
    ) -> crate::common::Reg<regs::MacLpiCtrlStat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xd0usize) as _) }
    }
    #[doc = "LPI Timers Control register."]
    #[inline(always)]
    pub const fn mac_lpi_timer_ctrl(
        self,
    ) -> crate::common::Reg<regs::MacLpiTimerCtrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xd4usize) as _) }
    }
    #[doc = "LPI entry Timer register."]
    #[inline(always)]
    pub const fn mac_lpi_entr_timr(
        self,
    ) -> crate::common::Reg<regs::MacLpiEntrTimr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xd8usize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn mac_1us_tic_countr(
        self,
    ) -> crate::common::Reg<regs::Mac1usTicCountr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xdcusize) as _) }
    }
    #[doc = "MAC version register."]
    #[inline(always)]
    pub const fn mac_version(self) -> crate::common::Reg<regs::MacVersion, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0110usize) as _) }
    }
    #[doc = "MAC debug register."]
    #[inline(always)]
    pub const fn mac_dbg(self) -> crate::common::Reg<regs::MacDbg, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0114usize) as _) }
    }
    #[doc = "MAC hardware feature register 0x0201."]
    #[inline(always)]
    pub const fn mac_hw_feat0(self) -> crate::common::Reg<regs::MacHwFeat0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x011cusize) as _) }
    }
    #[doc = "MAC hardware feature register 0x0201."]
    #[inline(always)]
    pub const fn mac_hw_feat1(self) -> crate::common::Reg<regs::MacHwFeat1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0120usize) as _) }
    }
    #[doc = "MAC hardware feature register 0x0201."]
    #[inline(always)]
    pub const fn mac_hw_feat2(self) -> crate::common::Reg<regs::MacHwFeat2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0124usize) as _) }
    }
    #[doc = "MIDO address Register."]
    #[inline(always)]
    pub const fn mac_mdio_addr(self) -> crate::common::Reg<regs::MacMdioAddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize) as _) }
    }
    #[doc = "MDIO Data register."]
    #[inline(always)]
    pub const fn mac_mdio_data(self) -> crate::common::Reg<regs::MacMdioData, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0204usize) as _) }
    }
    #[doc = "MAC address0 high register."]
    #[inline(always)]
    pub const fn mac_addr_high(self) -> crate::common::Reg<regs::MacAddrHigh, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0300usize) as _) }
    }
    #[doc = "MAC address0 low register."]
    #[inline(always)]
    pub const fn mac_addr_low(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0304usize) as _) }
    }
    #[doc = "Time stamp control register."]
    #[inline(always)]
    pub const fn mac_timestamp_ctrl(
        self,
    ) -> crate::common::Reg<regs::MacTimestampCtrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b00usize) as _) }
    }
    #[doc = "Sub-second increment register."]
    #[inline(always)]
    pub const fn mac_sub_scnd_incr(
        self,
    ) -> crate::common::Reg<regs::MacSubScndIncr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b04usize) as _) }
    }
    #[doc = "System time seconds register."]
    #[inline(always)]
    pub const fn mac_sys_time_scnd(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b08usize) as _) }
    }
    #[doc = "System time nanoseconds register."]
    #[inline(always)]
    pub const fn mac_sys_time_nscnd(
        self,
    ) -> crate::common::Reg<regs::MacSysTimeNscnd, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b0cusize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn mac_sys_time_scnd_upd(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b10usize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn mac_sys_time_nscnd_upd(
        self,
    ) -> crate::common::Reg<regs::MacSysTimeNscndUpd, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b14usize) as _) }
    }
    #[doc = "Time stamp addend register."]
    #[inline(always)]
    pub const fn mac_sys_timestmp_addend(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b18usize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn mac_sys_time_hword_scnd(
        self,
    ) -> crate::common::Reg<regs::MacSysTimeHwordScnd, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b1cusize) as _) }
    }
    #[doc = "Time stamp status register."]
    #[inline(always)]
    pub const fn mac_sys_timestmp_stat(
        self,
    ) -> crate::common::Reg<regs::MacSysTimestmpStat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b20usize) as _) }
    }
    #[doc = "Tx timestamp status nanoseconds."]
    #[inline(always)]
    pub const fn mac_tx_timestamp_status_nanoseconds(
        self,
    ) -> crate::common::Reg<regs::MacTxTimestampStatusNanoseconds, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b30usize) as _) }
    }
    #[doc = "Tx timestamp status seconds."]
    #[inline(always)]
    pub const fn mac_tx_timestamp_status_seconds(
        self,
    ) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b34usize) as _) }
    }
    #[doc = "Timestamp ingress correction."]
    #[inline(always)]
    pub const fn mac_timestamp_ingress_corr_nanosecond(
        self,
    ) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b58usize) as _) }
    }
    #[doc = "Timestamp egress correction."]
    #[inline(always)]
    pub const fn mac_timestamp_egress_corr_nanosecond(
        self,
    ) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b5cusize) as _) }
    }
    #[doc = "MTL Operation Mode Register."]
    #[inline(always)]
    pub const fn mtl_op_mode(self) -> crate::common::Reg<regs::MtlOpMode, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c00usize) as _) }
    }
    #[doc = "MTL Interrupt Status register."]
    #[inline(always)]
    pub const fn mtl_intr_stat(self) -> crate::common::Reg<regs::MtlIntrStat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c20usize) as _) }
    }
    #[doc = "MTL Receive Queue and DMA Channel Mapping register."]
    #[inline(always)]
    pub const fn mtl_rxq_dma_map(
        self,
    ) -> crate::common::Reg<regs::MtlRxqDmaMap, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c30usize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn mtl_queue(self, n: usize) -> MtlQueue {
        assert!(n < 2usize);
        unsafe { MtlQueue::from_ptr(self.ptr.wrapping_add(0x0d00usize + n * 64usize) as _) }
    }
    #[doc = "DMA mode register."]
    #[inline(always)]
    pub const fn dma_mode(self) -> crate::common::Reg<regs::DmaMode, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1000usize) as _) }
    }
    #[doc = "DMA System Bus mode."]
    #[inline(always)]
    pub const fn dma_sysbus_mode(
        self,
    ) -> crate::common::Reg<regs::DmaSysbusMode, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1004usize) as _) }
    }
    #[doc = "DMA Interrupt status."]
    #[inline(always)]
    pub const fn dma_intr_stat(self) -> crate::common::Reg<regs::DmaIntrStat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1008usize) as _) }
    }
    #[doc = "DMA Debug Status."]
    #[inline(always)]
    pub const fn dma_dbg_stat(self) -> crate::common::Reg<regs::DmaDbgStat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x100cusize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn dma_ch(self, n: usize) -> DmaCh {
        assert!(n < 2usize);
        unsafe { DmaCh::from_ptr(self.ptr.wrapping_add(0x1100usize + n * 128usize) as _) }
    }
}
#[doc = "no description available."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct MtlQueue {
    ptr: *mut u8,
}
unsafe impl Send for MtlQueue {}
unsafe impl Sync for MtlQueue {}
impl MtlQueue {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "MTL TxQx Operation Mode register."]
    #[inline(always)]
    pub const fn mtl_tx_qx_op_mode(
        self,
    ) -> crate::common::Reg<regs::MtlTxQxOpMode, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "MTL TxQx Underflow register."]
    #[inline(always)]
    pub const fn mtl_tx_qx_undrflw(
        self,
    ) -> crate::common::Reg<regs::MtlTxQxUndrflw, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "MTL TxQx Debug register."]
    #[inline(always)]
    pub const fn mtl_tx_qx_dbg(self) -> crate::common::Reg<regs::MtlTxQxDbg, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "MTL TxQx ETS control register, only TxQ1 support."]
    #[inline(always)]
    pub const fn mtl_tx_qx_ets_ctrl(
        self,
    ) -> crate::common::Reg<regs::MtlTxQxEtsCtrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "MTL TxQx ETS Status register."]
    #[inline(always)]
    pub const fn mtl_tx_qx_ets_stat(
        self,
    ) -> crate::common::Reg<regs::MtlTxQxEtsStat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn mtl_tx_qx_qntm_wght(
        self,
    ) -> crate::common::Reg<regs::MtlTxQxQntmWght, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "MTL TxQx SendSlopCredit register, only TxQ1 support."]
    #[inline(always)]
    pub const fn mtl_tx_qx_sndslp_crdt(
        self,
    ) -> crate::common::Reg<regs::MtlTxQxSndslpCrdt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "MTL TxQx hiCredit register, only TxQ1 support."]
    #[inline(always)]
    pub const fn mtl_tx_qx_hi_crdt(
        self,
    ) -> crate::common::Reg<regs::MtlTxQxHiCrdt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "MTL TxQx loCredit register, only TxQ1 support."]
    #[inline(always)]
    pub const fn mtl_tx_qx_lo_crdt(
        self,
    ) -> crate::common::Reg<regs::MtlTxQxLoCrdt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn mtl_tx_qx_intctrl_stat(
        self,
    ) -> crate::common::Reg<regs::MtlTxQxIntctrlStat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "MTL RxQx Operation Mode register."]
    #[inline(always)]
    pub const fn mtl_rx_qx_op_mode(
        self,
    ) -> crate::common::Reg<regs::MtlRxQxOpMode, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "MTL RxQx Missed Packet Overflow Counter register."]
    #[inline(always)]
    pub const fn mtl_rx_qx_misspkt_ovrflw_cnt(
        self,
    ) -> crate::common::Reg<regs::MtlRxQxMisspktOvrflwCnt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "MTL RxQx Debug register."]
    #[inline(always)]
    pub const fn mtl_rx_qx_dbg(self) -> crate::common::Reg<regs::MtlRxQxDbg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "MTL RxQx Control register."]
    #[inline(always)]
    pub const fn mtl_rx_qx_ctrl(self) -> crate::common::Reg<regs::MtlRxQxCtrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
}
pub mod regs;
