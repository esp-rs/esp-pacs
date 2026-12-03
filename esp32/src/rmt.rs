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
    #[doc = "0x00..0x20 - "]
    #[inline(always)]
    pub const fn chdata(self, n: usize) -> CHDATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <CHDATA>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x20 - "]
    #[inline(always)]
    pub fn chdata_iter(self) -> crate::ArrayIter<CHDATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 8) }
    }
    #[doc = "0x20..0x40 - "]
    #[inline(always)]
    pub const fn chconf0(self, n: usize) -> CHCONF0 {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <CHCONF0>::from_ptr(self.ptr.wrapping_add(32 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x20..0x40 - "]
    #[inline(always)]
    pub fn chconf0_iter(self) -> crate::ArrayIter<CHCONF0> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(32), 8, 8) }
    }
    #[doc = "0x24..0x44 - "]
    #[inline(always)]
    pub const fn chconf1(self, n: usize) -> CHCONF1 {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <CHCONF1>::from_ptr(self.ptr.wrapping_add(36 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x24..0x44 - "]
    #[inline(always)]
    pub fn chconf1_iter(self) -> crate::ArrayIter<CHCONF1> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(36), 8, 8) }
    }
    #[doc = "0x60..0x80 - "]
    #[inline(always)]
    pub const fn chstatus(self, n: usize) -> CHSTATUS {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <CHSTATUS>::from_ptr(self.ptr.wrapping_add(96 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x60..0x80 - "]
    #[inline(always)]
    pub fn chstatus_iter(self) -> crate::ArrayIter<CHSTATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(96), 4, 8) }
    }
    #[doc = "0x80..0xa0 - "]
    #[inline(always)]
    pub const fn chaddr(self, n: usize) -> CHADDR {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <CHADDR>::from_ptr(self.ptr.wrapping_add(128 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x80..0xa0 - "]
    #[inline(always)]
    pub fn chaddr_iter(self) -> crate::ArrayIter<CHADDR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(128), 4, 8) }
    }
    #[doc = "0xa0 - "]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - "]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - "]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - "]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0..0xd0 - "]
    #[inline(always)]
    pub const fn chcarrier_duty(self, n: usize) -> CHCARRIER_DUTY {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <CHCARRIER_DUTY>::from_ptr(self.ptr.wrapping_add(176 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xb0..0xd0 - "]
    #[inline(always)]
    pub fn chcarrier_duty_iter(self) -> crate::ArrayIter<CHCARRIER_DUTY> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(176), 4, 8) }
    }
    #[doc = "0xd0..0xf0 - "]
    #[inline(always)]
    pub const fn ch_tx_lim(self, n: usize) -> CH_TX_LIM {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <CH_TX_LIM>::from_ptr(self.ptr.wrapping_add(208 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xd0..0xf0 - "]
    #[inline(always)]
    pub fn ch_tx_lim_iter(self) -> crate::ArrayIter<CH_TX_LIM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(208), 4, 8) }
    }
    #[doc = "0xf0 - "]
    #[inline(always)]
    pub const fn apb_conf(self) -> APB_CONF {
        unsafe { <APB_CONF>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xfc - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](chdata::R), [`W`](chdata::W)."]
pub type CHDATA = crate::Reg<chdata::CHDATA_SPEC>;
#[doc = ""]
pub mod chdata;
#[doc = "Read-write, reset value `0x3110_0002`. Fields: [`R`](chconf0::R), [`W`](chconf0::W)."]
pub type CHCONF0 = crate::Reg<chconf0::CHCONF0_SPEC>;
#[doc = ""]
pub mod chconf0;
#[doc = "Read-write, reset value `0x0f20`. Fields: [`R`](chconf1::R), [`W`](chconf1::W)."]
pub type CHCONF1 = crate::Reg<chconf1::CHCONF1_SPEC>;
#[doc = ""]
pub mod chconf1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](chstatus::R)."]
pub type CHSTATUS = crate::Reg<chstatus::CHSTATUS_SPEC>;
#[doc = ""]
pub mod chstatus;
#[doc = "Read-only, reset value `0`. Fields: [`R`](chaddr::R)."]
pub type CHADDR = crate::Reg<chaddr::CHADDR_SPEC>;
#[doc = ""]
pub mod chaddr;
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
#[doc = "Read-write, reset value `0x0040_0040`. Fields: [`R`](chcarrier_duty::R), [`W`](chcarrier_duty::W)."]
pub type CHCARRIER_DUTY = crate::Reg<chcarrier_duty::CHCARRIER_DUTY_SPEC>;
#[doc = ""]
pub mod chcarrier_duty;
#[doc = "Read-write, reset value `0x80`. Fields: [`R`](ch_tx_lim::R), [`W`](ch_tx_lim::W)."]
pub type CH_TX_LIM = crate::Reg<ch_tx_lim::CH_TX_LIM_SPEC>;
#[doc = ""]
pub mod ch_tx_lim;
#[doc = "Read-write, reset value `0`. Fields: [`R`](apb_conf::R), [`W`](apb_conf::W)."]
pub type APB_CONF = crate::Reg<apb_conf::APB_CONF_SPEC>;
#[doc = ""]
pub mod apb_conf;
pub use crate::apb_ctrl::{date, DATE};
