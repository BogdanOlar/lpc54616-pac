#[doc = "Event configuration."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ev {
    ptr: *mut u8,
}
unsafe impl Send for Ev {}
unsafe impl Sync for Ev {}
impl Ev {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "States in which the event is enabled (all 0: disabled; without states, set bit 0)."]
    #[inline(always)]
    pub const fn state(self) -> crate::common::Reg<regs::EvState, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Event condition and its effect on the state."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::EvCtrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
}
#[doc = "Output event selection."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Out {
    ptr: *mut u8,
}
unsafe impl Send for Out {}
unsafe impl Sync for Out {}
impl Out {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Events that set the output (clear it while counting down if outputdirctrl.setclr(n) says so)."]
    #[inline(always)]
    pub const fn set(self) -> crate::common::Reg<regs::OutSet, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Events that clear the output (set it while counting down if outputdirctrl.setclr(n) says so)."]
    #[inline(always)]
    pub const fn clr(self) -> crate::common::Reg<regs::OutClr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
}
#[doc = "SCTimer/PWM: two 16-bit counters (L and H) or one 32-bit counter, driven by events and states."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sct {
    ptr: *mut u8,
}
unsafe impl Send for Sct {}
unsafe impl Sync for Sct {}
impl Sct {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Configuration. Write it before any other register, with word writes only (a halfword write is a bus error)."]
    #[inline(always)]
    pub const fn config(self) -> crate::common::Reg<regs::Config, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Counter control (the _L bits for the unified counter).<br><br>**WARNING:** While a counter runs, only its stop and halt bits can be written; set halt first, then change the rest in a second write. down_l/down_h are read-only. With config.clkmode = Asynchronous, wait 12 system clocks between two CTRL writes (except halt then restart)."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Events that limit the counter: clear it (bidir Up) or reverse the direction (UpDown). Counting up to all ones or down to 0 always is a limit."]
    #[inline(always)]
    pub const fn limit(self) -> crate::common::Reg<regs::Limit, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Events that set ctrl.halt_l/halt_h. Only software clears a halt."]
    #[inline(always)]
    pub const fn halt(self) -> crate::common::Reg<regs::Halt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Events that set ctrl.stop_l/stop_h (the counter pauses, events still occur)."]
    #[inline(always)]
    pub const fn stop(self) -> crate::common::Reg<regs::Stop, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Events that clear ctrl.stop_l/stop_h. They don't clear a halt."]
    #[inline(always)]
    pub const fn start(self) -> crate::common::Reg<regs::Start, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Counter value: ctr_l/ctr_h, or the low/high halves of the unified 32-bit counter (`count().read().0`).<br><br>**WARNING:** Writing a counter that isn't halted is a bus error (HardFault). Reads are always allowed."]
    #[inline(always)]
    pub const fn count(self) -> crate::common::Reg<regs::Count, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "State variables of the L (or unified) and H counters.<br><br>**WARNING:** Writing the state of a counter that isn't halted is a bus error."]
    #[inline(always)]
    pub const fn state(self) -> crate::common::Reg<regs::State, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "Input states."]
    #[inline(always)]
    pub const fn input(self) -> crate::common::Reg<regs::Input, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "Match or capture mode of each match/capture register i (the _H bits for the H counter halves)."]
    #[inline(always)]
    pub const fn regmode(self) -> crate::common::Reg<regs::Regmode, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "Output states. Reads are always allowed.<br><br>**WARNING:** Writing is only allowed while all counters are halted, otherwise a bus error. While running, outputs change only through events (out(n))."]
    #[inline(always)]
    pub const fn output(self) -> crate::common::Reg<regs::Output, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "Per output: whether set and clear swap while a counter counts down (bidir UpDown), for center-aligned PWM."]
    #[inline(always)]
    pub const fn outputdirctrl(self) -> crate::common::Reg<regs::Outputdirctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "Per output: what happens when set and clear occur at the same time (to toggle on an event, select it in both out(n).set and clr and use Toggle)."]
    #[inline(always)]
    pub const fn res(self) -> crate::common::Reg<regs::Res, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "DMA request i (0, 1) triggers. Word writes only (a halfword write is a bus error)."]
    #[inline(always)]
    pub const fn dmareq(self, n: usize) -> crate::common::Reg<regs::Dmareq, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize + n * 4usize) as _) }
    }
    #[doc = "Event interrupt enables."]
    #[inline(always)]
    pub const fn even(self) -> crate::common::Reg<regs::Even, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf0usize) as _) }
    }
    #[doc = "Event flags.<br><br>**WARNING:** Write-1-to-clear: clear with `write()` and only the flags handled, never `modify()`, which clears every pending event."]
    #[inline(always)]
    pub const fn evflag(self) -> crate::common::Reg<regs::Evflag, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf4usize) as _) }
    }
    #[doc = "No-change conflict interrupt enables."]
    #[inline(always)]
    pub const fn conen(self) -> crate::common::Reg<regs::Conen, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xf8usize) as _) }
    }
    #[doc = "No-change conflict flags and the cause of the last bus error.<br><br>**WARNING:** ncflag is write-1-to-clear: clear with `write()`, never `modify()`."]
    #[inline(always)]
    pub const fn conflag(self) -> crate::common::Reg<regs::Conflag, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xfcusize) as _) }
    }
    #[doc = "Capture value i (regmode = Capture): the counter value at the last event selected in capctrl(i)."]
    #[inline(always)]
    pub const fn cap(self, n: usize) -> crate::common::Reg<regs::Cap, crate::common::RW> {
        assert!(n < 10usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize + n * 4usize) as _)
        }
    }
    #[doc = "Match value i (regmode = Match): 16-bit L and H values, or one 32-bit value (`.0`) for the unified counter.<br><br>**WARNING:** Writing the match value of a counter that isn't halted is a bus error. While running, write matchrel(i): it is loaded at the start of the next counter cycle."]
    #[inline(always)]
    pub const fn match_(self, n: usize) -> crate::common::Reg<regs::Match, crate::common::RW> {
        assert!(n < 10usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize + n * 4usize) as _)
        }
    }
    #[doc = "Capture control i (regmode = Capture): events that load cap(i)."]
    #[inline(always)]
    pub const fn capctrl(self, n: usize) -> crate::common::Reg<regs::Capctrl, crate::common::RW> {
        assert!(n < 10usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize + n * 4usize) as _)
        }
    }
    #[doc = "Match reload value i (regmode = Match): loaded into match_(i) at the start of every counter cycle (counter cleared at the limit, or down at 0 in UpDown), unless config.noreload_l/h. Writable at any time."]
    #[inline(always)]
    pub const fn matchrel(self, n: usize) -> crate::common::Reg<regs::Matchrel, crate::common::RW> {
        assert!(n < 10usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize + n * 4usize) as _)
        }
    }
    #[doc = "Event n."]
    #[inline(always)]
    pub const fn ev(self, n: usize) -> Ev {
        assert!(n < 10usize);
        unsafe { Ev::from_ptr(self.ptr.wrapping_add(0x0300usize + n * 8usize) as _) }
    }
    #[doc = "Output n."]
    #[inline(always)]
    pub const fn out(self, n: usize) -> Out {
        assert!(n < 10usize);
        unsafe { Out::from_ptr(self.ptr.wrapping_add(0x0500usize + n * 8usize) as _) }
    }
}
pub mod regs;
pub mod vals;
