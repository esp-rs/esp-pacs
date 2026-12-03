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
    #[doc = "0x00..0x104 - "]
    #[inline(always)]
    pub const fn core_0_intr_map(self, n: usize) -> CORE_0_INTR_MAP {
        #[allow(clippy::no_effect)]
        [(); 65][n];
        unsafe { <CORE_0_INTR_MAP>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x104 - "]
    #[inline(always)]
    pub fn core_0_intr_map_iter(self) -> crate::ArrayIter<CORE_0_INTR_MAP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 65) }
    }
    #[doc = "0x104..0x110 - register description"]
    #[inline(always)]
    pub const fn core_0_intr_status(self, n: usize) -> CORE_0_INTR_STATUS {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <CORE_0_INTR_STATUS>::from_ptr(self.ptr.wrapping_add(260 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x104..0x110 - register description"]
    #[inline(always)]
    pub fn core_0_intr_status_iter(self) -> crate::ArrayIter<CORE_0_INTR_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(260), 4, 3) }
    }
    #[doc = "0x110 - register description"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x7fc - register description"]
    #[inline(always)]
    pub const fn interrupt_reg_date(self) -> INTERRUPT_REG_DATE {
        unsafe { <INTERRUPT_REG_DATE>::from_ptr(self.ptr.wrapping_add(2044).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](core_0_intr_map::R), [`W`](core_0_intr_map::W)."]
pub type CORE_0_INTR_MAP = crate::Reg<core_0_intr_map::CORE_0_INTR_MAP_SPEC>;
#[doc = ""]
pub mod core_0_intr_map;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](core_0_intr_status::R)."]
pub type CORE_0_INTR_STATUS = crate::Reg<core_0_intr_status::CORE_0_INTR_STATUS_SPEC>;
#[doc = "register description"]
pub mod core_0_intr_status;
#[doc = "register description\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "register description"]
pub mod clock_gate;
pub use crate::dma::{date as interrupt_reg_date, DATE as INTERRUPT_REG_DATE};
