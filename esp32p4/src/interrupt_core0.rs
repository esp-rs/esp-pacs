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
    #[doc = "0x00..0x220 - "]
    #[inline(always)]
    pub const fn core_0_intr_map(self, n: usize) -> CORE_0_INTR_MAP {
        #[allow(clippy::no_effect)]
        [(); 136][n];
        unsafe { <CORE_0_INTR_MAP>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x220 - "]
    #[inline(always)]
    pub fn core_0_intr_map_iter(self) -> crate::ArrayIter<CORE_0_INTR_MAP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 136) }
    }
    #[doc = "0x200..0x210 - NA"]
    #[inline(always)]
    pub const fn core_0_intr_status(self, n: usize) -> CORE_0_INTR_STATUS {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CORE_0_INTR_STATUS>::from_ptr(self.ptr.wrapping_add(512 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x200..0x210 - NA"]
    #[inline(always)]
    pub fn core_0_intr_status_iter(self) -> crate::ArrayIter<CORE_0_INTR_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(512), 4, 4) }
    }
    #[doc = "0x210 - NA"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(528).cast()) }
    }
    #[doc = "0x220 - NA"]
    #[inline(always)]
    pub const fn core_0_intr_status4(self) -> CORE_0_INTR_STATUS4 {
        unsafe { <CORE_0_INTR_STATUS4>::from_ptr(self.ptr.wrapping_add(544).cast()) }
    }
    #[doc = "0x228 - NA"]
    #[inline(always)]
    pub const fn intr_sig_idx_assert_in_sec(self) -> INTR_SIG_IDX_ASSERT_IN_SEC {
        unsafe { <INTR_SIG_IDX_ASSERT_IN_SEC>::from_ptr(self.ptr.wrapping_add(552).cast()) }
    }
    #[doc = "0x22c - NA"]
    #[inline(always)]
    pub const fn intr_sec_status(self) -> INTR_SEC_STATUS {
        unsafe { <INTR_SEC_STATUS>::from_ptr(self.ptr.wrapping_add(556).cast()) }
    }
    #[doc = "0x230 - NA"]
    #[inline(always)]
    pub const fn intr_src_pass_in_sec_status_0(self) -> INTR_SRC_PASS_IN_SEC_STATUS_0 {
        unsafe { <INTR_SRC_PASS_IN_SEC_STATUS_0>::from_ptr(self.ptr.wrapping_add(560).cast()) }
    }
    #[doc = "0x234 - NA"]
    #[inline(always)]
    pub const fn intr_src_pass_in_sec_status_1(self) -> INTR_SRC_PASS_IN_SEC_STATUS_1 {
        unsafe { <INTR_SRC_PASS_IN_SEC_STATUS_1>::from_ptr(self.ptr.wrapping_add(564).cast()) }
    }
    #[doc = "0x238 - NA"]
    #[inline(always)]
    pub const fn intr_src_pass_in_sec_status_2(self) -> INTR_SRC_PASS_IN_SEC_STATUS_2 {
        unsafe { <INTR_SRC_PASS_IN_SEC_STATUS_2>::from_ptr(self.ptr.wrapping_add(568).cast()) }
    }
    #[doc = "0x23c - NA"]
    #[inline(always)]
    pub const fn intr_src_pass_in_sec_status_3(self) -> INTR_SRC_PASS_IN_SEC_STATUS_3 {
        unsafe { <INTR_SRC_PASS_IN_SEC_STATUS_3>::from_ptr(self.ptr.wrapping_add(572).cast()) }
    }
    #[doc = "0x240 - NA"]
    #[inline(always)]
    pub const fn intr_src_pass_in_sec_status_4(self) -> INTR_SRC_PASS_IN_SEC_STATUS_4 {
        unsafe { <INTR_SRC_PASS_IN_SEC_STATUS_4>::from_ptr(self.ptr.wrapping_add(576).cast()) }
    }
    #[doc = "0x3fc - NA"]
    #[inline(always)]
    pub const fn interrupt_reg_date(self) -> INTERRUPT_REG_DATE {
        unsafe { <INTERRUPT_REG_DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](core_0_intr_map::R), [`W`](core_0_intr_map::W)."]
pub type CORE_0_INTR_MAP = crate::Reg<core_0_intr_map::CORE_0_INTR_MAP_SPEC>;
#[doc = ""]
pub mod core_0_intr_map;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](core_0_intr_status::R)."]
pub type CORE_0_INTR_STATUS = crate::Reg<core_0_intr_status::CORE_0_INTR_STATUS_SPEC>;
#[doc = "NA"]
pub mod core_0_intr_status;
#[doc = "NA\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "NA"]
pub mod clock_gate;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](core_0_intr_status4::R)."]
pub type CORE_0_INTR_STATUS4 = crate::Reg<core_0_intr_status4::CORE_0_INTR_STATUS4_SPEC>;
#[doc = "NA"]
pub mod core_0_intr_status4;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](intr_sig_idx_assert_in_sec::R), [`W`](intr_sig_idx_assert_in_sec::W)."]
pub type INTR_SIG_IDX_ASSERT_IN_SEC =
    crate::Reg<intr_sig_idx_assert_in_sec::INTR_SIG_IDX_ASSERT_IN_SEC_SPEC>;
