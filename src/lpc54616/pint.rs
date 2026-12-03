#[doc = "Pin interrupts and pattern match engine."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pint {
    ptr: *mut u8,
}
unsafe impl Send for Pint {}
unsafe impl Sync for Pint {}
impl Pint {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Pin interrupt mode: edge or level sensitive."]
    #[inline(always)]
    pub const fn isel(self) -> crate::common::Reg<regs::Isel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Rising-edge interrupt enable (edge mode) or level interrupt enable (level mode).<br><br>**WARNING:** Change single bits with `sienr`/`cienr`: a `modify()` races with any other context changing another pin interrupt."]
    #[inline(always)]
    pub const fn ienr(self) -> crate::common::Reg<regs::Ienr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Set bits in ienr: write 1 to enable the rising-edge (edge mode) or level (level mode) interrupt."]
    #[inline(always)]
    pub const fn sienr(self) -> crate::common::Reg<regs::Ienr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Clear bits in ienr: write 1 to disable the rising-edge (edge mode) or level (level mode) interrupt."]
    #[inline(always)]
    pub const fn cienr(self) -> crate::common::Reg<regs::Ienr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Falling-edge interrupt enable (edge mode) or active level (level mode: true = HIGH).<br><br>**WARNING:** Change single bits with `sienf`/`cienf`: a `modify()` races with any other context changing another pin interrupt. In level mode, writing 1 to `ist` also toggles the bit here."]
    #[inline(always)]
    pub const fn ienf(self) -> crate::common::Reg<regs::Ienf, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Set bits in ienf: write 1 to enable the falling-edge interrupt (edge mode) or select active HIGH (level mode)."]
    #[inline(always)]
    pub const fn sienf(self) -> crate::common::Reg<regs::Ienf, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Clear bits in ienf: write 1 to disable the falling-edge interrupt (edge mode) or select active LOW (level mode)."]
    #[inline(always)]
    pub const fn cienf(self) -> crate::common::Reg<regs::Ienf, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Rising edge detected, whether the interrupt is enabled or not.<br><br>**WARNING:** Write 1 to clear, 0 has no effect: use `write()` with only the bits to clear, never `modify()`, which would also clear every other detected edge."]
    #[inline(always)]
    pub const fn rise(self) -> crate::common::Reg<regs::Rise, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Falling edge detected, whether the interrupt is enabled or not.<br><br>**WARNING:** Write 1 to clear, 0 has no effect: use `write()` with only the bits to clear, never `modify()`, which would also clear every other detected edge."]
    #[inline(always)]
    pub const fn fall(self) -> crate::common::Reg<regs::Fall, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Pin interrupt status: reads 1 while the interrupt is requested.<br><br>**WARNING:** Writing 1 clears both rise and fall of an edge-mode interrupt, but **toggles the active level** (ienf) of a level-mode one. Use `write()` with only the edge-mode bits to clear, never `modify()`."]
    #[inline(always)]
    pub const fn ist(self) -> crate::common::Reg<regs::Ist, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Pattern match control. Leave sel_pmatch and ena_rxev at 0 when the pattern match engine isn't used (saves power).<br><br>**WARNING:** Set up pmsrc and pmcfg before enabling, or spurious interrupts can fire. Clearing both sel_pmatch and ena_rxev erases the sticky edge history."]
    #[inline(always)]
    pub const fn pmctrl(self) -> crate::common::Reg<regs::Pmctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Pattern match bit slice sources.<br><br>**WARNING:** Any write, including a `modify()` of one slice, erases the sticky edge history of all slices."]
    #[inline(always)]
    pub const fn pmsrc(self) -> crate::common::Reg<regs::Pmsrc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Pattern match bit slice configuration.<br><br>**WARNING:** Any write, including a `modify()` of one slice, erases the sticky edge history of all slices."]
    #[inline(always)]
    pub const fn pmcfg(self) -> crate::common::Reg<regs::Pmcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
}
pub mod regs;
pub mod vals;
