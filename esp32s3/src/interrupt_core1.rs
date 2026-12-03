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
    #[doc = "0x800..0x98c - "]
    #[inline(always)]
    pub const fn core_1_intr_map(self, n: usize) -> CORE_1_INTR_MAP {
        #[allow(clippy::no_effect)]
        [(); 99][n];
        unsafe { <CORE_1_INTR_MAP>::from_ptr(self.ptr.wrapping_add(2048 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x800..0x98c - "]
    #[inline(always)]
    pub fn core_1_intr_map_iter(self) -> crate::ArrayIter<CORE_1_INTR_MAP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(2048), 4, 99) }
    }
    #[doc = "0x98c..0x99c - interrupt status register"]
    #[inline(always)]
    pub const fn core_1_intr_status(self, n: usize) -> CORE_1_INTR_STATUS {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CORE_1_INTR_STATUS>::from_ptr(self.ptr.wrapping_add(2444 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x98c..0x99c - interrupt status register"]
    #[inline(always)]
    pub fn core_1_intr_status_iter(self) -> crate::ArrayIter<CORE_1_INTR_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(2444), 4, 4) }
    }
    #[doc = "0x99c - clock gate register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(2460).cast()) }
    }
    #[doc = "0xffc - version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(4092).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](core_1_intr_map::R), [`W`](core_1_intr_map::W)."]
pub type CORE_1_INTR_MAP = crate::Reg<core_1_intr_map::CORE_1_INTR_MAP_SPEC>;
#[doc = ""]
pub mod core_1_intr_map;
#[doc = "interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_intr_status::R)."]
pub type CORE_1_INTR_STATUS = crate::Reg<core_1_intr_status::CORE_1_INTR_STATUS_SPEC>;
#[doc = "interrupt status register"]
pub mod core_1_intr_status;
#[doc = "clock gate register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "clock gate register"]
pub mod clock_gate;
pub use crate::aes::{date, DATE};
