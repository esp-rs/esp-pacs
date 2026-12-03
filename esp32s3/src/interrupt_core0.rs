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
    #[doc = "0x00..0x18c - "]
    #[inline(always)]
    pub const fn core_0_intr_map(self, n: usize) -> CORE_0_INTR_MAP {
        #[allow(clippy::no_effect)]
        [(); 99][n];
        unsafe { <CORE_0_INTR_MAP>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x18c - "]
    #[inline(always)]
    pub fn core_0_intr_map_iter(self) -> crate::ArrayIter<CORE_0_INTR_MAP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 99) }
    }
    #[doc = "0x18c..0x19c - interrupt status register"]
    #[inline(always)]
    pub const fn core_0_intr_status(self, n: usize) -> CORE_0_INTR_STATUS {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CORE_0_INTR_STATUS>::from_ptr(self.ptr.wrapping_add(396 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x18c..0x19c - interrupt status register"]
    #[inline(always)]
    pub fn core_0_intr_status_iter(self) -> crate::ArrayIter<CORE_0_INTR_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(396), 4, 4) }
    }
    #[doc = "0x19c - clock gate register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x7fc - version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(2044).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](core_0_intr_map::R), [`W`](core_0_intr_map::W)."]
pub type CORE_0_INTR_MAP = crate::Reg<core_0_intr_map::CORE_0_INTR_MAP_SPEC>;
#[doc = ""]
pub mod core_0_intr_map;
#[doc = "interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_intr_status::R)."]
pub type CORE_0_INTR_STATUS = crate::Reg<core_0_intr_status::CORE_0_INTR_STATUS_SPEC>;
#[doc = "interrupt status register"]
pub mod core_0_intr_status;
#[doc = "clock gate register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "clock gate register"]
pub mod clock_gate;
pub use crate::aes::{date, DATE};
