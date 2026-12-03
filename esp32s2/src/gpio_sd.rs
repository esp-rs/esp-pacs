#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00..0x20 - Duty-cycle configuration register of SDM%s"]
    #[inline(always)]
    pub const fn sigmadelta(self, n: usize) -> SIGMADELTA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <SIGMADELTA>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x20 - Duty-cycle configuration register of SDM%s"]
    #[inline(always)]
    pub fn sigmadelta_iter(self) -> crate::ArrayIter<SIGMADELTA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 8) }
    }
    #[doc = "0x20 - Clock gating configuration register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - MISC register"]
    #[inline(always)]
    pub const fn sigmadelta_misc(self) -> SIGMADELTA_MISC {
        unsafe { <SIGMADELTA_MISC>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Version control register"]
    #[inline(always)]
    pub const fn version(self) -> VERSION {
        unsafe { <VERSION>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
}
#[doc = "Duty-cycle configuration register of SDM%s\n\nRead-write, reset value `0xff00`. Fields: [`R`](sigmadelta::R), [`W`](sigmadelta::W)."]
pub type SIGMADELTA = crate::Reg<sigmadelta::SIGMADELTA_SPEC>;
#[doc = "Duty-cycle configuration register of SDM%s"]
pub mod sigmadelta;
#[doc = "Clock gating configuration register\n\nRead-write, reset value `0`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock gating configuration register"]
pub mod clock_gate;
#[doc = "MISC register\n\nRead-write, reset value `0`. Fields: [`R`](sigmadelta_misc::R), [`W`](sigmadelta_misc::W)."]
pub type SIGMADELTA_MISC = crate::Reg<sigmadelta_misc::SIGMADELTA_MISC_SPEC>;
#[doc = "MISC register"]
pub mod sigmadelta_misc;
pub use crate::aes::{date as version, DATE as VERSION};
