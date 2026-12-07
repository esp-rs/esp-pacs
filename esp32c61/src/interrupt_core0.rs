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
    #[doc = "0x00..0x108 - "]
    #[inline(always)]
    pub const fn core_0_intr_map(self, n: usize) -> CORE_0_INTR_MAP {
        #[allow(clippy::no_effect)]
        [(); 66][n];
        unsafe { <CORE_0_INTR_MAP>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x108 - "]
    #[inline(always)]
    pub fn core_0_intr_map_iter(self) -> crate::ArrayIter<CORE_0_INTR_MAP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 66) }
    }
    #[doc = "0x108..0x114 - Represents the status of the interrupt sources. Each bit corresponds to one interrupt source"]
    #[inline(always)]
    pub const fn core_0_intr_status(self, n: usize) -> CORE_0_INTR_STATUS {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <CORE_0_INTR_STATUS>::from_ptr(self.ptr.wrapping_add(264 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x108..0x114 - Represents the status of the interrupt sources. Each bit corresponds to one interrupt source"]
    #[inline(always)]
    pub fn core_0_intr_status_iter(self) -> crate::ArrayIter<CORE_0_INTR_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(264), 4, 3) }
    }
    #[doc = "0x114 - PASS_IN_SEC status register for interrupt sources 0 ~ 31"]
    #[inline(always)]
    pub const fn src_pass_in_sec_status_0(self) -> SRC_PASS_IN_SEC_STATUS_0 {
        unsafe { <SRC_PASS_IN_SEC_STATUS_0>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - PASS_IN_SEC status register for interrupt sources 32 ~ 63"]
    #[inline(always)]
    pub const fn src_pass_in_sec_status_1(self) -> SRC_PASS_IN_SEC_STATUS_1 {
        unsafe { <SRC_PASS_IN_SEC_STATUS_1>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - PASS_IN_SEC status register for interrupt sources 64 ~ 65"]
    #[inline(always)]
    pub const fn src_pass_in_sec_status_2(self) -> SRC_PASS_IN_SEC_STATUS_2 {
        unsafe { <SRC_PASS_IN_SEC_STATUS_2>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - reserved"]
    #[inline(always)]
    pub const fn sig_idx_assert_in_sec(self) -> SIG_IDX_ASSERT_IN_SEC {
        unsafe { <SIG_IDX_ASSERT_IN_SEC>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - reserved"]
    #[inline(always)]
    pub const fn secure_status(self) -> SECURE_STATUS {
        unsafe { <SECURE_STATUS>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - Interrupt clock gating configure register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x7fc - Version control register"]
    #[inline(always)]
    pub const fn interrupt_date(self) -> INTERRUPT_DATE {
        unsafe { <INTERRUPT_DATE>::from_ptr(self.ptr.wrapping_add(2044).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](core_0_intr_map::R), [`W`](core_0_intr_map::W)."]
pub type CORE_0_INTR_MAP = crate::Reg<core_0_intr_map::CORE_0_INTR_MAP_SPEC>;
#[doc = ""]
pub mod core_0_intr_map;
#[doc = "Represents the status of the interrupt sources. Each bit corresponds to one interrupt source\n\nRead-only, reset value `0`. Fields: [`R`](core_0_intr_status::R)."]
pub type CORE_0_INTR_STATUS = crate::Reg<core_0_intr_status::CORE_0_INTR_STATUS_SPEC>;
#[doc = "Represents the status of the interrupt sources. Each bit corresponds to one interrupt source"]
pub mod core_0_intr_status;
#[doc = "PASS_IN_SEC status register for interrupt sources 0 ~ 31\n\nRead-only, reset value `0`. Fields: [`R`](src_pass_in_sec_status_0::R)."]
pub type SRC_PASS_IN_SEC_STATUS_0 =
    crate::Reg<src_pass_in_sec_status_0::SRC_PASS_IN_SEC_STATUS_0_SPEC>;
#[doc = "PASS_IN_SEC status register for interrupt sources 0 ~ 31"]
pub mod src_pass_in_sec_status_0;
#[doc = "PASS_IN_SEC status register for interrupt sources 32 ~ 63\n\nRead-only, reset value `0`. Fields: [`R`](src_pass_in_sec_status_1::R)."]
pub type SRC_PASS_IN_SEC_STATUS_1 =
    crate::Reg<src_pass_in_sec_status_1::SRC_PASS_IN_SEC_STATUS_1_SPEC>;
#[doc = "PASS_IN_SEC status register for interrupt sources 32 ~ 63"]
pub mod src_pass_in_sec_status_1;
#[doc = "PASS_IN_SEC status register for interrupt sources 64 ~ 65\n\nRead-only, reset value `0`. Fields: [`R`](src_pass_in_sec_status_2::R)."]
pub type SRC_PASS_IN_SEC_STATUS_2 =
    crate::Reg<src_pass_in_sec_status_2::SRC_PASS_IN_SEC_STATUS_2_SPEC>;
#[doc = "PASS_IN_SEC status register for interrupt sources 64 ~ 65"]
pub mod src_pass_in_sec_status_2;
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
