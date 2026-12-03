#[doc = "Input multiplexing."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Inputmux {
    ptr: *mut u8,
}
unsafe impl Send for Inputmux {}
unsafe impl Sync for Inputmux {}
impl Inputmux {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Source of SCT0 input n (0 to 6; input 7 is the SCT async PLL clock)."]
    #[inline(always)]
    pub const fn sct0_inmux(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::Sct0Inmux, crate::common::RW> {
        assert!(n < 7usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 4usize) as _) }
    }
    #[doc = "Pin of pin interrupt / pattern match input n (0 to 7). The pin needn't be GPIO in IOCON (the input bypasses the function select), but must not be in analog mode (iocon digimode)."]
    #[inline(always)]
    pub const fn pintsel(self, n: usize) -> crate::common::Reg<regs::Pintsel, crate::common::RW> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xc0usize + n * 4usize) as _) }
    }
    #[doc = "Trigger input of DMA channel n (0 to 29)."]
    #[inline(always)]
    pub const fn dma_itrig_inmux(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::DmaItrigInmux, crate::common::RW> {
        assert!(n < 30usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xe0usize + n * 4usize) as _) }
    }
    #[doc = "DMA output trigger feedback n (0 to 3): selects the DMA channel whose trigger output becomes DmaTrigger::Otrig(n)."]
    #[inline(always)]
    pub const fn dma_otrig_inmux(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::DmaOtrigInmux, crate::common::RW> {
        assert!(n < 4usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0160usize + n * 4usize) as _)
        }
    }
    #[doc = "Reference clock of the frequency measure function (syscon freqmectrl)."]
    #[inline(always)]
    pub const fn freqmeas_ref(self) -> crate::common::Reg<regs::Freqmeas, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0180usize) as _) }
    }
    #[doc = "Target clock of the frequency measure function (syscon freqmectrl)."]
    #[inline(always)]
    pub const fn freqmeas_target(self) -> crate::common::Reg<regs::Freqmeas, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0184usize) as _) }
    }
}
pub mod regs;
pub mod vals;
