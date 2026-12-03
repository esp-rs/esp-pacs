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
    #[doc = "0x00..0xa0 - Cluster HSCH%s, containing HSCH?_CONF0, HSCH?_HPOINT, HSCH?_DUTY, HSCH?_CONF1, HSCH?_DUTY_R"]
    #[inline(always)]
    pub const fn hsch(self, n: usize) -> HSCH {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <HSCH>::from_ptr(self.ptr.wrapping_add(0 + n * 20).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0xa0 - Cluster HSCH%s, containing HSCH?_CONF0, HSCH?_HPOINT, HSCH?_DUTY, HSCH?_CONF1, HSCH?_DUTY_R"]
    #[inline(always)]
    pub fn hsch_iter(self) -> crate::ArrayIter<HSCH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 20, 8) }
    }
    #[doc = "0xa0..0x140 - Cluster LSCH%s, containing LSCH?_CONF0, LSCH?_HPOINT, LSCH?_DUTY, LSCH?_CONF1, LSCH?_DUTY_R"]
    #[inline(always)]
    pub const fn lsch(self, n: usize) -> LSCH {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <LSCH>::from_ptr(self.ptr.wrapping_add(160 + n * 20).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xa0..0x140 - Cluster LSCH%s, containing LSCH?_CONF0, LSCH?_HPOINT, LSCH?_DUTY, LSCH?_CONF1, LSCH?_DUTY_R"]
    #[inline(always)]
    pub fn lsch_iter(self) -> crate::ArrayIter<LSCH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(160), 20, 8) }
    }
    #[doc = "0x140..0x160 - Cluster HSTIMER%s, containing HSTIMER?_CONF, HSTIMER?_VALUE"]
    #[inline(always)]
    pub const fn hstimer(self, n: usize) -> HSTIMER {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <HSTIMER>::from_ptr(self.ptr.wrapping_add(320 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x140..0x160 - Cluster HSTIMER%s, containing HSTIMER?_CONF, HSTIMER?_VALUE"]
    #[inline(always)]
    pub fn hstimer_iter(self) -> crate::ArrayIter<HSTIMER> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(320), 8, 4) }
    }
    #[doc = "0x160..0x180 - Cluster LSTIMER%s, containing LSTIMER?_CONF, LSTIMER?_VALUE"]
    #[inline(always)]
    pub const fn lstimer(self, n: usize) -> LSTIMER {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <LSTIMER>::from_ptr(self.ptr.wrapping_add(352 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x160..0x180 - Cluster LSTIMER%s, containing LSTIMER?_CONF, LSTIMER?_VALUE"]
    #[inline(always)]
    pub fn lstimer_iter(self) -> crate::ArrayIter<LSTIMER> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(352), 8, 4) }
    }
    #[doc = "0x180 - "]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - "]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - "]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - "]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - "]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x1fc - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "Cluster HSCH%s, containing HSCH?_CONF0, HSCH?_HPOINT, HSCH?_DUTY, HSCH?_CONF1, HSCH?_DUTY_R"]
pub use self::hsch::HSCH;
#[doc = r"Cluster"]
#[doc = "Cluster HSCH%s, containing HSCH?_CONF0, HSCH?_HPOINT, HSCH?_DUTY, HSCH?_CONF1, HSCH?_DUTY_R"]
pub mod hsch;
#[doc = "Cluster LSCH%s, containing LSCH?_CONF0, LSCH?_HPOINT, LSCH?_DUTY, LSCH?_CONF1, LSCH?_DUTY_R"]
pub use self::lsch::LSCH;
#[doc = r"Cluster"]
#[doc = "Cluster LSCH%s, containing LSCH?_CONF0, LSCH?_HPOINT, LSCH?_DUTY, LSCH?_CONF1, LSCH?_DUTY_R"]
pub mod lsch;
#[doc = "Cluster HSTIMER%s, containing HSTIMER?_CONF, HSTIMER?_VALUE"]
pub use self::hstimer::HSTIMER;
#[doc = r"Cluster"]
#[doc = "Cluster HSTIMER%s, containing HSTIMER?_CONF, HSTIMER?_VALUE"]
pub mod hstimer;
#[doc = "Cluster LSTIMER%s, containing LSTIMER?_CONF, LSTIMER?_VALUE"]
pub use self::lstimer::LSTIMER;
#[doc = r"Cluster"]
#[doc = "Cluster LSTIMER%s, containing LSTIMER?_CONF, LSTIMER?_VALUE"]
pub mod lstimer;
#[doc = "Read-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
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
#[doc = "Read-write, reset value `0`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = ""]
pub mod conf;
pub use crate::apb_ctrl::{date, DATE};
