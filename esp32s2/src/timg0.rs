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
    #[doc = "0x00..0x48 - Cluster T%s, containing T?CONFIG, T?LO, T?HI, T?UPDATE, T?ALARMLO, T?ALARMHI, T?LOADLO, T?LOADHI, T?LOAD"]
    #[inline(always)]
    pub const fn t(self, n: usize) -> T {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <T>::from_ptr(self.ptr.wrapping_add(0 + n * 36).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x48 - Cluster T%s, containing T?CONFIG, T?LO, T?HI, T?UPDATE, T?ALARMLO, T?ALARMHI, T?LOADLO, T?LOADHI, T?LOAD"]
    #[inline(always)]
    pub fn t_iter(self) -> crate::ArrayIter<T> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 36, 2) }
    }
    #[doc = "0x48 - Watchdog timer configuration register"]
    #[inline(always)]
    pub const fn wdtconfig0(self) -> WDTCONFIG0 {
        unsafe { <WDTCONFIG0>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Watchdog timer prescaler register"]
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
    #[doc = "0x60 - Write to feed the watchdog timer"]
    #[inline(always)]
    pub const fn wdtfeed(self) -> WDTFEED {
        unsafe { <WDTFEED>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Watchdog write protect register"]
    #[inline(always)]
    pub const fn wdtwprotect(self) -> WDTWPROTECT {
        unsafe { <WDTWPROTECT>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - RTC calibration configuration register"]
    #[inline(always)]
    pub const fn rtccalicfg(self) -> RTCCALICFG {
        unsafe { <RTCCALICFG>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - RTC calibration configuration register 1"]
    #[inline(always)]
    pub const fn rtccalicfg1(self) -> RTCCALICFG1 {
        unsafe { <RTCCALICFG1>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - LACT configuration register"]
    #[inline(always)]
    pub const fn lactconfig(self) -> LACTCONFIG {
        unsafe { <LACTCONFIG>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - LACT RTC register"]
    #[inline(always)]
    pub const fn lactrtc(self) -> LACTRTC {
        unsafe { <LACTRTC>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - LACT low register"]
    #[inline(always)]
    pub const fn lactlo(self) -> LACTLO {
        unsafe { <LACTLO>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - LACT high register"]
    #[inline(always)]
    pub const fn lacthi(self) -> LACTHI {
        unsafe { <LACTHI>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - LACT update register"]
    #[inline(always)]
    pub const fn lactupdate(self) -> LACTUPDATE {
        unsafe { <LACTUPDATE>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - LACT alarm low register"]
    #[inline(always)]
    pub const fn lactalarmlo(self) -> LACTALARMLO {
        unsafe { <LACTALARMLO>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - LACT alarm high register"]
    #[inline(always)]
    pub const fn lactalarmhi(self) -> LACTALARMHI {
        unsafe { <LACTALARMHI>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - LACT load low register"]
    #[inline(always)]
    pub const fn lactloadlo(self) -> LACTLOADLO {
        unsafe { <LACTLOADLO>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - Timer LACT load high register"]
    #[inline(always)]
    pub const fn lactloadhi(self) -> LACTLOADHI {
        unsafe { <LACTLOADHI>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - Timer LACT load register"]
    #[inline(always)]
    pub const fn lactload(self) -> LACTLOAD {
        unsafe { <LACTLOAD>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - Interrupt enable bits"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - Raw interrupt status"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - Masked interrupt status"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - Interrupt clear bits"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - Timer group calibration register"]
    #[inline(always)]
    pub const fn rtccalicfg2(self) -> RTCCALICFG2 {
        unsafe { <RTCCALICFG2>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xf8 - Version control register"]
    #[inline(always)]
    pub const fn timers_date(self) -> TIMERS_DATE {
        unsafe { <TIMERS_DATE>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - Timer group clock gate register"]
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
#[doc = "Watchdog timer configuration register\n\nRead-write, reset value `0x0004_c000`. Fields: [`R`](wdtconfig0::R), [`W`](wdtconfig0::W)."]
pub type WDTCONFIG0 = crate::Reg<wdtconfig0::WDTCONFIG0_SPEC>;
#[doc = "Watchdog timer configuration register"]
pub mod wdtconfig0;
#[doc = "Watchdog timer prescaler register\n\nRead-write, reset value `0x0001_0000`. Fields: [`R`](wdtconfig1::R), [`W`](wdtconfig1::W)."]
pub type WDTCONFIG1 = crate::Reg<wdtconfig1::WDTCONFIG1_SPEC>;
#[doc = "Watchdog timer prescaler register"]
pub mod wdtconfig1;
#[doc = "Watchdog timer stage timeout value\n\nRead-write, reset value `0x018c_ba80`. Fields: [`R`](wdtconfig::R), [`W`](wdtconfig::W)."]
pub type WDTCONFIG = crate::Reg<wdtconfig::WDTCONFIG_SPEC>;
#[doc = "Watchdog timer stage timeout value"]
pub mod wdtconfig;
#[doc = "Write to feed the watchdog timer\n\nWrite-only, reset value `0`. Fields: [`W`](wdtfeed::W)."]
pub type WDTFEED = crate::Reg<wdtfeed::WDTFEED_SPEC>;
#[doc = "Write to feed the watchdog timer"]
pub mod wdtfeed;
#[doc = "Watchdog write protect register\n\nRead-write, reset value `0x50d8_3aa1`. Fields: [`R`](wdtwprotect::R), [`W`](wdtwprotect::W)."]
pub type WDTWPROTECT = crate::Reg<wdtwprotect::WDTWPROTECT_SPEC>;
#[doc = "Watchdog write protect register"]
pub mod wdtwprotect;
#[doc = "RTC calibration configuration register\n\nRead-write, reset value `0x0001_3000`. Fields: [`R`](rtccalicfg::R), [`W`](rtccalicfg::W)."]
pub type RTCCALICFG = crate::Reg<rtccalicfg::RTCCALICFG_SPEC>;
#[doc = "RTC calibration configuration register"]
pub mod rtccalicfg;
#[doc = "RTC calibration configuration register 1\n\nRead-only, reset value `0`. Fields: [`R`](rtccalicfg1::R)."]
pub type RTCCALICFG1 = crate::Reg<rtccalicfg1::RTCCALICFG1_SPEC>;
#[doc = "RTC calibration configuration register 1"]
pub mod rtccalicfg1;
#[doc = "LACT configuration register\n\nRead-write, reset value `0x6000_2300`. Fields: [`R`](lactconfig::R), [`W`](lactconfig::W)."]
pub type LACTCONFIG = crate::Reg<lactconfig::LACTCONFIG_SPEC>;
#[doc = "LACT configuration register"]
pub mod lactconfig;
#[doc = "LACT RTC register\n\nRead-write, reset value `0`. Fields: [`R`](lactrtc::R), [`W`](lactrtc::W)."]
pub type LACTRTC = crate::Reg<lactrtc::LACTRTC_SPEC>;
#[doc = "LACT RTC register"]
pub mod lactrtc;
#[doc = "LACT low register\n\nRead-only, reset value `0`. Fields: [`R`](lactlo::R)."]
pub type LACTLO = crate::Reg<lactlo::LACTLO_SPEC>;
#[doc = "LACT low register"]
pub mod lactlo;
#[doc = "LACT high register\n\nRead-only, reset value `0`. Fields: [`R`](lacthi::R)."]
pub type LACTHI = crate::Reg<lacthi::LACTHI_SPEC>;
#[doc = "LACT high register"]
pub mod lacthi;
#[doc = "LACT update register\n\nWrite-only, reset value `0`. Fields: [`W`](lactupdate::W)."]
pub type LACTUPDATE = crate::Reg<lactupdate::LACTUPDATE_SPEC>;
#[doc = "LACT update register"]
pub mod lactupdate;
#[doc = "LACT alarm low register\n\nRead-write, reset value `0`. Fields: [`R`](lactalarmlo::R), [`W`](lactalarmlo::W)."]
pub type LACTALARMLO = crate::Reg<lactalarmlo::LACTALARMLO_SPEC>;
#[doc = "LACT alarm low register"]
pub mod lactalarmlo;
#[doc = "LACT alarm high register\n\nRead-write, reset value `0`. Fields: [`R`](lactalarmhi::R), [`W`](lactalarmhi::W)."]
pub type LACTALARMHI = crate::Reg<lactalarmhi::LACTALARMHI_SPEC>;
#[doc = "LACT alarm high register"]
pub mod lactalarmhi;
#[doc = "LACT load low register\n\nRead-write, reset value `0`. Fields: [`R`](lactloadlo::R), [`W`](lactloadlo::W)."]
pub type LACTLOADLO = crate::Reg<lactloadlo::LACTLOADLO_SPEC>;
#[doc = "LACT load low register"]
pub mod lactloadlo;
#[doc = "Timer LACT load high register\n\nRead-write, reset value `0`. Fields: [`R`](lactloadhi::R), [`W`](lactloadhi::W)."]
pub type LACTLOADHI = crate::Reg<lactloadhi::LACTLOADHI_SPEC>;
#[doc = "Timer LACT load high register"]
pub mod lactloadhi;
#[doc = "Timer LACT load register\n\nWrite-only, reset value `0`. Fields: [`W`](lactload::W)."]
pub type LACTLOAD = crate::Reg<lactload::LACTLOAD_SPEC>;
#[doc = "Timer LACT load register"]
pub mod lactload;
#[doc = "Interrupt enable bits\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt enable bits"]
pub mod int_ena;
#[doc = "Raw interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Raw interrupt status"]
pub mod int_raw;
#[doc = "Masked interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Masked interrupt status"]
pub mod int_st;
#[doc = "Interrupt clear bits\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Interrupt clear bits"]
pub mod int_clr;
#[doc = "Timer group calibration register\n\nRead-write, reset value `0xffff_ff98`. Fields: [`R`](rtccalicfg2::R), [`W`](rtccalicfg2::W)."]
pub type RTCCALICFG2 = crate::Reg<rtccalicfg2::RTCCALICFG2_SPEC>;
#[doc = "Timer group calibration register"]
pub mod rtccalicfg2;
pub use crate::aes::{date as timers_date, DATE as TIMERS_DATE};
#[doc = "Timer group clock gate register\n\nRead-write, reset value `0`. Fields: [`R`](regclk::R), [`W`](regclk::W)."]
pub type REGCLK = crate::Reg<regclk::REGCLK_SPEC>;
#[doc = "Timer group clock gate register"]
pub mod regclk;
