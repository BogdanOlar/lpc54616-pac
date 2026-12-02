#[doc = "LPC5460x System configuration (SYSCON)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Syscon {
    ptr: *mut u8,
}
unsafe impl Send for Syscon {}
unsafe impl Sync for Syscon {}
impl Syscon {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "AHB multilayer matrix priority control."]
    #[inline(always)]
    pub const fn ahbmatprio(self) -> crate::common::Reg<regs::Ahbmatprio, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "System tick counter calibration."]
    #[inline(always)]
    pub const fn systckcal(self) -> crate::common::Reg<regs::Systckcal, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "NMI Source Select."]
    #[inline(always)]
    pub const fn nmisrc(self) -> crate::common::Reg<regs::Nmisrc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "Asynchronous APB Control."]
    #[inline(always)]
    pub const fn asyncapbctrl(self) -> crate::common::Reg<regs::Asyncapbctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "POR captured value of port n."]
    #[inline(always)]
    pub const fn pioporcap(self, n: usize) -> crate::common::Reg<u32, crate::common::R> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xc0usize + n * 4usize) as _) }
    }
    #[doc = "Reset captured value of port n."]
    #[inline(always)]
    pub const fn piorescap(self, n: usize) -> crate::common::Reg<u32, crate::common::R> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xd0usize + n * 4usize) as _) }
    }
    #[doc = "Peripheral reset control 0. Prefer presetctrlset0 / presetctrlclr0: they change single bits without a read-modify-write."]
    #[inline(always)]
    pub const fn presetctrl0(self) -> crate::common::Reg<regs::Presetctrl0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize) as _) }
    }
    #[doc = "Peripheral reset control 1. Prefer presetctrlset1 / presetctrlclr1: they change single bits without a read-modify-write."]
    #[inline(always)]
    pub const fn presetctrl1(self) -> crate::common::Reg<regs::Presetctrl1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0104usize) as _) }
    }
    #[doc = "Peripheral reset control 2. Prefer presetctrlset2 / presetctrlclr2: they change single bits without a read-modify-write."]
    #[inline(always)]
    pub const fn presetctrl2(self) -> crate::common::Reg<regs::Presetctrl2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0108usize) as _) }
    }
    #[doc = "Set bits in PRESETCTRL0. Write 1 to set, 0 has no effect."]
    #[inline(always)]
    pub const fn presetctrlset0(self) -> crate::common::Reg<regs::Presetctrl0, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0120usize) as _) }
    }
    #[doc = "Set bits in PRESETCTRL1. Write 1 to set, 0 has no effect."]
    #[inline(always)]
    pub const fn presetctrlset1(self) -> crate::common::Reg<regs::Presetctrl1, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0124usize) as _) }
    }
    #[doc = "Set bits in PRESETCTRL2. Write 1 to set, 0 has no effect."]
    #[inline(always)]
    pub const fn presetctrlset2(self) -> crate::common::Reg<regs::Presetctrl2, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0128usize) as _) }
    }
    #[doc = "Clear bits in PRESETCTRL0. Write 1 to clear, 0 has no effect."]
    #[inline(always)]
    pub const fn presetctrlclr0(self) -> crate::common::Reg<regs::Presetctrl0, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0140usize) as _) }
    }
    #[doc = "Clear bits in PRESETCTRL1. Write 1 to clear, 0 has no effect."]
    #[inline(always)]
    pub const fn presetctrlclr1(self) -> crate::common::Reg<regs::Presetctrl1, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0144usize) as _) }
    }
    #[doc = "Clear bits in PRESETCTRL2. Write 1 to clear, 0 has no effect."]
    #[inline(always)]
    pub const fn presetctrlclr2(self) -> crate::common::Reg<regs::Presetctrl2, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0148usize) as _) }
    }
    #[doc = "System reset status register.<br><br>**WARNING:** Write 1 to clear, 0 has no effect: use `write()`, never `modify()`, which would also clear every other reset flag."]
    #[inline(always)]
    pub const fn sysrststat(self) -> crate::common::Reg<regs::Sysrststat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x01f0usize) as _) }
    }
    #[doc = "AHB clock control 0. Prefer ahbclkctrlset0 / ahbclkctrlclr0: they change single bits without a read-modify-write."]
    #[inline(always)]
    pub const fn ahbclkctrl0(self) -> crate::common::Reg<regs::Ahbclkctrl0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize) as _) }
    }
    #[doc = "AHB clock control 1. Prefer ahbclkctrlset1 / ahbclkctrlclr1: they change single bits without a read-modify-write."]
    #[inline(always)]
    pub const fn ahbclkctrl1(self) -> crate::common::Reg<regs::Ahbclkctrl1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0204usize) as _) }
    }
    #[doc = "AHB clock control 2. Prefer ahbclkctrlset2 / ahbclkctrlclr2: they change single bits without a read-modify-write."]
    #[inline(always)]
    pub const fn ahbclkctrl2(self) -> crate::common::Reg<regs::Ahbclkctrl2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0208usize) as _) }
    }
    #[doc = "Set bits in AHBCLKCTRL0. Write 1 to set, 0 has no effect."]
    #[inline(always)]
    pub const fn ahbclkctrlset0(self) -> crate::common::Reg<regs::Ahbclkctrl0, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0220usize) as _) }
    }
    #[doc = "Set bits in AHBCLKCTRL1. Write 1 to set, 0 has no effect."]
    #[inline(always)]
    pub const fn ahbclkctrlset1(self) -> crate::common::Reg<regs::Ahbclkctrl1, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0224usize) as _) }
    }
    #[doc = "Set bits in AHBCLKCTRL2. Write 1 to set, 0 has no effect."]
    #[inline(always)]
    pub const fn ahbclkctrlset2(self) -> crate::common::Reg<regs::Ahbclkctrl2, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0228usize) as _) }
    }
    #[doc = "Clear bits in AHBCLKCTRL0. Write 1 to clear, 0 has no effect."]
    #[inline(always)]
    pub const fn ahbclkctrlclr0(self) -> crate::common::Reg<regs::Ahbclkctrl0, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0240usize) as _) }
    }
    #[doc = "Clear bits in AHBCLKCTRL1. Write 1 to clear, 0 has no effect."]
    #[inline(always)]
    pub const fn ahbclkctrlclr1(self) -> crate::common::Reg<regs::Ahbclkctrl1, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0244usize) as _) }
    }
    #[doc = "Clear bits in AHBCLKCTRL2. Write 1 to clear, 0 has no effect."]
    #[inline(always)]
    pub const fn ahbclkctrlclr2(self) -> crate::common::Reg<regs::Ahbclkctrl2, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0248usize) as _) }
    }
    #[doc = "Main clock source select A."]
    #[inline(always)]
    pub const fn mainclksela(self) -> crate::common::Reg<regs::Mainclksela, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0280usize) as _) }
    }
    #[doc = "Main clock source select B."]
    #[inline(always)]
    pub const fn mainclkselb(self) -> crate::common::Reg<regs::Mainclkselb, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0284usize) as _) }
    }
    #[doc = "CLKOUT clock source select A."]
    #[inline(always)]
    pub const fn clkoutsela(self) -> crate::common::Reg<regs::Clkoutsela, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0288usize) as _) }
    }
    #[doc = "PLL clock source select."]
    #[inline(always)]
    pub const fn syspllclksel(self) -> crate::common::Reg<regs::Syspllclksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0290usize) as _) }
    }
    #[doc = "Audio PLL clock source select."]
    #[inline(always)]
    pub const fn audpllclksel(self) -> crate::common::Reg<regs::Audpllclksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0298usize) as _) }
    }
    #[doc = "SPIFI clock source select."]
    #[inline(always)]
    pub const fn spificlksel(self) -> crate::common::Reg<regs::Spificlksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02a0usize) as _) }
    }
    #[doc = "ADC clock source select."]
    #[inline(always)]
    pub const fn adcclksel(self) -> crate::common::Reg<regs::Adcclksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02a4usize) as _) }
    }
    #[doc = "USB0 clock source select."]
    #[inline(always)]
    pub const fn usb0clksel(self) -> crate::common::Reg<regs::Usb0clksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02a8usize) as _) }
    }
    #[doc = "USB1 clock source select."]
    #[inline(always)]
    pub const fn usb1clksel(self) -> crate::common::Reg<regs::Usb1clksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02acusize) as _) }
    }
    #[doc = "Flexcomm 0 clock source select."]
    #[inline(always)]
    pub const fn fclksel(self, n: usize) -> crate::common::Reg<regs::Fclksel, crate::common::RW> {
        assert!(n < 10usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02b0usize + n * 4usize) as _)
        }
    }
    #[doc = "MCLK clock source select."]
    #[inline(always)]
    pub const fn mclkclksel(self) -> crate::common::Reg<regs::Mclkclksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02e0usize) as _) }
    }
    #[doc = "Fractional Rate Generator clock source select."]
    #[inline(always)]
    pub const fn frgclksel(self) -> crate::common::Reg<regs::Frgclksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02e8usize) as _) }
    }
    #[doc = "Digital microphone (DMIC) subsystem clock select."]
    #[inline(always)]
    pub const fn dmicclksel(self) -> crate::common::Reg<regs::Dmicclksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02ecusize) as _) }
    }
    #[doc = "SCTimer/PWM clock source select."]
    #[inline(always)]
    pub const fn sctclksel(self) -> crate::common::Reg<regs::Sctclksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02f0usize) as _) }
    }
    #[doc = "LCD clock source select."]
    #[inline(always)]
    pub const fn lcdclksel(self) -> crate::common::Reg<regs::Lcdclksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02f4usize) as _) }
    }
    #[doc = "SDIO clock source select."]
    #[inline(always)]
    pub const fn sdioclksel(self) -> crate::common::Reg<regs::Sdioclksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x02f8usize) as _) }
    }
    #[doc = "SYSTICK clock divider."]
    #[inline(always)]
    pub const fn systickclkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0300usize) as _) }
    }
    #[doc = "ARM Trace clock divider."]
    #[inline(always)]
    pub const fn armtraceclkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0304usize) as _) }
    }
    #[doc = "MCAN0 clock divider."]
    #[inline(always)]
    pub const fn can0clkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0308usize) as _) }
    }
    #[doc = "MCAN1 clock divider."]
    #[inline(always)]
    pub const fn can1clkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x030cusize) as _) }
    }
    #[doc = "Smartcard0 clock divider."]
    #[inline(always)]
    pub const fn sc0clkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0310usize) as _) }
    }
    #[doc = "Smartcard1 clock divider."]
    #[inline(always)]
    pub const fn sc1clkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0314usize) as _) }
    }
    #[doc = "AHB clock divider."]
    #[inline(always)]
    pub const fn ahbclkdiv(self) -> crate::common::Reg<regs::Ahbclkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0380usize) as _) }
    }
    #[doc = "CLKOUT clock divider."]
    #[inline(always)]
    pub const fn clkoutdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0384usize) as _) }
    }
    #[doc = "FROHF clock divider."]
    #[inline(always)]
    pub const fn frohfclkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0388usize) as _) }
    }
    #[doc = "SPIFI clock divider."]
    #[inline(always)]
    pub const fn spificlkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0390usize) as _) }
    }
    #[doc = "ADC clock divider."]
    #[inline(always)]
    pub const fn adcclkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0394usize) as _) }
    }
    #[doc = "USB0 clock divider."]
    #[inline(always)]
    pub const fn usb0clkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0398usize) as _) }
    }
    #[doc = "USB1 clock divider."]
    #[inline(always)]
    pub const fn usb1clkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x039cusize) as _) }
    }
    #[doc = "Fractional rate divider."]
    #[inline(always)]
    pub const fn frgctrl(self) -> crate::common::Reg<regs::Frgctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03a0usize) as _) }
    }
    #[doc = "DMIC clock divider."]
    #[inline(always)]
    pub const fn dmicclkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03a8usize) as _) }
    }
    #[doc = "I2S MCLK clock divider."]
    #[inline(always)]
    pub const fn mclkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03acusize) as _) }
    }
    #[doc = "LCD clock divider."]
    #[inline(always)]
    pub const fn lcdclkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03b0usize) as _) }
    }
    #[doc = "SCT/PWM clock divider."]
    #[inline(always)]
    pub const fn sctclkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03b4usize) as _) }
    }
    #[doc = "EMC clock divider."]
    #[inline(always)]
    pub const fn emcclkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03b8usize) as _) }
    }
    #[doc = "SDIO clock divider."]
    #[inline(always)]
    pub const fn sdioclkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x03bcusize) as _) }
    }
    #[doc = "Flash wait states configuration."]
    #[inline(always)]
    pub const fn flashcfg(self) -> crate::common::Reg<regs::Flashcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0400usize) as _) }
    }
    #[doc = "USB0 clock control."]
    #[inline(always)]
    pub const fn usb0clkctrl(self) -> crate::common::Reg<regs::Usb0clkctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x040cusize) as _) }
    }
    #[doc = "USB0 clock status."]
    #[inline(always)]
    pub const fn usb0clkstat(self) -> crate::common::Reg<regs::Usb0clkstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0410usize) as _) }
    }
    #[doc = "Frequency measure register."]
    #[inline(always)]
    pub const fn freqmectrl(self) -> crate::common::Reg<regs::Freqmectrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0418usize) as _) }
    }
    #[doc = "MCLK input/output control."]
    #[inline(always)]
    pub const fn mclkio(self) -> crate::common::Reg<regs::Mclkio, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0420usize) as _) }
    }
    #[doc = "USB1 clock control."]
    #[inline(always)]
    pub const fn usb1clkctrl(self) -> crate::common::Reg<regs::Usb1clkctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0424usize) as _) }
    }
    #[doc = "USB1 clock status."]
    #[inline(always)]
    pub const fn usb1clkstat(self) -> crate::common::Reg<regs::Usb1clkstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0428usize) as _) }
    }
    #[doc = "EMC system control."]
    #[inline(always)]
    pub const fn emcsysctrl(self) -> crate::common::Reg<regs::Emcsysctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0444usize) as _) }
    }
    #[doc = "EMC clock delay control."]
    #[inline(always)]
    pub const fn emcdlyctrl(self) -> crate::common::Reg<regs::Emcdlyctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0448usize) as _) }
    }
    #[doc = "EMC delay chain calibration control."]
    #[inline(always)]
    pub const fn emcdlycal(self) -> crate::common::Reg<regs::Emcdlycal, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x044cusize) as _) }
    }
    #[doc = "Ethernet PHY Selection."]
    #[inline(always)]
    pub const fn ethphysel(self) -> crate::common::Reg<regs::Ethphysel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0450usize) as _) }
    }
    #[doc = "Ethernet SBD flow control."]
    #[inline(always)]
    pub const fn ethsbdctrl(self) -> crate::common::Reg<regs::Ethsbdctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0454usize) as _) }
    }
    #[doc = "SDIO CCLKIN phase and delay control."]
    #[inline(always)]
    pub const fn sdioclkctrl(self) -> crate::common::Reg<regs::Sdioclkctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0460usize) as _) }
    }
    #[doc = "FRO oscillator control.<br><br>**WARNING:** Boot code loads the factory trim into TRIM and FREQTRIM: use `modify()`, never `write()`, which would zero both."]
    #[inline(always)]
    pub const fn froctrl(self) -> crate::common::Reg<regs::Froctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0500usize) as _) }
    }
    #[doc = "System oscillator control."]
    #[inline(always)]
    pub const fn sysoscctrl(self) -> crate::common::Reg<regs::Sysoscctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0504usize) as _) }
    }
    #[doc = "Watchdog oscillator control."]
    #[inline(always)]
    pub const fn wdtoscctrl(self) -> crate::common::Reg<regs::Wdtoscctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0508usize) as _) }
    }
    #[doc = "RTC oscillator 32 kHz output control."]
    #[inline(always)]
    pub const fn rtcoscctrl(self) -> crate::common::Reg<regs::Rtcoscctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x050cusize) as _) }
    }
    #[doc = "USB PLL control."]
    #[inline(always)]
    pub const fn usbpllctrl(self) -> crate::common::Reg<regs::Usbpllctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x051cusize) as _) }
    }
    #[doc = "USB PLL status."]
    #[inline(always)]
    pub const fn usbpllstat(self) -> crate::common::Reg<regs::Usbpllstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0520usize) as _) }
    }
    #[doc = "System PLL control."]
    #[inline(always)]
    pub const fn syspllctrl(self) -> crate::common::Reg<regs::Syspllctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0580usize) as _) }
    }
    #[doc = "PLL status."]
    #[inline(always)]
    pub const fn syspllstat(self) -> crate::common::Reg<regs::Syspllstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0584usize) as _) }
    }
    #[doc = "PLL N divider."]
    #[inline(always)]
    pub const fn syspllndec(self) -> crate::common::Reg<regs::Syspllndec, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0588usize) as _) }
    }
    #[doc = "PLL P divider."]
    #[inline(always)]
    pub const fn syspllpdec(self) -> crate::common::Reg<regs::Syspllpdec, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x058cusize) as _) }
    }
    #[doc = "System PLL M divider."]
    #[inline(always)]
    pub const fn syspllmdec(self) -> crate::common::Reg<regs::Syspllmdec, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0590usize) as _) }
    }
    #[doc = "Audio PLL control."]
    #[inline(always)]
    pub const fn audpllctrl(self) -> crate::common::Reg<regs::Audpllctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05a0usize) as _) }
    }
    #[doc = "Audio PLL status."]
    #[inline(always)]
    pub const fn audpllstat(self) -> crate::common::Reg<regs::Audpllstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05a4usize) as _) }
    }
    #[doc = "Audio PLL N divider."]
    #[inline(always)]
    pub const fn audpllndec(self) -> crate::common::Reg<regs::Audpllndec, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05a8usize) as _) }
    }
    #[doc = "Audio PLL P divider."]
    #[inline(always)]
    pub const fn audpllpdec(self) -> crate::common::Reg<regs::Audpllpdec, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05acusize) as _) }
    }
    #[doc = "Audio PLL M divider."]
    #[inline(always)]
    pub const fn audpllmdec(self) -> crate::common::Reg<regs::Audpllmdec, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05b0usize) as _) }
    }
    #[doc = "Audio PLL fractional divider control."]
    #[inline(always)]
    pub const fn audpllfrac(self) -> crate::common::Reg<regs::Audpllfrac, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x05b4usize) as _) }
    }
    #[doc = "Sleep configuration register."]
    #[inline(always)]
    pub const fn pdsleepcfg0(self) -> crate::common::Reg<regs::Pdruncfg0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0600usize) as _) }
    }
    #[doc = "Sleep configuration register."]
    #[inline(always)]
    pub const fn pdsleepcfg1(self) -> crate::common::Reg<regs::Pdruncfg1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0604usize) as _) }
    }
    #[doc = "Power configuration register 0. Read-only in this PAC, although the hardware accepts writes: UM10912 says not to write it, because its reserved bits must keep their values. Use pdruncfgset0 / pdruncfgclr0."]
    #[inline(always)]
    pub const fn pdruncfg0(self) -> crate::common::Reg<regs::Pdruncfg0, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0610usize) as _) }
    }
    #[doc = "Power configuration register 1. Read-only in this PAC, although the hardware accepts writes: UM10912 says not to write it, because its reserved bits must keep their values. Use pdruncfgset1 / pdruncfgclr1."]
    #[inline(always)]
    pub const fn pdruncfg1(self) -> crate::common::Reg<regs::Pdruncfg1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0614usize) as _) }
    }
    #[doc = "Set bits in PDRUNCFG0 (power down). Write 1 to set, 0 has no effect."]
    #[inline(always)]
    pub const fn pdruncfgset0(self) -> crate::common::Reg<regs::Pdruncfg0, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0620usize) as _) }
    }
    #[doc = "Set bits in PDRUNCFG1 (power down). Write 1 to set, 0 has no effect."]
    #[inline(always)]
    pub const fn pdruncfgset1(self) -> crate::common::Reg<regs::Pdruncfg1, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0624usize) as _) }
    }
    #[doc = "Clear bits in PDRUNCFG0 (power up). Write 1 to clear, 0 has no effect."]
    #[inline(always)]
    pub const fn pdruncfgclr0(self) -> crate::common::Reg<regs::Pdruncfg0, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0630usize) as _) }
    }
    #[doc = "Clear bits in PDRUNCFG1 (power up). Write 1 to clear, 0 has no effect."]
    #[inline(always)]
    pub const fn pdruncfgclr1(self) -> crate::common::Reg<regs::Pdruncfg1, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0634usize) as _) }
    }
    #[doc = "Start logic 0 wake-up enable register. Prefer starterset0 / starterclr0: they change single bits without a read-modify-write."]
    #[inline(always)]
    pub const fn starter0(self) -> crate::common::Reg<regs::Starter0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0680usize) as _) }
    }
    #[doc = "Start logic 1 wake-up enable register. Prefer starterset1 / starterclr1: they change single bits without a read-modify-write."]
    #[inline(always)]
    pub const fn starter1(self) -> crate::common::Reg<regs::Starter1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0684usize) as _) }
    }
    #[doc = "Set bits in STARTER0. Write 1 to set, 0 has no effect."]
    #[inline(always)]
    pub const fn starterset0(self) -> crate::common::Reg<regs::Starter0, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06a0usize) as _) }
    }
    #[doc = "Set bits in STARTER1. Write 1 to set, 0 has no effect."]
    #[inline(always)]
    pub const fn starterset1(self) -> crate::common::Reg<regs::Starter1, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06a4usize) as _) }
    }
    #[doc = "Clear bits in STARTER0. Write 1 to clear, 0 has no effect."]
    #[inline(always)]
    pub const fn starterclr0(self) -> crate::common::Reg<regs::Starter0, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06c0usize) as _) }
    }
    #[doc = "Clear bits in STARTER1. Write 1 to clear, 0 has no effect."]
    #[inline(always)]
    pub const fn starterclr1(self) -> crate::common::Reg<regs::Starter1, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x06c4usize) as _) }
    }
    #[doc = "Configures special cases of hardware wake-up."]
    #[inline(always)]
    pub const fn hwwake(self) -> crate::common::Reg<regs::Hwwake, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0780usize) as _) }
    }
    #[doc = "Auto Clock-Gate Override Register."]
    #[inline(always)]
    pub const fn autocgor(self) -> crate::common::Reg<regs::Autocgor, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e04usize) as _) }
    }
    #[doc = "JTAG ID code register."]
    #[inline(always)]
    pub const fn jtagidcode(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ff4usize) as _) }
    }
    #[doc = "Part ID register."]
    #[inline(always)]
    pub const fn device_id0(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ff8usize) as _) }
    }
    #[doc = "Boot ROM and die revision register."]
    #[inline(always)]
    pub const fn device_id1(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ffcusize) as _) }
    }
    #[doc = "Brown-Out Detect control.<br><br>**WARNING:** BODRSTSTAT and BODINTSTAT are write-1-to-clear: a `modify()` that changes the BOD levels or enables also clears any pending BOD flag, unless it sets both fields to false."]
    #[inline(always)]
    pub const fn bodctrl(self) -> crate::common::Reg<regs::Bodctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0002_0044usize) as _) }
    }
}
pub mod regs;
pub mod vals;
