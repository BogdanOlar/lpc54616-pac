#[doc = "EEPROM controller (16 KB, 128 pages of 128 bytes at 0x4010_8000)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Eeprom {
    ptr: *mut u8,
}
unsafe impl Send for Eeprom {}
unsafe impl Sync for Eeprom {}
impl Eeprom {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Command: write EraseProgram to program the page last written into the page register. Reads the last command executed.<br><br>**WARNING:** The page is the one of the last AHB transfer to the EEPROM: no AHB reads of the EEPROM between the page writes and this command."]
    #[inline(always)]
    pub const fn cmd(self) -> crate::common::Reg<regs::Cmd, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Read wait states."]
    #[inline(always)]
    pub const fn rwstate(self) -> crate::common::Reg<regs::Rwstate, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Automatic erase/program after page writes."]
    #[inline(always)]
    pub const fn autoprog(self) -> crate::common::Reg<regs::Autoprog, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Write and erase/program wait states.<br><br>**WARNING:** Setting lck_parwep makes WSTATE and CLKDIV read-only, including lck_parwep itself."]
    #[inline(always)]
    pub const fn wstate(self) -> crate::common::Reg<regs::Wstate, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "EEPROM clock divider: system clock / (clkdiv + 1) must be 800 to 1600 kHz (1500 kHz nominal). 0 stops the clock."]
    #[inline(always)]
    pub const fn clkdiv(self) -> crate::common::Reg<regs::Clkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Power-down. Never during an EEPROM operation; after clearing it, wait 100 us before any EEPROM operation."]
    #[inline(always)]
    pub const fn pwrdwn(self) -> crate::common::Reg<regs::Pwrdwn, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Write 1 to clear the matching interrupt enable."]
    #[inline(always)]
    pub const fn intenclr(self) -> crate::common::Reg<regs::Int, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fd8usize) as _) }
    }
    #[doc = "Write 1 to set the matching interrupt enable."]
    #[inline(always)]
    pub const fn intenset(self) -> crate::common::Reg<regs::Int, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fdcusize) as _) }
    }
    #[doc = "Interrupt status."]
    #[inline(always)]
    pub const fn intstat(self) -> crate::common::Reg<regs::Int, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fe0usize) as _) }
    }
    #[doc = "Interrupt enables."]
    #[inline(always)]
    pub const fn inten(self) -> crate::common::Reg<regs::Int, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fe4usize) as _) }
    }
    #[doc = "Write 1 to clear the matching interrupt status flag."]
    #[inline(always)]
    pub const fn intstatclr(self) -> crate::common::Reg<regs::Int, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fe8usize) as _) }
    }
    #[doc = "Write 1 to set the matching interrupt status flag."]
    #[inline(always)]
    pub const fn intstatset(self) -> crate::common::Reg<regs::Int, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fecusize) as _) }
    }
}
pub mod regs;
pub mod vals;
