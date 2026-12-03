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
    #[doc = "0x00 - Configure brownout mode0"]
    #[inline(always)]
    pub const fn bod_mode0_cntl(self) -> BOD_MODE0_CNTL {
        unsafe { <BOD_MODE0_CNTL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Configure brownout mode1"]
    #[inline(always)]
    pub const fn bod_mode1_cntl(self) -> BOD_MODE1_CNTL {
        unsafe { <BOD_MODE1_CNTL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Configure power glitch"]
    #[inline(always)]
    pub const fn ck_glitch_cntl(self) -> CK_GLITCH_CNTL {
        unsafe { <CK_GLITCH_CNTL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - configure FIB REG"]
    #[inline(always)]
    pub const fn fib_enable(self) -> FIB_ENABLE {
        unsafe { <FIB_ENABLE>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - interrpt raw register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - interrpt status register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - interrpt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - interrpt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - lp interrupt raw register"]
    #[inline(always)]
    pub const fn lp_int_raw(self) -> LP_INT_RAW {
        unsafe { <LP_INT_RAW>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - lp interrupt status register"]
    #[inline(always)]
    pub const fn lp_int_st(self) -> LP_INT_ST {
        unsafe { <LP_INT_ST>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - lp interrupt enable register"]
    #[inline(always)]
    pub const fn lp_int_ena(self) -> LP_INT_ENA {
        unsafe { <LP_INT_ENA>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - lp interrupt clear register"]
    #[inline(always)]
    pub const fn lp_int_clr(self) -> LP_INT_CLR {
        unsafe { <LP_INT_CLR>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x3fc - version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Configure brownout mode0\n\nRead-write, reset value `0x0ffc_0100`. Fields: [`R`](bod_mode0_cntl::R), [`W`](bod_mode0_cntl::W)."]
pub type BOD_MODE0_CNTL = crate::Reg<bod_mode0_cntl::BOD_MODE0_CNTL_SPEC>;
#[doc = "Configure brownout mode0"]
pub mod bod_mode0_cntl;
#[doc = "Configure brownout mode1\n\nRead-write, reset value `0`. Fields: [`R`](bod_mode1_cntl::R), [`W`](bod_mode1_cntl::W)."]
pub type BOD_MODE1_CNTL = crate::Reg<bod_mode1_cntl::BOD_MODE1_CNTL_SPEC>;
#[doc = "Configure brownout mode1"]
pub mod bod_mode1_cntl;
#[doc = "Configure power glitch\n\nRead-write, reset value `0`. Fields: [`R`](ck_glitch_cntl::R), [`W`](ck_glitch_cntl::W)."]
pub type CK_GLITCH_CNTL = crate::Reg<ck_glitch_cntl::CK_GLITCH_CNTL_SPEC>;
#[doc = "Configure power glitch"]
pub mod ck_glitch_cntl;
#[doc = "configure FIB REG\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](fib_enable::R), [`W`](fib_enable::W)."]
pub type FIB_ENABLE = crate::Reg<fib_enable::FIB_ENABLE_SPEC>;
#[doc = "configure FIB REG"]
pub mod fib_enable;
#[doc = "interrpt raw register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "interrpt raw register"]
pub mod int_raw;
#[doc = "interrpt status register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "interrpt status register"]
pub mod int_st;
#[doc = "interrpt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "interrpt enable register"]
pub mod int_ena;
#[doc = "interrpt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "interrpt clear register"]
pub mod int_clr;
#[doc = "lp interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](lp_int_raw::R), [`W`](lp_int_raw::W)."]
pub type LP_INT_RAW = crate::Reg<lp_int_raw::LP_INT_RAW_SPEC>;
#[doc = "lp interrupt raw register"]
pub mod lp_int_raw;
#[doc = "lp interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](lp_int_st::R)."]
pub type LP_INT_ST = crate::Reg<lp_int_st::LP_INT_ST_SPEC>;
#[doc = "lp interrupt status register"]
pub mod lp_int_st;
#[doc = "lp interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](lp_int_ena::R), [`W`](lp_int_ena::W)."]
pub type LP_INT_ENA = crate::Reg<lp_int_ena::LP_INT_ENA_SPEC>;
#[doc = "lp interrupt enable register"]
pub mod lp_int_ena;
#[doc = "lp interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](lp_int_clr::W)."]
pub type LP_INT_CLR = crate::Reg<lp_int_clr::LP_INT_CLR_SPEC>;
#[doc = "lp interrupt clear register"]
pub mod lp_int_clr;
pub use crate::aes::{date, DATE};
