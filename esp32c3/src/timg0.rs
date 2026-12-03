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
    #[doc = "0x00..0x24 - Cluster T%s, containing T?CONFIG, T?LO, T?HI, T?UPDATE, T?ALARMLO, T?ALARMHI, T?LOADLO, T?LOADHI, T?LOAD"]
    #[inline(always)]
    pub const fn t(self, n: usize) -> T {
        #[allow(clippy::no_effect)]
        [(); 1][n];
        unsafe { <T>::from_ptr(self.ptr.wrapping_add(0 + n * 36).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x24 - Cluster T%s, containing T?CONFIG, T?LO, T?HI, T?UPDATE, T?ALARMLO, T?ALARMHI, T?LOADLO, T?LOADHI, T?LOAD"]
    #[inline(always)]
    pub fn t_iter(self) -> crate::ArrayIter<T> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 36, 1) }
    }
    #[doc = "0x48 - TIMG_WDTCONFIG0_REG."]
    #[inline(always)]
    pub const fn wdtconfig0(self) -> WDTCONFIG0 {
        unsafe { <WDTCONFIG0>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - TIMG_WDTCONFIG1_REG."]
    #[inline(always)]
    pub const fn wdtconfig1(self) -> WDTCONFIG1 {
        unsafe { <WDTCONFIG1>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50..0x60 - Watchdog timer stage timeout value"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `WDTCONFIG2` register.</div>"]
    #[inline(always)]
    pub const fn wdtconfig(self, n: usize) -> WDTCONFIG {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <WDTCONFIG>::from_ptr(self.ptr.wrapping_add(80 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x50..0x60 - Watchdog timer stage timeout value"]
    #[inline(always)]
    pub fn wdtconfig_iter(self) -> crate::ArrayIter<WDTCONFIG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(80), 4, 4) }
    }
    #[doc = "0x60 - TIMG_WDTFEED_REG."]
    #[inline(always)]
    pub const fn wdtfeed(self) -> WDTFEED {
        unsafe { <WDTFEED>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - TIMG_WDTWPROTECT_REG."]
    #[inline(always)]
    pub const fn wdtwprotect(self) -> WDTWPROTECT {
        unsafe { <WDTWPROTECT>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - TIMG_RTCCALICFG_REG."]
    #[inline(always)]
    pub const fn rtccalicfg(self) -> RTCCALICFG {
        unsafe { <RTCCALICFG>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - TIMG_RTCCALICFG1_REG."]
    #[inline(always)]
    pub const fn rtccalicfg1(self) -> RTCCALICFG1 {
        unsafe { <RTCCALICFG1>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - INT_ENA_TIMG_REG"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - INT_RAW_TIMG_REG"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - INT_ST_TIMG_REG"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - INT_CLR_TIMG_REG"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - TIMG_RTCCALICFG2_REG."]
    #[inline(always)]
    pub const fn rtccalicfg2(self) -> RTCCALICFG2 {
        unsafe { <RTCCALICFG2>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0xf8 - TIMG_NTIMG_DATE_REG."]
    #[inline(always)]
    pub const fn ntimg_date(self) -> NTIMG_DATE {
        unsafe { <NTIMG_DATE>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - TIMG_REGCLK_REG."]
    #[inline(always)]
    pub const fn regclk(self) -> REGCLK {
        unsafe { <REGCLK>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Cluster T%s, containing T?CONFIG, T?LO, T?HI, T?UPDATE, T?ALARMLO, T?ALARMHI, T?LOADLO, T?LOADHI, T?LOAD"]
pub use self::t::T;
#[doc = r"Cluster"]
#[doc = "Cluster T%s, containing T?CONFIG, T?LO, T?HI, T?UPDATE, T?ALARMLO, T?ALARMHI, T?LOADLO, T?LOADHI, T?LOAD"]
pub mod t;
#[doc = "TIMG_WDTCONFIG0_REG.\n\nRead-write, reset value `0x0004_c000`. Fields: [`R`](wdtconfig0::R), [`W`](wdtconfig0::W)."]
pub type WDTCONFIG0 = crate::Reg<wdtconfig0::WDTCONFIG0_SPEC>;
#[doc = "TIMG_WDTCONFIG0_REG."]
pub mod wdtconfig0;
#[doc = "TIMG_WDTCONFIG1_REG.\n\nRead-write, reset value `0x0001_0000`. Fields: [`R`](wdtconfig1::R), [`W`](wdtconfig1::W)."]
pub type WDTCONFIG1 = crate::Reg<wdtconfig1::WDTCONFIG1_SPEC>;
#[doc = "TIMG_WDTCONFIG1_REG."]
pub mod wdtconfig1;
#[doc = "Watchdog timer stage timeout value\n\nRead-write, reset value `0x018c_ba80`. Fields: [`R`](wdtconfig::R), [`W`](wdtconfig::W)."]
pub type WDTCONFIG = crate::Reg<wdtconfig::WDTCONFIG_SPEC>;
#[doc = "Watchdog timer stage timeout value"]
pub mod wdtconfig;
#[doc = "TIMG_WDTFEED_REG.\n\nWrite-only, reset value `0`. Fields: [`W`](wdtfeed::W)."]
pub type WDTFEED = crate::Reg<wdtfeed::WDTFEED_SPEC>;
#[doc = "TIMG_WDTFEED_REG."]
pub mod wdtfeed;
#[doc = "TIMG_WDTWPROTECT_REG.\n\nRead-write, reset value `0x50d8_3aa1`. Fields: [`R`](wdtwprotect::R), [`W`](wdtwprotect::W)."]
pub type WDTWPROTECT = crate::Reg<wdtwprotect::WDTWPROTECT_SPEC>;
#[doc = "TIMG_WDTWPROTECT_REG."]
pub mod wdtwprotect;
#[doc = "TIMG_RTCCALICFG_REG.\n\nRead-write, reset value `0x0001_3000`. Fields: [`R`](rtccalicfg::R), [`W`](rtccalicfg::W)."]
pub type RTCCALICFG = crate::Reg<rtccalicfg::RTCCALICFG_SPEC>;
#[doc = "TIMG_RTCCALICFG_REG."]
pub mod rtccalicfg;
#[doc = "TIMG_RTCCALICFG1_REG.\n\nRead-only, reset value `0`. Fields: [`R`](rtccalicfg1::R)."]
pub type RTCCALICFG1 = crate::Reg<rtccalicfg1::RTCCALICFG1_SPEC>;
#[doc = "TIMG_RTCCALICFG1_REG."]
pub mod rtccalicfg1;
#[doc = "INT_ENA_TIMG_REG\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "INT_ENA_TIMG_REG"]
pub mod int_ena;
#[doc = "INT_RAW_TIMG_REG\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "INT_RAW_TIMG_REG"]
pub mod int_raw;
#[doc = "INT_ST_TIMG_REG\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "INT_ST_TIMG_REG"]
pub mod int_st;
#[doc = "INT_CLR_TIMG_REG\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "INT_CLR_TIMG_REG"]
pub mod int_clr;
#[doc = "TIMG_RTCCALICFG2_REG.\n\nRead-write, reset value `0xffff_ff98`. Fields: [`R`](rtccalicfg2::R), [`W`](rtccalicfg2::W)."]
pub type RTCCALICFG2 = crate::Reg<rtccalicfg2::RTCCALICFG2_SPEC>;
#[doc = "TIMG_RTCCALICFG2_REG."]
pub mod rtccalicfg2;
pub use crate::aes::{date as ntimg_date, DATE as NTIMG_DATE};
#[doc = "TIMG_REGCLK_REG.\n\nRead-write, reset value `0x6000_0000`. Fields: [`R`](regclk::R), [`W`](regclk::W)."]
pub type REGCLK = crate::Reg<regclk::REGCLK_SPEC>;
#[doc = "TIMG_REGCLK_REG."]
pub mod regclk;
