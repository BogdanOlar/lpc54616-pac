#[doc = "Core voltage regulators (VD1..VD6). Not in UM10912 or the SVD: layout from the NXP SDK (fsl_power.c). No clock gate."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Power {
    ptr: *mut u8,
}
unsafe impl Send for Power {}
unsafe impl Sync for Power {}
impl Power {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Voltage of domain VD(n+1), n = 0..5 (vdctrl(0) = VD1).<br><br>**WARNING:** Undocumented by NXP outside the SDK. Raise the voltages before raising the system clock and lower them only after lowering it. SDK tables (VD1..VD6): up to 100 MHz 1.20/1.25/1.20/1.20/1.20/1.20 V, up to 180 MHz 1.30/1.25/1.20/1.30/1.20/1.20 V, above 1.40/1.25/1.20/1.40/1.20/1.20 V (LPC54616: 180 MHz max)."]
    #[inline(always)]
    pub const fn vdctrl(self, n: usize) -> crate::common::Reg<regs::Vdctrl, crate::common::RW> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 4usize) as _) }
    }
    #[doc = "Low-power voltage control, used in deep sleep. Fields undocumented: the SDK writes 0x136 before entering deep sleep; it reads 0x13E after reset."]
    #[inline(always)]
    pub const fn lpctrl(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "Power switch acknowledge: a bank's bit is set once it is powered. After clearing a memory bank's PDRUNCFG0 power-down bit, wait for its bit here before using it (the SDK does this when it powers several banks on at once)."]
    #[inline(always)]
    pub const fn pwrswack(self) -> crate::common::Reg<regs::Pwrswack, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "Voltage domain status. After powering VD3 (system PLL) or VD5 (USB PHYs) in PDRUNCFG0, wait for vd_ok_load(2) / vd_ok_load(4) before using them (SDK POWER_SetPLL/POWER_SetUsbPhy)."]
    #[inline(always)]
    pub const fn mreg_vdok(self) -> crate::common::Reg<regs::MregVdok, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
}
pub mod regs;
pub mod vals;
