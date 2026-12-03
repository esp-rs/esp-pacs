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
    #[doc = "0x00..0x40 - Cluster UNIT%s, containing U?_CONF0, U?_CONF1, U?_CONF2"]
    #[inline(always)]
    pub const fn unit(self, n: usize) -> UNIT {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <UNIT>::from_ptr(self.ptr.wrapping_add(0 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x40 - Cluster UNIT%s, containing U?_CONF0, U?_CONF1, U?_CONF2"]
    #[inline(always)]
    pub fn unit_iter(self) -> crate::ArrayIter<UNIT> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 16, 4) }
    }
    #[doc = "0x0c - Configuration register for unit $n's step value."]
    #[inline(always)]
    pub const fn u0_conf3(self) -> U0_CONF3 {
        unsafe { <U0_CONF3>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x1c - Configuration register for unit $n's step value."]
    #[inline(always)]
    pub const fn u1_conf3(self) -> U1_CONF3 {
        unsafe { <U1_CONF3>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x2c - Configuration register for unit $n's step value."]
    #[inline(always)]
    pub const fn u2_conf3(self) -> U2_CONF3 {
        unsafe { <U2_CONF3>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x3c - Configuration register for unit $n's step value."]
    #[inline(always)]
    pub const fn u3_conf3(self) -> U3_CONF3 {
        unsafe { <U3_CONF3>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40..0x50 - Counter value for unit %s"]
    #[inline(always)]
    pub const fn u_cnt(self, n: usize) -> U_CNT {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <U_CNT>::from_ptr(self.ptr.wrapping_add(64 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x40..0x50 - Counter value for unit %s"]
    #[inline(always)]
    pub fn u_cnt_iter(self) -> crate::ArrayIter<U_CNT> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(64), 4, 4) }
    }
    #[doc = "0x50 - Interrupt raw status register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Interrupt status register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60..0x70 - PNCT UNIT%s status register"]
    #[inline(always)]
    pub const fn u_status(self, n: usize) -> U_STATUS {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <U_STATUS>::from_ptr(self.ptr.wrapping_add(96 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x60..0x70 - PNCT UNIT%s status register"]
    #[inline(always)]
    pub fn u_status_iter(self) -> crate::ArrayIter<U_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(96), 4, 4) }
    }
    #[doc = "0x70 - Control register for all counters"]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0xfc - PCNT version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Cluster UNIT%s, containing U?_CONF0, U?_CONF1, U?_CONF2"]
pub use self::unit::UNIT;
#[doc = r"Cluster"]
#[doc = "Cluster UNIT%s, containing U?_CONF0, U?_CONF1, U?_CONF2"]
pub mod unit;
#[doc = "Configuration register for unit $n's step value.\n\nRead-write, reset value `0`. Fields: [`R`](u0_conf3::R), [`W`](u0_conf3::W)."]
pub type U0_CONF3 = crate::Reg<u0_conf3::U0_CONF3_SPEC>;
#[doc = "Configuration register for unit $n's step value."]
pub mod u0_conf3;
#[doc = "Configuration register for unit $n's step value.\n\nRead-write, reset value `0`. Fields: [`R`](u1_conf3::R), [`W`](u1_conf3::W)."]
pub type U1_CONF3 = crate::Reg<u1_conf3::U1_CONF3_SPEC>;
#[doc = "Configuration register for unit $n's step value."]
pub mod u1_conf3;
#[doc = "Configuration register for unit $n's step value.\n\nRead-write, reset value `0`. Fields: [`R`](u2_conf3::R), [`W`](u2_conf3::W)."]
pub type U2_CONF3 = crate::Reg<u2_conf3::U2_CONF3_SPEC>;
#[doc = "Configuration register for unit $n's step value."]
pub mod u2_conf3;
#[doc = "Configuration register for unit $n's step value.\n\nRead-write, reset value `0`. Fields: [`R`](u3_conf3::R), [`W`](u3_conf3::W)."]
pub type U3_CONF3 = crate::Reg<u3_conf3::U3_CONF3_SPEC>;
#[doc = "Configuration register for unit $n's step value."]
pub mod u3_conf3;
#[doc = "Counter value for unit %s\n\nRead-only, reset value `0`. Fields: [`R`](u_cnt::R)."]
pub type U_CNT = crate::Reg<u_cnt::U_CNT_SPEC>;
#[doc = "Counter value for unit %s"]
pub mod u_cnt;
#[doc = "Interrupt raw status register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Interrupt raw status register"]
pub mod int_raw;
#[doc = "Interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Interrupt status register"]
pub mod int_st;
#[doc = "Interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt enable register"]
pub mod int_ena;
#[doc = "Interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Interrupt clear register"]
pub mod int_clr;
#[doc = "PNCT UNIT%s status register\n\nRead-only, reset value `0`. Fields: [`R`](u_status::R)."]
pub type U_STATUS = crate::Reg<u_status::U_STATUS_SPEC>;
#[doc = "PNCT UNIT%s status register"]
pub mod u_status;
#[doc = "Control register for all counters\n\nRead-write, reset value `0x01`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "Control register for all counters"]
pub mod ctrl;
pub use crate::dma::{date, DATE};