#[doc = "NA"]
pub mod intr_sig_idx_assert_in_sec;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](intr_sec_status::R)."]
pub type INTR_SEC_STATUS = crate::Reg<intr_sec_status::INTR_SEC_STATUS_SPEC>;
#[doc = "NA"]
pub mod intr_sec_status;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](intr_src_pass_in_sec_status_0::R)."]
pub type INTR_SRC_PASS_IN_SEC_STATUS_0 =
    crate::Reg<intr_src_pass_in_sec_status_0::INTR_SRC_PASS_IN_SEC_STATUS_0_SPEC>;
#[doc = "NA"]
pub mod intr_src_pass_in_sec_status_0;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](intr_src_pass_in_sec_status_1::R)."]
pub type INTR_SRC_PASS_IN_SEC_STATUS_1 =
    crate::Reg<intr_src_pass_in_sec_status_1::INTR_SRC_PASS_IN_SEC_STATUS_1_SPEC>;
#[doc = "NA"]
pub mod intr_src_pass_in_sec_status_1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](intr_src_pass_in_sec_status_2::R)."]
pub type INTR_SRC_PASS_IN_SEC_STATUS_2 =
    crate::Reg<intr_src_pass_in_sec_status_2::INTR_SRC_PASS_IN_SEC_STATUS_2_SPEC>;
#[doc = "NA"]
pub mod intr_src_pass_in_sec_status_2;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](intr_src_pass_in_sec_status_3::R)."]
pub type INTR_SRC_PASS_IN_SEC_STATUS_3 =
    crate::Reg<intr_src_pass_in_sec_status_3::INTR_SRC_PASS_IN_SEC_STATUS_3_SPEC>;
#[doc = "NA"]
pub mod intr_src_pass_in_sec_status_3;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](intr_src_pass_in_sec_status_4::R)."]
pub type INTR_SRC_PASS_IN_SEC_STATUS_4 =
    crate::Reg<intr_src_pass_in_sec_status_4::INTR_SRC_PASS_IN_SEC_STATUS_4_SPEC>;
#[doc = "NA"]
pub mod intr_src_pass_in_sec_status_4;
#[doc = "NA\n\nRead-write, reset value `0x0250_2280`. Fields: [`R`](interrupt_reg_date::R), [`W`](interrupt_reg_date::W)."]
pub type INTERRUPT_REG_DATE = crate::Reg<interrupt_reg_date::INTERRUPT_REG_DATE_SPEC>;
#[doc = "NA"]
pub mod interrupt_reg_date;
