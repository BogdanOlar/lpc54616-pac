#[doc = "MRT channel."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Channel {
    ptr: *mut u8,
}
unsafe impl Send for Channel {}
unsafe impl Sync for Channel {}
impl Channel {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Interval. Writing a non-zero ivalue to an idle channel starts it, counting down from ivalue - 1.<br><br>**WARNING:** Every write acts (load is write-only and reads 0): `modify()` writes the old ivalue back and restarts an idle channel. Use `write()`."]
    #[inline(always)]
    pub const fn intval(self) -> crate::common::Reg<regs::Intval, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Current value of the down-counter."]
    #[inline(always)]
    pub const fn timer(self) -> crate::common::Reg<regs::Timer, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Control."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Status.<br><br>**WARNING:** intflag and inuse are write-1-to-clear: use `write()` with only the flag to clear."]
    #[inline(always)]
    pub const fn stat(self) -> crate::common::Reg<regs::Stat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
}
#[doc = "Multi-Rate Timer."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mrt {
    ptr: *mut u8,
}
unsafe impl Send for Mrt {}
unsafe impl Sync for Mrt {}
impl Mrt {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Timer channel n (0 to 3)."]
    #[inline(always)]
    pub const fn channel(self, n: usize) -> Channel {
        assert!(n < 4usize);
        unsafe { Channel::from_ptr(self.ptr.wrapping_add(0x0usize + n * 16usize) as _) }
    }
    #[doc = "Module configuration: channel count, timer width, idle-channel mode."]
    #[inline(always)]
    pub const fn modcfg(self) -> crate::common::Reg<regs::Modcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf0usize) as _) }
    }
    #[doc = "Lowest idle channel.<br><br>**WARNING:** With modcfg.multitask set, a read reserves the channel it returns (sets its stat.inuse): read it only to allocate a channel, not to inspect."]
    #[inline(always)]
    pub const fn idle_ch(self) -> crate::common::Reg<regs::IdleCh, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf4usize) as _) }
    }
    #[doc = "Interrupt flags of all channels (the same flags as channel(n).stat.intflag).<br><br>**WARNING:** Write 1 to clear, 0 has no effect: use `write()`, never `modify()`, which would also clear every other pending flag."]
    #[inline(always)]
    pub const fn irq_flag(self) -> crate::common::Reg<regs::IrqFlag, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf8usize) as _) }
    }
}
pub mod regs;
pub mod vals;
