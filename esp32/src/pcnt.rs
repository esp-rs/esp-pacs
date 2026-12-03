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
    #[doc = "0x00..0x60 - Cluster UNIT%s, containing U?_CONF0, U?_CONF1, U?_CONF2"]
    #[inline(always)]
    pub const fn unit(self, n: usize) -> UNIT {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <UNIT>::from_ptr(self.ptr.wrapping_add(0 + n * 12).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x60 - Cluster UNIT%s, containing U?_CONF0, U?_CONF1, U?_CONF2"]
    #[inline(always)]
    pub fn unit_iter(self) -> crate::ArrayIter<UNIT> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 12, 8) }
    }
    #[doc = "0x60..0x80 - "]
    #[inline(always)]
    pub const fn u_cnt(self, n: usize) -> U_CNT {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <U_CNT>::from_ptr(self.ptr.wrapping_add(96 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x60..0x80 - "]
    #[inline(always)]
    pub fn u_cnt_iter(self) -> crate::ArrayIter<U_CNT> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(96), 4, 8) }
    }
    #[doc = "0x80 - "]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - "]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - "]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - "]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90..0xb0 - "]
    #[inline(always)]
    pub const fn u_status(self, n: usize) -> U_STATUS {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <U_STATUS>::from_ptr(self.ptr.wrapping_add(144 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x90..0xb0 - "]
    #[inline(always)]
    pub fn u_status_iter(self) -> crate::ArrayIter<U_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(144), 4, 8) }
    }
    #[doc = "0xb0 - "]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xfc - "]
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
#[doc = "Read-only, reset value `0`. Fields: [`R`](u_cnt::R)."]
pub type U_CNT = crate::Reg<u_cnt::U_CNT_SPEC>;
#[doc = ""]
pub mod u_cnt;
#[doc = "Read-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = ""]
pub mod int_raw;
#[doc = "Read-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = ""]
pub mod int_st;
#[doc = "Read-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = ""]
pub mod int_ena;
#[doc = "Write-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = ""]
pub mod int_clr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](u_status::R), [`W`](u_status::W)."]
pub type U_STATUS = crate::Reg<u_status::U_STATUS_SPEC>;
#[doc = ""]
pub mod u_status;
#[doc = "Read-write, reset value `0x5555`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = ""]
pub mod ctrl;
pub use crate::apb_ctrl::{date, DATE};
