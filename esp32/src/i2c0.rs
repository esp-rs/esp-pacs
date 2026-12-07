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
    #[doc = "0x00 - "]
    #[inline(always)]
    pub const fn scl_low_period(self) -> SCL_LOW_PERIOD {
        unsafe { <SCL_LOW_PERIOD>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn ctr(self) -> CTR {
        unsafe { <CTR>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn sr(self) -> SR {
        unsafe { <SR>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn to(self) -> TO {
        unsafe { <TO>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn slave_addr(self) -> SLAVE_ADDR {
        unsafe { <SLAVE_ADDR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn rxfifo_st(self) -> RXFIFO_ST {
        unsafe { <RXFIFO_ST>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn fifo_conf(self) -> FIFO_CONF {
        unsafe { <FIFO_CONF>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn data(self) -> DATA {
        unsafe { <DATA>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - "]
    #[inline(always)]
    pub const fn sda_hold(self) -> SDA_HOLD {
        unsafe { <SDA_HOLD>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn sda_sample(self) -> SDA_SAMPLE {
        unsafe { <SDA_SAMPLE>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn scl_high_period(self) -> SCL_HIGH_PERIOD {
        unsafe { <SCL_HIGH_PERIOD>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn scl_start_hold(self) -> SCL_START_HOLD {
        unsafe { <SCL_START_HOLD>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn scl_rstart_setup(self) -> SCL_RSTART_SETUP {
        unsafe { <SCL_RSTART_SETUP>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn scl_stop_hold(self) -> SCL_STOP_HOLD {
        unsafe { <SCL_STOP_HOLD>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn scl_stop_setup(self) -> SCL_STOP_SETUP {
        unsafe { <SCL_STOP_SETUP>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn scl_filter_cfg(self) -> SCL_FILTER_CFG {
        unsafe { <SCL_FILTER_CFG>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - "]
    #[inline(always)]
    pub const fn sda_filter_cfg(self) -> SDA_FILTER_CFG {
        unsafe { <SDA_FILTER_CFG>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58..0x98 - "]
    #[inline(always)]
    pub const fn comd(self, n: usize) -> COMD {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <COMD>::from_ptr(self.ptr.wrapping_add(88 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x58..0x98 - "]
    #[inline(always)]
    pub fn comd_iter(self) -> crate::ArrayIter<COMD> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(88), 4, 16) }
    }
    #[doc = "0xf8 - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0x100 - "]
    #[inline(always)]
    pub const fn fifo_start_addr(self) -> FIFO_START_ADDR {
        unsafe { <FIFO_START_ADDR>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](scl_low_period::R), [`W`](scl_low_period::W)."]
pub type SCL_LOW_PERIOD = crate::Reg<scl_low_period::SCL_LOW_PERIOD_SPEC>;
#[doc = ""]
pub mod scl_low_period;
#[doc = "Read-write, reset value `0x03`. Fields: [`R`](ctr::R), [`W`](ctr::W)."]
pub type CTR = crate::Reg<ctr::CTR_SPEC>;
#[doc = ""]
pub mod ctr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](sr::R)."]
pub type SR = crate::Reg<sr::SR_SPEC>;
#[doc = ""]
pub mod sr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](to::R), [`W`](to::W)."]
pub type TO = crate::Reg<to::TO_SPEC>;
#[doc = ""]
pub mod to;
#[doc = "Read-write, reset value `0`. Fields: [`R`](slave_addr::R), [`W`](slave_addr::W)."]
pub type SLAVE_ADDR = crate::Reg<slave_addr::SLAVE_ADDR_SPEC>;
#[doc = ""]
pub mod slave_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](rxfifo_st::R)."]
pub type RXFIFO_ST = crate::Reg<rxfifo_st::RXFIFO_ST_SPEC>;
#[doc = ""]
pub mod rxfifo_st;
#[doc = "Read-write, reset value `0x0155_408b`. Fields: [`R`](fifo_conf::R), [`W`](fifo_conf::W)."]
pub type FIFO_CONF = crate::Reg<fifo_conf::FIFO_CONF_SPEC>;
#[doc = ""]
pub mod fifo_conf;
#[doc = "Read-only, reset value `0`. Fields: [`R`](data::R)."]
pub type DATA = crate::Reg<data::DATA_SPEC>;
#[doc = ""]
pub mod data;
#[doc = "Read-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = ""]
pub mod int_raw;
#[doc = "Write-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = ""]
pub mod int_clr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = ""]
pub mod int_ena;
#[doc = "Read-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = ""]
pub mod int_st;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sda_hold::R), [`W`](sda_hold::W)."]
pub type SDA_HOLD = crate::Reg<sda_hold::SDA_HOLD_SPEC>;
#[doc = ""]
pub mod sda_hold;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sda_sample::R), [`W`](sda_sample::W)."]
pub type SDA_SAMPLE = crate::Reg<sda_sample::SDA_SAMPLE_SPEC>;
#[doc = ""]
pub mod sda_sample;
#[doc = "Read-write, reset value `0`. Fields: [`R`](scl_high_period::R), [`W`](scl_high_period::W)."]
pub type SCL_HIGH_PERIOD = crate::Reg<scl_high_period::SCL_HIGH_PERIOD_SPEC>;
#[doc = ""]
pub mod scl_high_period;
#[doc = "Read-write, reset value `0x08`. Fields: [`R`](scl_start_hold::R), [`W`](scl_start_hold::W)."]
pub type SCL_START_HOLD = crate::Reg<scl_start_hold::SCL_START_HOLD_SPEC>;
#[doc = ""]
pub mod scl_start_hold;
#[doc = "Read-write, reset value `0x08`. Fields: [`R`](scl_rstart_setup::R), [`W`](scl_rstart_setup::W)."]
pub type SCL_RSTART_SETUP = crate::Reg<scl_rstart_setup::SCL_RSTART_SETUP_SPEC>;
#[doc = ""]
pub mod scl_rstart_setup;
#[doc = "Read-write, reset value `0`. Fields: [`R`](scl_stop_hold::R), [`W`](scl_stop_hold::W)."]
pub type SCL_STOP_HOLD = crate::Reg<scl_stop_hold::SCL_STOP_HOLD_SPEC>;
#[doc = ""]
pub mod scl_stop_hold;
#[doc = "Read-write, reset value `0`. Fields: [`R`](scl_stop_setup::R), [`W`](scl_stop_setup::W)."]
pub type SCL_STOP_SETUP = crate::Reg<scl_stop_setup::SCL_STOP_SETUP_SPEC>;
#[doc = ""]
pub mod scl_stop_setup;
#[doc = "Read-write, reset value `0x08`. Fields: [`R`](scl_filter_cfg::R), [`W`](scl_filter_cfg::W)."]
pub type SCL_FILTER_CFG = crate::Reg<scl_filter_cfg::SCL_FILTER_CFG_SPEC>;
#[doc = ""]
pub mod scl_filter_cfg;
#[doc = "Read-write, reset value `0x08`. Fields: [`R`](sda_filter_cfg::R), [`W`](sda_filter_cfg::W)."]
pub type SDA_FILTER_CFG = crate::Reg<sda_filter_cfg::SDA_FILTER_CFG_SPEC>;
#[doc = ""]
pub mod sda_filter_cfg;
#[doc = "Read-write, reset value `0`. Fields: [`R`](comd::R), [`W`](comd::W)."]
pub type COMD = crate::Reg<comd::COMD_SPEC>;
#[doc = ""]
pub mod comd;
pub use crate::apb_ctrl::{date, DATE};
#[doc = "Read-write, reset value `0`. Fields: [`R`](fifo_start_addr::R), [`W`](fifo_start_addr::W)."]
pub type FIFO_START_ADDR = crate::Reg<fifo_start_addr::FIFO_START_ADDR_SPEC>;
#[doc = ""]
pub mod fifo_start_addr;
