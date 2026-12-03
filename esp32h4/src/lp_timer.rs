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
    #[doc = "0x00 - RTC timer threshold low bits register0"]
    #[inline(always)]
    pub const fn tar0_low(self) -> TAR0_LOW {
        unsafe { <TAR0_LOW>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - RTC timer enable register0"]
    #[inline(always)]
    pub const fn tar0_high(self) -> TAR0_HIGH {
        unsafe { <TAR0_HIGH>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - RTC timer threshold low bits register1"]
    #[inline(always)]
    pub const fn tar1_low(self) -> TAR1_LOW {
        unsafe { <TAR1_LOW>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - RTC timer threshold high bits register0"]
    #[inline(always)]
    pub const fn tar1_high(self) -> TAR1_HIGH {
        unsafe { <TAR1_HIGH>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - RTC timer update control register"]
    #[inline(always)]
    pub const fn update(self) -> UPDATE {
        unsafe { <UPDATE>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - RTC timer buffer0 low bits register"]
    #[inline(always)]
    pub const fn main_buf0_low(self) -> MAIN_BUF0_LOW {
        unsafe { <MAIN_BUF0_LOW>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - RTC timer buffer0 high bits register"]
    #[inline(always)]
    pub const fn main_buf0_high(self) -> MAIN_BUF0_HIGH {
        unsafe { <MAIN_BUF0_HIGH>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - RTC timer buffer1 low bits register"]
    #[inline(always)]
    pub const fn main_buf1_low(self) -> MAIN_BUF1_LOW {
        unsafe { <MAIN_BUF1_LOW>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - RTC timer buffer1 high bits register"]
    #[inline(always)]
    pub const fn main_buf1_high(self) -> MAIN_BUF1_HIGH {
        unsafe { <MAIN_BUF1_HIGH>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn main_overflow(self) -> MAIN_OVERFLOW {
        unsafe { <MAIN_OVERFLOW>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - RTC timer interrupt raw register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - RTC timer interrupt status register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - RTC timer interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - RTC timer interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - RTC timer interrupt raw register(For ULP)"]
    #[inline(always)]
    pub const fn lp_int_raw(self) -> LP_INT_RAW {
        unsafe { <LP_INT_RAW>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - RTC timer interrupt status register(For ULP)"]
    #[inline(always)]
    pub const fn lp_int_st(self) -> LP_INT_ST {
        unsafe { <LP_INT_ST>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - RTC timer interrupt enable register(For ULP)"]
    #[inline(always)]
    pub const fn lp_int_ena(self) -> LP_INT_ENA {
        unsafe { <LP_INT_ENA>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - RTC timer interrupt clear register(For ULP)"]
    #[inline(always)]
    pub const fn lp_int_clr(self) -> LP_INT_CLR {
        unsafe { <LP_INT_CLR>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x3fc - Date register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "RTC timer threshold low bits register0\n\nRead-write, reset value `0`. Fields: [`R`](tar0_low::R), [`W`](tar0_low::W)."]
pub type TAR0_LOW = crate::Reg<tar0_low::TAR0_LOW_SPEC>;
#[doc = "RTC timer threshold low bits register0"]
pub mod tar0_low;
#[doc = "RTC timer enable register0\n\nRead-write, reset value `0`. Fields: [`R`](tar0_high::R), [`W`](tar0_high::W)."]
pub type TAR0_HIGH = crate::Reg<tar0_high::TAR0_HIGH_SPEC>;
#[doc = "RTC timer enable register0"]
pub mod tar0_high;
#[doc = "RTC timer threshold low bits register1\n\nRead-write, reset value `0`. Fields: [`R`](tar1_low::R), [`W`](tar1_low::W)."]
pub type TAR1_LOW = crate::Reg<tar1_low::TAR1_LOW_SPEC>;
#[doc = "RTC timer threshold low bits register1"]
pub mod tar1_low;
#[doc = "RTC timer threshold high bits register0\n\nRead-write, reset value `0`. Fields: [`R`](tar1_high::R), [`W`](tar1_high::W)."]
pub type TAR1_HIGH = crate::Reg<tar1_high::TAR1_HIGH_SPEC>;
#[doc = "RTC timer threshold high bits register0"]
pub mod tar1_high;
#[doc = "RTC timer update control register\n\nRead-write, reset value `0`. Fields: [`R`](update::R), [`W`](update::W)."]
pub type UPDATE = crate::Reg<update::UPDATE_SPEC>;
#[doc = "RTC timer update control register"]
pub mod update;
#[doc = "RTC timer buffer0 low bits register\n\nRead-only, reset value `0`. Fields: [`R`](main_buf0_low::R)."]
pub type MAIN_BUF0_LOW = crate::Reg<main_buf0_low::MAIN_BUF0_LOW_SPEC>;
#[doc = "RTC timer buffer0 low bits register"]
pub mod main_buf0_low;
#[doc = "RTC timer buffer0 high bits register\n\nRead-only, reset value `0`. Fields: [`R`](main_buf0_high::R)."]
pub type MAIN_BUF0_HIGH = crate::Reg<main_buf0_high::MAIN_BUF0_HIGH_SPEC>;
#[doc = "RTC timer buffer0 high bits register"]
pub mod main_buf0_high;
#[doc = "RTC timer buffer1 low bits register\n\nRead-only, reset value `0`. Fields: [`R`](main_buf1_low::R)."]
pub type MAIN_BUF1_LOW = crate::Reg<main_buf1_low::MAIN_BUF1_LOW_SPEC>;
#[doc = "RTC timer buffer1 low bits register"]
pub mod main_buf1_low;
#[doc = "RTC timer buffer1 high bits register\n\nRead-only, reset value `0`. Fields: [`R`](main_buf1_high::R)."]
pub type MAIN_BUF1_HIGH = crate::Reg<main_buf1_high::MAIN_BUF1_HIGH_SPEC>;
#[doc = "RTC timer buffer1 high bits register"]
pub mod main_buf1_high;
#[doc = "Write-only, reset value `0`. Fields: [`W`](main_overflow::W)."]
pub type MAIN_OVERFLOW = crate::Reg<main_overflow::MAIN_OVERFLOW_SPEC>;
#[doc = ""]
pub mod main_overflow;
#[doc = "RTC timer interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "RTC timer interrupt raw register"]
pub mod int_raw;
#[doc = "RTC timer interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "RTC timer interrupt status register"]
pub mod int_st;
#[doc = "RTC timer interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "RTC timer interrupt enable register"]
pub mod int_ena;
#[doc = "RTC timer interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "RTC timer interrupt clear register"]
pub mod int_clr;
#[doc = "RTC timer interrupt raw register(For ULP)\n\nRead-write, reset value `0`. Fields: [`R`](lp_int_raw::R), [`W`](lp_int_raw::W)."]
pub type LP_INT_RAW = crate::Reg<lp_int_raw::LP_INT_RAW_SPEC>;
#[doc = "RTC timer interrupt raw register(For ULP)"]
pub mod lp_int_raw;
#[doc = "RTC timer interrupt status register(For ULP)\n\nRead-only, reset value `0`. Fields: [`R`](lp_int_st::R)."]
pub type LP_INT_ST = crate::Reg<lp_int_st::LP_INT_ST_SPEC>;
#[doc = "RTC timer interrupt status register(For ULP)"]
pub mod lp_int_st;
#[doc = "RTC timer interrupt enable register(For ULP)\n\nRead-write, reset value `0`. Fields: [`R`](lp_int_ena::R), [`W`](lp_int_ena::W)."]
pub type LP_INT_ENA = crate::Reg<lp_int_ena::LP_INT_ENA_SPEC>;
#[doc = "RTC timer interrupt enable register(For ULP)"]
pub mod lp_int_ena;
#[doc = "RTC timer interrupt clear register(For ULP)\n\nWrite-only, reset value `0`. Fields: [`W`](lp_int_clr::W)."]
pub type LP_INT_CLR = crate::Reg<lp_int_clr::LP_INT_CLR_SPEC>;
#[doc = "RTC timer interrupt clear register(For ULP)"]
pub mod lp_int_clr;
pub use crate::dma::{date, DATE};
