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
    #[doc = "0x00..0x2a4 - Interrupt-matrix destination and privilege routing for source %s"]
    #[inline(always)]
    pub const fn core_1_intr_map(self, n: usize) -> CORE_1_INTR_MAP {
        #[allow(clippy::no_effect)]
        [(); 169][n];
        unsafe { <CORE_1_INTR_MAP>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x2a4 - Interrupt-matrix destination and privilege routing for source %s"]
    #[inline(always)]
    pub fn core_1_intr_map_iter(self) -> crate::ArrayIter<CORE_1_INTR_MAP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 169) }
    }
    #[doc = "0x2a4 - "]
    #[inline(always)]
    pub const fn sig_idx_assert_in_sec(self) -> SIG_IDX_ASSERT_IN_SEC {
        unsafe { <SIG_IDX_ASSERT_IN_SEC>::from_ptr(self.ptr.wrapping_add(676).cast()) }
    }
    #[doc = "0x2a8..0x2c0 - "]
    #[inline(always)]
    pub const fn core_1_intr_status(self, n: usize) -> CORE_1_INTR_STATUS {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <CORE_1_INTR_STATUS>::from_ptr(self.ptr.wrapping_add(680 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2a8..0x2c0 - "]
    #[inline(always)]
    pub fn core_1_intr_status_iter(self) -> crate::ArrayIter<CORE_1_INTR_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(680), 4, 6) }
    }
    #[doc = "0x2c0..0x2d8 - "]
    #[inline(always)]
    pub const fn src_pass_in_s_status(self, n: usize) -> SRC_PASS_IN_S_STATUS {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <SRC_PASS_IN_S_STATUS>::from_ptr(self.ptr.wrapping_add(704 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2c0..0x2d8 - "]
    #[inline(always)]
    pub fn src_pass_in_s_status_iter(self) -> crate::ArrayIter<SRC_PASS_IN_S_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(704), 4, 6) }
    }
    #[doc = "0x2d8..0x2f0 - "]
    #[inline(always)]
    pub const fn src_pass_in_m_status(self, n: usize) -> SRC_PASS_IN_M_STATUS {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <SRC_PASS_IN_M_STATUS>::from_ptr(self.ptr.wrapping_add(728 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2d8..0x2f0 - "]
    #[inline(always)]
    pub fn src_pass_in_m_status_iter(self) -> crate::ArrayIter<SRC_PASS_IN_M_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(728), 4, 6) }
    }
    #[doc = "0x2f0 - "]
    #[inline(always)]
    pub const fn config_state(self) -> CONFIG_STATE {
        unsafe { <CONFIG_STATE>::from_ptr(self.ptr.wrapping_add(752).cast()) }
    }
    #[doc = "0x2f4 - "]
    #[inline(always)]
    pub const fn s_status(self) -> S_STATUS {
        unsafe { <S_STATUS>::from_ptr(self.ptr.wrapping_add(756).cast()) }
    }
    #[doc = "0x2f8 - "]
    #[inline(always)]
    pub const fn m_status(self) -> M_STATUS {
        unsafe { <M_STATUS>::from_ptr(self.ptr.wrapping_add(760).cast()) }
    }
    #[doc = "0x2fc - "]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(764).cast()) }
    }
    #[doc = "0x7fc - "]
    #[inline(always)]
    pub const fn interrupt_date(self) -> INTERRUPT_DATE {
        unsafe { <INTERRUPT_DATE>::from_ptr(self.ptr.wrapping_add(2044).cast()) }
    }
}
#[doc = "Interrupt-matrix destination and privilege routing for source %s\n\nRead-write, reset value `0`. Fields: [`R`](core_1_intr_map::R), [`W`](core_1_intr_map::W)."]
pub type CORE_1_INTR_MAP = crate::Reg<core_1_intr_map::CORE_1_INTR_MAP_SPEC>;
#[doc = "Interrupt-matrix destination and privilege routing for source %s"]
pub mod core_1_intr_map;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sig_idx_assert_in_sec::R), [`W`](sig_idx_assert_in_sec::W)."]
pub type SIG_IDX_ASSERT_IN_SEC = crate::Reg<sig_idx_assert_in_sec::SIG_IDX_ASSERT_IN_SEC_SPEC>;
#[doc = ""]
pub mod sig_idx_assert_in_sec;
#[doc = "Read-only, reset value `0`. Fields: [`R`](core_1_intr_status::R)."]
pub type CORE_1_INTR_STATUS = crate::Reg<core_1_intr_status::CORE_1_INTR_STATUS_SPEC>;
#[doc = ""]
pub mod core_1_intr_status;
#[doc = "Read-only, reset value `0`. Fields: [`R`](src_pass_in_s_status::R)."]
pub type SRC_PASS_IN_S_STATUS = crate::Reg<src_pass_in_s_status::SRC_PASS_IN_S_STATUS_SPEC>;
#[doc = ""]
pub mod src_pass_in_s_status;
#[doc = "Read-only, reset value `0`. Fields: [`R`](src_pass_in_m_status::R)."]
pub type SRC_PASS_IN_M_STATUS = crate::Reg<src_pass_in_m_status::SRC_PASS_IN_M_STATUS_SPEC>;
#[doc = ""]
pub mod src_pass_in_m_status;
#[doc = "Read-only, reset value `0`. Fields: [`R`](config_state::R)."]
pub type CONFIG_STATE = crate::Reg<config_state::CONFIG_STATE_SPEC>;
#[doc = ""]
pub mod config_state;
#[doc = "Read-only, reset value `0`. Fields: [`R`](s_status::R)."]
pub type S_STATUS = crate::Reg<s_status::S_STATUS_SPEC>;
#[doc = ""]
pub mod s_status;
#[doc = "Read-only, reset value `0`. Fields: [`R`](m_status::R)."]
pub type M_STATUS = crate::Reg<m_status::M_STATUS_SPEC>;
#[doc = ""]
pub mod m_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = ""]
pub mod clock_gate;
#[doc = "Read-write, reset value `0x0250_9110`. Fields: [`R`](interrupt_date::R), [`W`](interrupt_date::W)."]
pub type INTERRUPT_DATE = crate::Reg<interrupt_date::INTERRUPT_DATE_SPEC>;
#[doc = ""]
pub mod interrupt_date;
