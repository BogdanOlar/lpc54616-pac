#[doc = "LPC5411x I/O pin configuration (IOCON)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Iocon {
    ptr: *mut u8,
}
unsafe impl Send for Iocon {}
unsafe impl Sync for Iocon {}
impl Iocon {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_0."]
    #[inline(always)]
    pub const fn pio00(self) -> crate::common::Reg<regs::Pio00, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_1."]
    #[inline(always)]
    pub const fn pio01(self) -> crate::common::Reg<regs::Pio01, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_2."]
    #[inline(always)]
    pub const fn pio02(self) -> crate::common::Reg<regs::Pio02, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_3."]
    #[inline(always)]
    pub const fn pio03(self) -> crate::common::Reg<regs::Pio03, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_4."]
    #[inline(always)]
    pub const fn pio04(self) -> crate::common::Reg<regs::Pio04, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_5."]
    #[inline(always)]
    pub const fn pio05(self) -> crate::common::Reg<regs::Pio05, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_6."]
    #[inline(always)]
    pub const fn pio06(self) -> crate::common::Reg<regs::Pio06, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_7."]
    #[inline(always)]
    pub const fn pio07(self) -> crate::common::Reg<regs::Pio07, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_8."]
    #[inline(always)]
    pub const fn pio08(self) -> crate::common::Reg<regs::Pio08, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_9."]
    #[inline(always)]
    pub const fn pio09(self) -> crate::common::Reg<regs::Pio09, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_10."]
    #[inline(always)]
    pub const fn pio010(self) -> crate::common::Reg<regs::Pio010, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_11."]
    #[inline(always)]
    pub const fn pio011(self) -> crate::common::Reg<regs::Pio011, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_12."]
    #[inline(always)]
    pub const fn pio012(self) -> crate::common::Reg<regs::Pio012, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_13."]
    #[inline(always)]
    pub const fn pio013(self) -> crate::common::Reg<regs::Pio013, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_14."]
    #[inline(always)]
    pub const fn pio014(self) -> crate::common::Reg<regs::Pio014, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_15."]
    #[inline(always)]
    pub const fn pio015(self) -> crate::common::Reg<regs::Pio015, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_16."]
    #[inline(always)]
    pub const fn pio016(self) -> crate::common::Reg<regs::Pio016, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_17."]
    #[inline(always)]
    pub const fn pio017(self) -> crate::common::Reg<regs::Pio017, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_18."]
    #[inline(always)]
    pub const fn pio018(self) -> crate::common::Reg<regs::Pio018, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_19."]
    #[inline(always)]
    pub const fn pio019(self) -> crate::common::Reg<regs::Pio019, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_20."]
    #[inline(always)]
    pub const fn pio020(self) -> crate::common::Reg<regs::Pio020, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_21."]
    #[inline(always)]
    pub const fn pio021(self) -> crate::common::Reg<regs::Pio021, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_22."]
    #[inline(always)]
    pub const fn pio022(self) -> crate::common::Reg<regs::Pio022, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_23."]
    #[inline(always)]
    pub const fn pio023(self) -> crate::common::Reg<regs::Pio023, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_24."]
    #[inline(always)]
    pub const fn pio024(self) -> crate::common::Reg<regs::Pio024, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_25."]
    #[inline(always)]
    pub const fn pio025(self) -> crate::common::Reg<regs::Pio025, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x64usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_26."]
    #[inline(always)]
    pub const fn pio026(self) -> crate::common::Reg<regs::Pio026, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_27."]
    #[inline(always)]
    pub const fn pio027(self) -> crate::common::Reg<regs::Pio027, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x6cusize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_28."]
    #[inline(always)]
    pub const fn pio028(self) -> crate::common::Reg<regs::Pio028, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_29."]
    #[inline(always)]
    pub const fn pio029(self) -> crate::common::Reg<regs::Pio029, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x74usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_30."]
    #[inline(always)]
    pub const fn pio030(self) -> crate::common::Reg<regs::Pio030, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x78usize) as _) }
    }
    #[doc = "Digital I/O control for port 0 pins PIO0_31."]
    #[inline(always)]
    pub const fn pio031(self) -> crate::common::Reg<regs::Pio031, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x7cusize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_0."]
    #[inline(always)]
    pub const fn pio10(self) -> crate::common::Reg<regs::Pio10, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_1."]
    #[inline(always)]
    pub const fn pio11(self) -> crate::common::Reg<regs::Pio11, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_2."]
    #[inline(always)]
    pub const fn pio12(self) -> crate::common::Reg<regs::Pio12, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x88usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_3."]
    #[inline(always)]
    pub const fn pio13(self) -> crate::common::Reg<regs::Pio13, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x8cusize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_4."]
    #[inline(always)]
    pub const fn pio14(self) -> crate::common::Reg<regs::Pio14, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x90usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_5."]
    #[inline(always)]
    pub const fn pio15(self) -> crate::common::Reg<regs::Pio15, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x94usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_6."]
    #[inline(always)]
    pub const fn pio16(self) -> crate::common::Reg<regs::Pio16, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x98usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_7."]
    #[inline(always)]
    pub const fn pio17(self) -> crate::common::Reg<regs::Pio17, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x9cusize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_8."]
    #[inline(always)]
    pub const fn pio18(self) -> crate::common::Reg<regs::Pio18, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa0usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_9."]
    #[inline(always)]
    pub const fn pio19(self) -> crate::common::Reg<regs::Pio19, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa4usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_10."]
    #[inline(always)]
    pub const fn pio110(self) -> crate::common::Reg<regs::Pio110, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa8usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_11."]
    #[inline(always)]
    pub const fn pio111(self) -> crate::common::Reg<regs::Pio111, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xacusize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_12."]
    #[inline(always)]
    pub const fn pio112(self) -> crate::common::Reg<regs::Pio112, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xb0usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_13."]
    #[inline(always)]
    pub const fn pio113(self) -> crate::common::Reg<regs::Pio113, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xb4usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_14."]
    #[inline(always)]
    pub const fn pio114(self) -> crate::common::Reg<regs::Pio114, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xb8usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_15."]
    #[inline(always)]
    pub const fn pio115(self) -> crate::common::Reg<regs::Pio115, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xbcusize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_16."]
    #[inline(always)]
    pub const fn pio116(self) -> crate::common::Reg<regs::Pio116, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xc0usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_17."]
    #[inline(always)]
    pub const fn pio117(self) -> crate::common::Reg<regs::Pio117, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xc4usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_18."]
    #[inline(always)]
    pub const fn pio118(self) -> crate::common::Reg<regs::Pio118, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xc8usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_19."]
    #[inline(always)]
    pub const fn pio119(self) -> crate::common::Reg<regs::Pio119, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xccusize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_20."]
    #[inline(always)]
    pub const fn pio120(self) -> crate::common::Reg<regs::Pio120, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xd0usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_21."]
    #[inline(always)]
    pub const fn pio121(self) -> crate::common::Reg<regs::Pio121, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xd4usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_22."]
    #[inline(always)]
    pub const fn pio122(self) -> crate::common::Reg<regs::Pio122, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xd8usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_23."]
    #[inline(always)]
    pub const fn pio123(self) -> crate::common::Reg<regs::Pio123, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xdcusize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_24."]
    #[inline(always)]
    pub const fn pio124(self) -> crate::common::Reg<regs::Pio124, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xe0usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_25."]
    #[inline(always)]
    pub const fn pio125(self) -> crate::common::Reg<regs::Pio125, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xe4usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_26."]
    #[inline(always)]
    pub const fn pio126(self) -> crate::common::Reg<regs::Pio126, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xe8usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_27."]
    #[inline(always)]
    pub const fn pio127(self) -> crate::common::Reg<regs::Pio127, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xecusize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_28."]
    #[inline(always)]
    pub const fn pio128(self) -> crate::common::Reg<regs::Pio128, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf0usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_29."]
    #[inline(always)]
    pub const fn pio129(self) -> crate::common::Reg<regs::Pio129, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf4usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_30."]
    #[inline(always)]
    pub const fn pio130(self) -> crate::common::Reg<regs::Pio130, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf8usize) as _) }
    }
    #[doc = "Digital I/O control for port 1 pins PIO1_31."]
    #[inline(always)]
    pub const fn pio131(self) -> crate::common::Reg<regs::Pio131, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xfcusize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_0."]
    #[inline(always)]
    pub const fn pio20(self) -> crate::common::Reg<regs::Pio20, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_1."]
    #[inline(always)]
    pub const fn pio21(self) -> crate::common::Reg<regs::Pio21, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0104usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_2."]
    #[inline(always)]
    pub const fn pio22(self) -> crate::common::Reg<regs::Pio22, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0108usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_3."]
    #[inline(always)]
    pub const fn pio23(self) -> crate::common::Reg<regs::Pio23, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x010cusize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_4."]
    #[inline(always)]
    pub const fn pio24(self) -> crate::common::Reg<regs::Pio24, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0110usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_5."]
    #[inline(always)]
    pub const fn pio25(self) -> crate::common::Reg<regs::Pio25, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0114usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_6."]
    #[inline(always)]
    pub const fn pio26(self) -> crate::common::Reg<regs::Pio26, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0118usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_7."]
    #[inline(always)]
    pub const fn pio27(self) -> crate::common::Reg<regs::Pio27, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x011cusize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_8."]
    #[inline(always)]
    pub const fn pio28(self) -> crate::common::Reg<regs::Pio28, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0120usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_9."]
    #[inline(always)]
    pub const fn pio29(self) -> crate::common::Reg<regs::Pio29, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0124usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_10."]
    #[inline(always)]
    pub const fn pio210(self) -> crate::common::Reg<regs::Pio210, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0128usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_11."]
    #[inline(always)]
    pub const fn pio211(self) -> crate::common::Reg<regs::Pio211, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x012cusize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_12."]
    #[inline(always)]
    pub const fn pio212(self) -> crate::common::Reg<regs::Pio212, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0130usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_13."]
    #[inline(always)]
    pub const fn pio213(self) -> crate::common::Reg<regs::Pio213, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0134usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_14."]
    #[inline(always)]
    pub const fn pio214(self) -> crate::common::Reg<regs::Pio214, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0138usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_15."]
    #[inline(always)]
    pub const fn pio215(self) -> crate::common::Reg<regs::Pio215, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x013cusize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_16."]
    #[inline(always)]
    pub const fn pio216(self) -> crate::common::Reg<regs::Pio216, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0140usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_17."]
    #[inline(always)]
    pub const fn pio217(self) -> crate::common::Reg<regs::Pio217, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0144usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_18."]
    #[inline(always)]
    pub const fn pio218(self) -> crate::common::Reg<regs::Pio218, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0148usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_19."]
    #[inline(always)]
    pub const fn pio219(self) -> crate::common::Reg<regs::Pio219, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x014cusize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_20."]
    #[inline(always)]
    pub const fn pio220(self) -> crate::common::Reg<regs::Pio220, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0150usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_21."]
    #[inline(always)]
    pub const fn pio221(self) -> crate::common::Reg<regs::Pio221, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0154usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_22."]
    #[inline(always)]
    pub const fn pio222(self) -> crate::common::Reg<regs::Pio222, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0158usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_23."]
    #[inline(always)]
    pub const fn pio223(self) -> crate::common::Reg<regs::Pio223, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x015cusize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_24."]
    #[inline(always)]
    pub const fn pio224(self) -> crate::common::Reg<regs::Pio224, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0160usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_25."]
    #[inline(always)]
    pub const fn pio225(self) -> crate::common::Reg<regs::Pio225, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0164usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_26."]
    #[inline(always)]
    pub const fn pio226(self) -> crate::common::Reg<regs::Pio226, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0168usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_27."]
    #[inline(always)]
    pub const fn pio227(self) -> crate::common::Reg<regs::Pio227, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x016cusize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_28."]
    #[inline(always)]
    pub const fn pio228(self) -> crate::common::Reg<regs::Pio228, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0170usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_29."]
    #[inline(always)]
    pub const fn pio229(self) -> crate::common::Reg<regs::Pio229, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0174usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_30."]
    #[inline(always)]
    pub const fn pio230(self) -> crate::common::Reg<regs::Pio230, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0178usize) as _) }
    }
    #[doc = "Digital I/O control for port 2 pins PIO2_31."]
    #[inline(always)]
    pub const fn pio231(self) -> crate::common::Reg<regs::Pio231, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x017cusize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_0."]
    #[inline(always)]
    pub const fn pio30(self) -> crate::common::Reg<regs::Pio30, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0180usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_1."]
    #[inline(always)]
    pub const fn pio31(self) -> crate::common::Reg<regs::Pio31, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0184usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_2."]
    #[inline(always)]
    pub const fn pio32(self) -> crate::common::Reg<regs::Pio32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0188usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_3."]
    #[inline(always)]
    pub const fn pio33(self) -> crate::common::Reg<regs::Pio33, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x018cusize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_4."]
    #[inline(always)]
    pub const fn pio34(self) -> crate::common::Reg<regs::Pio34, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0190usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_5."]
    #[inline(always)]
    pub const fn pio35(self) -> crate::common::Reg<regs::Pio35, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0194usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_6."]
    #[inline(always)]
    pub const fn pio36(self) -> crate::common::Reg<regs::Pio36, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0198usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_7."]
    #[inline(always)]
    pub const fn pio37(self) -> crate::common::Reg<regs::Pio37, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x019cusize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_8."]
    #[inline(always)]
    pub const fn pio38(self) -> crate::common::Reg<regs::Pio38, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01a0usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_9."]
    #[inline(always)]
    pub const fn pio39(self) -> crate::common::Reg<regs::Pio39, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01a4usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_10."]
    #[inline(always)]
    pub const fn pio310(self) -> crate::common::Reg<regs::Pio310, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01a8usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_11."]
    #[inline(always)]
    pub const fn pio311(self) -> crate::common::Reg<regs::Pio311, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01acusize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_12."]
    #[inline(always)]
    pub const fn pio312(self) -> crate::common::Reg<regs::Pio312, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01b0usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_13."]
    #[inline(always)]
    pub const fn pio313(self) -> crate::common::Reg<regs::Pio313, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01b4usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_14."]
    #[inline(always)]
    pub const fn pio314(self) -> crate::common::Reg<regs::Pio314, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01b8usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_15."]
    #[inline(always)]
    pub const fn pio315(self) -> crate::common::Reg<regs::Pio315, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01bcusize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_16."]
    #[inline(always)]
    pub const fn pio316(self) -> crate::common::Reg<regs::Pio316, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01c0usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_17."]
    #[inline(always)]
    pub const fn pio317(self) -> crate::common::Reg<regs::Pio317, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01c4usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_18."]
    #[inline(always)]
    pub const fn pio318(self) -> crate::common::Reg<regs::Pio318, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01c8usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_19."]
    #[inline(always)]
    pub const fn pio319(self) -> crate::common::Reg<regs::Pio319, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01ccusize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_20."]
    #[inline(always)]
    pub const fn pio320(self) -> crate::common::Reg<regs::Pio320, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01d0usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_21."]
    #[inline(always)]
    pub const fn pio321(self) -> crate::common::Reg<regs::Pio321, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01d4usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_22."]
    #[inline(always)]
    pub const fn pio322(self) -> crate::common::Reg<regs::Pio322, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01d8usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_23."]
    #[inline(always)]
    pub const fn pio323(self) -> crate::common::Reg<regs::Pio323, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01dcusize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_24."]
    #[inline(always)]
    pub const fn pio324(self) -> crate::common::Reg<regs::Pio324, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01e0usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_25."]
    #[inline(always)]
    pub const fn pio325(self) -> crate::common::Reg<regs::Pio325, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01e4usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_26."]
    #[inline(always)]
    pub const fn pio326(self) -> crate::common::Reg<regs::Pio326, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01e8usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_27."]
    #[inline(always)]
    pub const fn pio327(self) -> crate::common::Reg<regs::Pio327, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01ecusize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_28."]
    #[inline(always)]
    pub const fn pio328(self) -> crate::common::Reg<regs::Pio328, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01f0usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_29."]
    #[inline(always)]
    pub const fn pio329(self) -> crate::common::Reg<regs::Pio329, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01f4usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_30."]
    #[inline(always)]
    pub const fn pio330(self) -> crate::common::Reg<regs::Pio330, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01f8usize) as _) }
    }
    #[doc = "Digital I/O control for port 3 pins PIO3_31."]
    #[inline(always)]
    pub const fn pio331(self) -> crate::common::Reg<regs::Pio331, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01fcusize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_0."]
    #[inline(always)]
    pub const fn pio40(self) -> crate::common::Reg<regs::Pio40, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_1."]
    #[inline(always)]
    pub const fn pio41(self) -> crate::common::Reg<regs::Pio41, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0204usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_2."]
    #[inline(always)]
    pub const fn pio42(self) -> crate::common::Reg<regs::Pio42, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0208usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_3."]
    #[inline(always)]
    pub const fn pio43(self) -> crate::common::Reg<regs::Pio43, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x020cusize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_4."]
    #[inline(always)]
    pub const fn pio44(self) -> crate::common::Reg<regs::Pio44, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0210usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_5."]
    #[inline(always)]
    pub const fn pio45(self) -> crate::common::Reg<regs::Pio45, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0214usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_6."]
    #[inline(always)]
    pub const fn pio46(self) -> crate::common::Reg<regs::Pio46, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0218usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_7."]
    #[inline(always)]
    pub const fn pio47(self) -> crate::common::Reg<regs::Pio47, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x021cusize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_8."]
    #[inline(always)]
    pub const fn pio48(self) -> crate::common::Reg<regs::Pio48, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0220usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_9."]
    #[inline(always)]
    pub const fn pio49(self) -> crate::common::Reg<regs::Pio49, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0224usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_10."]
    #[inline(always)]
    pub const fn pio410(self) -> crate::common::Reg<regs::Pio410, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0228usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_11."]
    #[inline(always)]
    pub const fn pio411(self) -> crate::common::Reg<regs::Pio411, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x022cusize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_12."]
    #[inline(always)]
    pub const fn pio412(self) -> crate::common::Reg<regs::Pio412, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0230usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_13."]
    #[inline(always)]
    pub const fn pio413(self) -> crate::common::Reg<regs::Pio413, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0234usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_14."]
    #[inline(always)]
    pub const fn pio414(self) -> crate::common::Reg<regs::Pio414, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0238usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_15."]
    #[inline(always)]
    pub const fn pio415(self) -> crate::common::Reg<regs::Pio415, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x023cusize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_16."]
    #[inline(always)]
    pub const fn pio416(self) -> crate::common::Reg<regs::Pio416, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0240usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_17."]
    #[inline(always)]
    pub const fn pio417(self) -> crate::common::Reg<regs::Pio417, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0244usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_18."]
    #[inline(always)]
    pub const fn pio418(self) -> crate::common::Reg<regs::Pio418, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0248usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_19."]
    #[inline(always)]
    pub const fn pio419(self) -> crate::common::Reg<regs::Pio419, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x024cusize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_20."]
    #[inline(always)]
    pub const fn pio420(self) -> crate::common::Reg<regs::Pio420, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0250usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_21."]
    #[inline(always)]
    pub const fn pio421(self) -> crate::common::Reg<regs::Pio421, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0254usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_22."]
    #[inline(always)]
    pub const fn pio422(self) -> crate::common::Reg<regs::Pio422, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0258usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_23."]
    #[inline(always)]
    pub const fn pio423(self) -> crate::common::Reg<regs::Pio423, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x025cusize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_24."]
    #[inline(always)]
    pub const fn pio424(self) -> crate::common::Reg<regs::Pio424, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0260usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_25."]
    #[inline(always)]
    pub const fn pio425(self) -> crate::common::Reg<regs::Pio425, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0264usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_26."]
    #[inline(always)]
    pub const fn pio426(self) -> crate::common::Reg<regs::Pio426, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0268usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_27."]
    #[inline(always)]
    pub const fn pio427(self) -> crate::common::Reg<regs::Pio427, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x026cusize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_28."]
    #[inline(always)]
    pub const fn pio428(self) -> crate::common::Reg<regs::Pio428, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0270usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_29."]
    #[inline(always)]
    pub const fn pio429(self) -> crate::common::Reg<regs::Pio429, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0274usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_30."]
    #[inline(always)]
    pub const fn pio430(self) -> crate::common::Reg<regs::Pio430, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0278usize) as _) }
    }
    #[doc = "Digital I/O control for port 4 pins PIO4_31."]
    #[inline(always)]
    pub const fn pio431(self) -> crate::common::Reg<regs::Pio431, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x027cusize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_0."]
    #[inline(always)]
    pub const fn pio50(self) -> crate::common::Reg<regs::Pio50, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0280usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_1."]
    #[inline(always)]
    pub const fn pio51(self) -> crate::common::Reg<regs::Pio51, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0284usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_2."]
    #[inline(always)]
    pub const fn pio52(self) -> crate::common::Reg<regs::Pio52, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0288usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_3."]
    #[inline(always)]
    pub const fn pio53(self) -> crate::common::Reg<regs::Pio53, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x028cusize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_4."]
    #[inline(always)]
    pub const fn pio54(self) -> crate::common::Reg<regs::Pio54, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0290usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_5."]
    #[inline(always)]
    pub const fn pio55(self) -> crate::common::Reg<regs::Pio55, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0294usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_6."]
    #[inline(always)]
    pub const fn pio56(self) -> crate::common::Reg<regs::Pio56, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0298usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_7."]
    #[inline(always)]
    pub const fn pio57(self) -> crate::common::Reg<regs::Pio57, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x029cusize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_8."]
    #[inline(always)]
    pub const fn pio58(self) -> crate::common::Reg<regs::Pio58, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02a0usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_9."]
    #[inline(always)]
    pub const fn pio59(self) -> crate::common::Reg<regs::Pio59, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02a4usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_10."]
    #[inline(always)]
    pub const fn pio510(self) -> crate::common::Reg<regs::Pio510, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02a8usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_11."]
    #[inline(always)]
    pub const fn pio511(self) -> crate::common::Reg<regs::Pio511, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02acusize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_12."]
    #[inline(always)]
    pub const fn pio512(self) -> crate::common::Reg<regs::Pio512, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02b0usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_13."]
    #[inline(always)]
    pub const fn pio513(self) -> crate::common::Reg<regs::Pio513, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02b4usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_14."]
    #[inline(always)]
    pub const fn pio514(self) -> crate::common::Reg<regs::Pio514, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02b8usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_15."]
    #[inline(always)]
    pub const fn pio515(self) -> crate::common::Reg<regs::Pio515, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02bcusize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_16."]
    #[inline(always)]
    pub const fn pio516(self) -> crate::common::Reg<regs::Pio516, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02c0usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_17."]
    #[inline(always)]
    pub const fn pio517(self) -> crate::common::Reg<regs::Pio517, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02c4usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_18."]
    #[inline(always)]
    pub const fn pio518(self) -> crate::common::Reg<regs::Pio518, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02c8usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_19."]
    #[inline(always)]
    pub const fn pio519(self) -> crate::common::Reg<regs::Pio519, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02ccusize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_20."]
    #[inline(always)]
    pub const fn pio520(self) -> crate::common::Reg<regs::Pio520, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02d0usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_21."]
    #[inline(always)]
    pub const fn pio521(self) -> crate::common::Reg<regs::Pio521, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02d4usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_22."]
    #[inline(always)]
    pub const fn pio522(self) -> crate::common::Reg<regs::Pio522, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02d8usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_23."]
    #[inline(always)]
    pub const fn pio523(self) -> crate::common::Reg<regs::Pio523, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02dcusize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_24."]
    #[inline(always)]
    pub const fn pio524(self) -> crate::common::Reg<regs::Pio524, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02e0usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_25."]
    #[inline(always)]
    pub const fn pio525(self) -> crate::common::Reg<regs::Pio525, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02e4usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_26."]
    #[inline(always)]
    pub const fn pio526(self) -> crate::common::Reg<regs::Pio526, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02e8usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_27."]
    #[inline(always)]
    pub const fn pio527(self) -> crate::common::Reg<regs::Pio527, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02ecusize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_28."]
    #[inline(always)]
    pub const fn pio528(self) -> crate::common::Reg<regs::Pio528, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02f0usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_29."]
    #[inline(always)]
    pub const fn pio529(self) -> crate::common::Reg<regs::Pio529, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02f4usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_30."]
    #[inline(always)]
    pub const fn pio530(self) -> crate::common::Reg<regs::Pio530, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02f8usize) as _) }
    }
    #[doc = "Digital I/O control for port 5 pins PIO5_31."]
    #[inline(always)]
    pub const fn pio531(self) -> crate::common::Reg<regs::Pio531, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02fcusize) as _) }
    }
}
pub mod regs;
pub mod vals;
