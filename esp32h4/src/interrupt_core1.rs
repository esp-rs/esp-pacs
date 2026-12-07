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
    #[doc = "0x00..0x188 - Interrupt-matrix destination and PASS_IN_SEC routing for source %s"]
    #[inline(always)]
    pub const fn core_1_intr_map(self, n: usize) -> CORE_1_INTR_MAP {
        #[allow(clippy::no_effect)]
        [(); 98][n];
        unsafe { <CORE_1_INTR_MAP>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x188 - Interrupt-matrix destination and PASS_IN_SEC routing for source %s"]
    #[inline(always)]
    pub fn core_1_intr_map_iter(self) -> crate::ArrayIter<CORE_1_INTR_MAP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 98) }
    }
    #[doc = "0x188..0x198 - Status of interrupt sources within a 32-bit window"]
    #[inline(always)]
    pub const fn core_1_intr_status(self, n: usize) -> CORE_1_INTR_STATUS {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CORE_1_INTR_STATUS>::from_ptr(self.ptr.wrapping_add(392 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x188..0x198 - Status of interrupt sources within a 32-bit window"]
    #[inline(always)]
    pub fn core_1_intr_status_iter(self) -> crate::ArrayIter<CORE_1_INTR_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(392), 4, 4) }
    }
    #[doc = "0x198..0x1a8 - PASS_IN_SEC status for interrupt sources"]
    #[inline(always)]
    pub const fn core_1_src_pass_in_sec_status(self, n: usize) -> CORE_1_SRC_PASS_IN_SEC_STATUS {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe {
            <CORE_1_SRC_PASS_IN_SEC_STATUS>::from_ptr(self.ptr.wrapping_add(408 + n * 4).cast())
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x198..0x1a8 - PASS_IN_SEC status for interrupt sources"]
    #[inline(always)]
    pub fn core_1_src_pass_in_sec_status_iter(
        self,
    ) -> crate::ArrayIter<CORE_1_SRC_PASS_IN_SEC_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(408), 4, 4) }
    }
    #[doc = "0x1a8 - reserved"]
    #[inline(always)]
    pub const fn sig_idx_assert_in_sec(self) -> SIG_IDX_ASSERT_IN_SEC {
        unsafe { <SIG_IDX_ASSERT_IN_SEC>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - reserved"]
    #[inline(always)]
    pub const fn secure_status(self) -> SECURE_STATUS {
        unsafe { <SECURE_STATUS>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x1b0 - Interrupt clock gating configure register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x7fc - Version control register"]
    #[inline(always)]
    pub const fn interrupt_date(self) -> INTERRUPT_DATE {
        unsafe { <INTERRUPT_DATE>::from_ptr(self.ptr.wrapping_add(2044).cast()) }
    }
}
#[doc = "Interrupt-matrix destination and PASS_IN_SEC routing for source %s\n\nRead-write, reset value `0`. Fields: [`R`](core_1_intr_map::R), [`W`](core_1_intr_map::W)."]
pub type CORE_1_INTR_MAP = crate::Reg<core_1_intr_map::CORE_1_INTR_MAP_SPEC>;
#[doc = "Interrupt-matrix destination and PASS_IN_SEC routing for source %s"]
pub mod core_1_intr_map;
#[doc = "Status of interrupt sources within a 32-bit window\n\nRead-only, reset value `0`. Fields: [`R`](core_1_intr_status::R)."]
pub type CORE_1_INTR_STATUS = crate::Reg<core_1_intr_status::CORE_1_INTR_STATUS_SPEC>;
#[doc = "Status of interrupt sources within a 32-bit window"]
pub mod core_1_intr_status;
#[doc = "PASS_IN_SEC status for interrupt sources\n\nRead-only, reset value `0`. Fields: [`R`](core_1_src_pass_in_sec_status::R)."]
pub type CORE_1_SRC_PASS_IN_SEC_STATUS =
    crate::Reg<core_1_src_pass_in_sec_status::CORE_1_SRC_PASS_IN_SEC_STATUS_SPEC>;
#[doc = "PASS_IN_SEC status for interrupt sources"]
pub mod core_1_src_pass_in_sec_status;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sig_idx_assert_in_sec::R), [`W`](sig_idx_assert_in_sec::W)."]
pub type SIG_IDX_ASSERT_IN_SEC = crate::Reg<sig_idx_assert_in_sec::SIG_IDX_ASSERT_IN_SEC_SPEC>;
#[doc = "reserved"]
pub mod sig_idx_assert_in_sec;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](secure_status::R)."]
pub type SECURE_STATUS = crate::Reg<secure_status::SECURE_STATUS_SPEC>;
#[doc = "reserved"]
pub mod secure_status;
#[doc = "Interrupt clock gating configure register\n\nRead-write, reset value `0`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Interrupt clock gating configure register"]
pub mod clock_gate;
pub use crate::dma::{date as interrupt_date, DATE as INTERRUPT_DATE};
