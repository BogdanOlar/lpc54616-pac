#[doc = "LPC5411x Input multiplexing (INPUT MUX)."]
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
    #[doc = "Trigger select register for DMA channel."]
    #[inline(always)]
    pub const fn sct0_inmux(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::Sct0Inmux, crate::common::RW> {
        assert!(n < 7usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 4usize) as _) }
    }
    #[doc = "Pin interrupt select register."]
    #[inline(always)]
    pub const fn pintsel(self, n: usize) -> crate::common::Reg<regs::Pintsel, crate::common::RW> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xc0usize + n * 4usize) as _) }
    }
    #[doc = "Trigger select register for DMA channel."]
    #[inline(always)]
    pub const fn dma_itrig_inmux(
        self,
        n: usize,
    ) -> crate::common::Reg<regs::DmaItrigInmux, crate::common::RW> {
        assert!(n < 30usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xe0usize + n * 4usize) as _) }
    }
    #[doc = "DMA output trigger selection to become DMA trigger."]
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
    #[doc = "Selection for frequency measurement reference clock."]
    #[inline(always)]
    pub const fn freqmeas_ref(self) -> crate::common::Reg<regs::FreqmeasRef, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0180usize) as _) }
    }
    #[doc = "Selection for frequency measurement target clock."]
    #[inline(always)]
    pub const fn freqmeas_target(
        self,
    ) -> crate::common::Reg<regs::FreqmeasTarget, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0184usize) as _) }
    }
}
pub mod regs;
