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
    #[doc = "0x00..0x30 - Cluster UNIT%s, containing U?_CONF0, U?_CONF1, U?_CONF2"]
    #[inline(always)]
    pub const fn unit(self, n: usize) -> UNIT {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <UNIT>::from_ptr(self.ptr.wrapping_add(0 + n * 12).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x30 - Cluster UNIT%s, containing U?_CONF0, U?_CONF1, U?_CONF2"]
    #[inline(always)]
    pub fn unit_iter(self) -> crate::ArrayIter<UNIT> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 12, 4) }
    }
    #[doc = "0x30..0x40 - Counter value for unit %s"]
    #[inline(always)]
    pub const fn u_cnt(self, n: usize) -> U_CNT {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <U_CNT>::from_ptr(self.ptr.wrapping_add(48 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x30..0x40 - Counter value for unit %s"]
    #[inline(always)]
    pub fn u_cnt_iter(self) -> crate::ArrayIter<U_CNT> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(48), 4, 4) }
    }
    #[doc = "0x40 - Interrupt raw status register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Interrupt status register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50..0x60 - PNCT UNIT%s status register"]
    #[inline(always)]
    pub const fn u_status(self, n: usize) -> U_STATUS {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <U_STATUS>::from_ptr(self.ptr.wrapping_add(80 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x50..0x60 - PNCT UNIT%s status register"]
    #[inline(always)]
    pub fn u_status_iter(self) -> crate::ArrayIter<U_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(80), 4, 4) }
    }
    #[doc = "0x60 - Control register for all counters"]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Configuration register for unit $n's step value."]
    #[inline(always)]
    pub const fn u3_change_conf(self) -> U3_CHANGE_CONF {
        unsafe { <U3_CHANGE_CONF>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Configuration register for unit $n's step value."]
    #[inline(always)]
    pub const fn u2_change_conf(self) -> U2_CHANGE_CONF {
        unsafe { <U2_CHANGE_CONF>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - Configuration register for unit $n's step value."]
    #[inline(always)]
    pub const fn u1_change_conf(self) -> U1_CHANGE_CONF {
        unsafe { <U1_CHANGE_CONF>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Configuration register for unit $n's step value."]
    #[inline(always)]
    pub const fn u0_change_conf(self) -> U0_CHANGE_CONF {
        unsafe { <U0_CHANGE_CONF>::from_ptr(self.ptr.wrapping_add(112).cast()) }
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
#[doc = "Configuration register for unit $n's step value.\n\nRead-write, reset value `0`. Fields: [`R`](u3_change_conf::R), [`W`](u3_change_conf::W)."]
pub type U3_CHANGE_CONF = crate::Reg<u3_change_conf::U3_CHANGE_CONF_SPEC>;
#[doc = "Configuration register for unit $n's step value."]
pub mod u3_change_conf;
#[doc = "Configuration register for unit $n's step value.\n\nRead-write, reset value `0`. Fields: [`R`](u2_change_conf::R), [`W`](u2_change_conf::W)."]
pub type U2_CHANGE_CONF = crate::Reg<u2_change_conf::U2_CHANGE_CONF_SPEC>;
#[doc = "Configuration register for unit $n's step value."]
pub mod u2_change_conf;
#[doc = "Configuration register for unit $n's step value.\n\nRead-write, reset value `0`. Fields: [`R`](u1_change_conf::R), [`W`](u1_change_conf::W)."]
pub type U1_CHANGE_CONF = crate::Reg<u1_change_conf::U1_CHANGE_CONF_SPEC>;
#[doc = "Configuration register for unit $n's step value."]
pub mod u1_change_conf;
#[doc = "Configuration register for unit $n's step value.\n\nRead-write, reset value `0`. Fields: [`R`](u0_change_conf::R), [`W`](u0_change_conf::W)."]
pub type U0_CHANGE_CONF = crate::Reg<u0_change_conf::U0_CHANGE_CONF_SPEC>;
#[doc = "Configuration register for unit $n's step value."]
pub mod u0_change_conf;
#[doc = "PCNT version control register\n\nRead-write, reset value `0x0221_1301`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "PCNT version control register"]
pub mod date;
