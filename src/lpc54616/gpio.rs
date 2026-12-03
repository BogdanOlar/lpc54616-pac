#[doc = "General Purpose I/O."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpio {
    ptr: *mut u8,
}
unsafe impl Send for Gpio {}
unsafe impl Sync for Gpio {}
impl Gpio {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Byte pin register for pin n = port*32 + pin. Read: the pin level (whatever the direction, mask or function; 0 for analog pins). Write: loads the pin's output bit from bit 0."]
    #[inline(always)]
    pub const fn b(self, n: usize) -> crate::common::Reg<regs::B, crate::common::RW> {
        assert!(n < 192usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 1usize) as _) }
    }
    #[doc = "Word pin register for pin n = port*32 + pin. Read: 0 if the pin is low, 0xFFFF_FFFF if high (0 for analog pins). Write: 0 clears the output bit, anything else sets it."]
    #[inline(always)]
    pub const fn w(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 192usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1000usize + n * 4usize) as _)
        }
    }
    #[doc = "Direction of port p: bit k = PIOp_k, 0 = input, 1 = output.<br><br>**WARNING:** Shared by all pins of the port: `modify()` races with other contexts. Use dirset/dirclr."]
    #[inline(always)]
    pub const fn dir(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 6usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2000usize + n * 4usize) as _)
        }
    }
    #[doc = "Mask for mpin(p): bit k = 1 makes mpin read 0 for PIOp_k and ignore writes to it."]
    #[inline(always)]
    pub const fn mask(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 6usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2080usize + n * 4usize) as _)
        }
    }
    #[doc = "Port p pins. Read: pin levels (whatever the direction or function; 0 for analog pins). Write: loads the output bits of all pins of the port.<br><br>**WARNING:** Reads return pin levels, not output bits: `modify()` copies the level of every input (or externally driven) pin into its output bit. Use set/clr/not, or read the output bits from set(p)."]
    #[inline(always)]
    pub const fn pin(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 6usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2100usize + n * 4usize) as _)
        }
    }
    #[doc = "Masked port p pins: as pin(p), but pins with a 1 in mask(p) read as 0 and ignore writes.<br><br>**WARNING:** Same as pin(p): reads return pin levels, so `modify()` copies input levels into output bits."]
    #[inline(always)]
    pub const fn mpin(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 6usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2180usize + n * 4usize) as _)
        }
    }
    #[doc = "Set output bits of port p. Write: 1 sets the output bit, 0 does nothing (whatever the mask). Read: the port's output bits (not the pin levels).<br><br>**WARNING:** Use `write()` with only the bits to set. `modify()` would set again every output that was high at its read, undoing a clr() from another context in between."]
    #[inline(always)]
    pub const fn set(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 6usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2200usize + n * 4usize) as _)
        }
    }
    #[doc = "Clear output bits of port p: 1 clears, 0 does nothing (whatever the mask)."]
    #[inline(always)]
    pub const fn clr(self, n: usize) -> crate::common::Reg<u32, crate::common::W> {
        assert!(n < 6usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2280usize + n * 4usize) as _)
        }
    }
    #[doc = "Toggle output bits of port p: 1 toggles, 0 does nothing (whatever the mask)."]
    #[inline(always)]
    pub const fn not(self, n: usize) -> crate::common::Reg<u32, crate::common::W> {
        assert!(n < 6usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2300usize + n * 4usize) as _)
        }
    }
    #[doc = "Set direction bits of port p (make outputs): 1 sets, 0 does nothing."]
    #[inline(always)]
    pub const fn dirset(self, n: usize) -> crate::common::Reg<u32, crate::common::W> {
        assert!(n < 6usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2380usize + n * 4usize) as _)
        }
    }
    #[doc = "Clear direction bits of port p (make inputs): 1 clears, 0 does nothing."]
    #[inline(always)]
    pub const fn dirclr(self, n: usize) -> crate::common::Reg<u32, crate::common::W> {
        assert!(n < 6usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2400usize + n * 4usize) as _)
        }
    }
    #[doc = "Toggle direction bits of port p: 1 toggles, 0 does nothing."]
    #[inline(always)]
    pub const fn dirnot(self, n: usize) -> crate::common::Reg<u32, crate::common::W> {
        assert!(n < 6usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2480usize + n * 4usize) as _)
        }
    }
}
pub mod regs;
