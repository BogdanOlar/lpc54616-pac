#[doc = "no description available."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dynamic {
    ptr: *mut u8,
}
unsafe impl Send for Dynamic {}
unsafe impl Sync for Dynamic {}
impl Dynamic {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Configuration information for EMC_DYCSx."]
    #[inline(always)]
    pub const fn dynamicconfig(self) -> crate::common::Reg<regs::Dynamicconfig, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "RAS and CAS latencies for EMC_DYCSx."]
    #[inline(always)]
    pub const fn dynamicrascas(self) -> crate::common::Reg<regs::Dynamicrascas, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
}
#[doc = "LPC5460x External Memory Controller (EMC)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Emc {
    ptr: *mut u8,
}
unsafe impl Send for Emc {}
unsafe impl Sync for Emc {}
impl Emc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Controls operation of the memory controller."]
    #[inline(always)]
    pub const fn control(self) -> crate::common::Reg<regs::Control, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Provides EMC status information."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Configures operation of the memory controller."]
    #[inline(always)]
    pub const fn config(self) -> crate::common::Reg<regs::Config, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Controls dynamic memory operation."]
    #[inline(always)]
    pub const fn dynamiccontrol(
        self,
    ) -> crate::common::Reg<regs::Dynamiccontrol, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Configures dynamic memory refresh."]
    #[inline(always)]
    pub const fn dynamicrefresh(
        self,
    ) -> crate::common::Reg<regs::Dynamicrefresh, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Configures dynamic memory read strategy."]
    #[inline(always)]
    pub const fn dynamicreadconfig(
        self,
    ) -> crate::common::Reg<regs::Dynamicreadconfig, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Precharge command period."]
    #[inline(always)]
    pub const fn dynamicrp(self) -> crate::common::Reg<regs::Dynamicrp, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Active to precharge command period."]
    #[inline(always)]
    pub const fn dynamicras(self) -> crate::common::Reg<regs::Dynamicras, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "Self-refresh exit time."]
    #[inline(always)]
    pub const fn dynamicsrex(self) -> crate::common::Reg<regs::Dynamicsrex, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Last-data-out to active command time."]
    #[inline(always)]
    pub const fn dynamicapr(self) -> crate::common::Reg<regs::Dynamicapr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "Data-in to active command time."]
    #[inline(always)]
    pub const fn dynamicdal(self) -> crate::common::Reg<regs::Dynamicdal, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "Write recovery time."]
    #[inline(always)]
    pub const fn dynamicwr(self) -> crate::common::Reg<regs::Dynamicwr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "Selects the active to active command period."]
    #[inline(always)]
    pub const fn dynamicrc(self) -> crate::common::Reg<regs::Dynamicrc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "Selects the auto-refresh period."]
    #[inline(always)]
    pub const fn dynamicrfc(self) -> crate::common::Reg<regs::Dynamicrfc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "Time for exit self-refresh to active command."]
    #[inline(always)]
    pub const fn dynamicxsr(self) -> crate::common::Reg<regs::Dynamicxsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "Latency for active bank A to active bank B."]
    #[inline(always)]
    pub const fn dynamicrrd(self) -> crate::common::Reg<regs::Dynamicrrd, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "Time for load mode register to active command."]
    #[inline(always)]
    pub const fn dynamicmrd(self) -> crate::common::Reg<regs::Dynamicmrd, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "Time for long static memory read and write transfers."]
    #[inline(always)]
    pub const fn staticextendedwait(
        self,
    ) -> crate::common::Reg<regs::Staticextendedwait, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn dynamic(self, n: usize) -> Dynamic {
        assert!(n < 4usize);
        unsafe { Dynamic::from_ptr(self.ptr.wrapping_add(0x0100usize + n * 32usize) as _) }
    }
    #[doc = "no description available."]
    #[inline(always)]
    pub const fn static_(self, n: usize) -> Static {
        assert!(n < 4usize);
        unsafe { Static::from_ptr(self.ptr.wrapping_add(0x0200usize + n * 32usize) as _) }
    }
}
#[doc = "no description available."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Static {
    ptr: *mut u8,
}
unsafe impl Send for Static {}
unsafe impl Sync for Static {}
impl Static {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Configuration for EMC_CSx."]
    #[inline(always)]
    pub const fn staticconfig(self) -> crate::common::Reg<regs::Staticconfig, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Delay from EMC_CSx to write enable."]
    #[inline(always)]
    pub const fn staticwaitwen(self) -> crate::common::Reg<regs::Staticwaitwen, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Delay from EMC_CSx or address change, whichever is later, to output enable."]
    #[inline(always)]
    pub const fn staticwaitoen(self) -> crate::common::Reg<regs::Staticwaitoen, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Delay from EMC_CSx to a read access."]
    #[inline(always)]
    pub const fn staticwaitrd(self) -> crate::common::Reg<regs::Staticwaitrd, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Delay for asynchronous page mode sequential accesses for EMC_CSx."]
    #[inline(always)]
    pub const fn staticwaitpage(
        self,
    ) -> crate::common::Reg<regs::Staticwaitpage, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Delay from EMC_CSx to a write access."]
    #[inline(always)]
    pub const fn staticwaitwr(self) -> crate::common::Reg<regs::Staticwaitwr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Number of bus turnaround cycles EMC_CSx."]
    #[inline(always)]
    pub const fn staticwaitturn(
        self,
    ) -> crate::common::Reg<regs::Staticwaitturn, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
}
pub mod regs;
