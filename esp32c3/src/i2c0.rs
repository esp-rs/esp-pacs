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
    #[doc = "0x00 - I2C_SCL_LOW_PERIOD_REG"]
    #[inline(always)]
    pub const fn scl_low_period(self) -> SCL_LOW_PERIOD {
        unsafe { <SCL_LOW_PERIOD>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - I2C_CTR_REG"]
    #[inline(always)]
    pub const fn ctr(self) -> CTR {
        unsafe { <CTR>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - I2C_SR_REG"]
    #[inline(always)]
    pub const fn sr(self) -> SR {
        unsafe { <SR>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - I2C_TO_REG"]
    #[inline(always)]
    pub const fn to(self) -> TO {
        unsafe { <TO>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - I2C_SLAVE_ADDR_REG"]
    #[inline(always)]
    pub const fn slave_addr(self) -> SLAVE_ADDR {
        unsafe { <SLAVE_ADDR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - I2C_FIFO_ST_REG"]
    #[inline(always)]
    pub const fn fifo_st(self) -> FIFO_ST {
        unsafe { <FIFO_ST>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - I2C_FIFO_CONF_REG"]
    #[inline(always)]
    pub const fn fifo_conf(self) -> FIFO_CONF {
        unsafe { <FIFO_CONF>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - I2C_FIFO_DATA_REG"]
    #[inline(always)]
    pub const fn data(self) -> DATA {
        unsafe { <DATA>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - I2C_INT_RAW_REG"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - I2C_INT_CLR_REG"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - I2C_INT_ENA_REG"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - I2C_INT_STATUS_REG"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - I2C_SDA_HOLD_REG"]
    #[inline(always)]
    pub const fn sda_hold(self) -> SDA_HOLD {
        unsafe { <SDA_HOLD>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - I2C_SDA_SAMPLE_REG"]
    #[inline(always)]
    pub const fn sda_sample(self) -> SDA_SAMPLE {
        unsafe { <SDA_SAMPLE>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - I2C_SCL_HIGH_PERIOD_REG"]
    #[inline(always)]
    pub const fn scl_high_period(self) -> SCL_HIGH_PERIOD {
        unsafe { <SCL_HIGH_PERIOD>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x40 - I2C_SCL_START_HOLD_REG"]
    #[inline(always)]
    pub const fn scl_start_hold(self) -> SCL_START_HOLD {
        unsafe { <SCL_START_HOLD>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - I2C_SCL_RSTART_SETUP_REG"]
    #[inline(always)]
    pub const fn scl_rstart_setup(self) -> SCL_RSTART_SETUP {
        unsafe { <SCL_RSTART_SETUP>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - I2C_SCL_STOP_HOLD_REG"]
    #[inline(always)]
    pub const fn scl_stop_hold(self) -> SCL_STOP_HOLD {
        unsafe { <SCL_STOP_HOLD>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - I2C_SCL_STOP_SETUP_REG"]
    #[inline(always)]
    pub const fn scl_stop_setup(self) -> SCL_STOP_SETUP {
        unsafe { <SCL_STOP_SETUP>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - I2C_FILTER_CFG_REG"]
    #[inline(always)]
    pub const fn filter_cfg(self) -> FILTER_CFG {
        unsafe { <FILTER_CFG>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - I2C_CLK_CONF_REG"]
    #[inline(always)]
    pub const fn clk_conf(self) -> CLK_CONF {
        unsafe { <CLK_CONF>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58..0x78 - I2C_COMD%s_REG"]
    #[inline(always)]
    pub const fn comd(self, n: usize) -> COMD {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <COMD>::from_ptr(self.ptr.wrapping_add(88 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x58..0x78 - I2C_COMD%s_REG"]
    #[inline(always)]
    pub fn comd_iter(self) -> crate::ArrayIter<COMD> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(88), 4, 8) }
    }
    #[doc = "0x78 - I2C_SCL_ST_TIME_OUT_REG"]
    #[inline(always)]
    pub const fn scl_st_time_out(self) -> SCL_ST_TIME_OUT {
        unsafe { <SCL_ST_TIME_OUT>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - I2C_SCL_MAIN_ST_TIME_OUT_REG"]
    #[inline(always)]
    pub const fn scl_main_st_time_out(self) -> SCL_MAIN_ST_TIME_OUT {
        unsafe { <SCL_MAIN_ST_TIME_OUT>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - I2C_SCL_SP_CONF_REG"]
    #[inline(always)]
    pub const fn scl_sp_conf(self) -> SCL_SP_CONF {
        unsafe { <SCL_SP_CONF>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - I2C_SCL_STRETCH_CONF_REG"]
    #[inline(always)]
    pub const fn scl_stretch_conf(self) -> SCL_STRETCH_CONF {
        unsafe { <SCL_STRETCH_CONF>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0xf8 - I2C_DATE_REG"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0x100 - I2C_TXFIFO_START_ADDR_REG"]
    #[inline(always)]
    pub const fn txfifo_start_addr(self) -> TXFIFO_START_ADDR {
        unsafe { <TXFIFO_START_ADDR>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x180 - I2C_RXFIFO_START_ADDR_REG"]
    #[inline(always)]
    pub const fn rxfifo_start_addr(self) -> RXFIFO_START_ADDR {
        unsafe { <RXFIFO_START_ADDR>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
}
#[doc = "I2C_SCL_LOW_PERIOD_REG\n\nRead-write, reset value `0`. Fields: [`R`](scl_low_period::R), [`W`](scl_low_period::W)."]
pub type SCL_LOW_PERIOD = crate::Reg<scl_low_period::SCL_LOW_PERIOD_SPEC>;
#[doc = "I2C_SCL_LOW_PERIOD_REG"]
pub mod scl_low_period;
#[doc = "I2C_CTR_REG\n\nRead-write, reset value `0x020b`. Fields: [`R`](ctr::R), [`W`](ctr::W)."]
pub type CTR = crate::Reg<ctr::CTR_SPEC>;
#[doc = "I2C_CTR_REG"]
pub mod ctr;
#[doc = "I2C_SR_REG\n\nRead-only, reset value `0xc000`. Fields: [`R`](sr::R)."]
pub type SR = crate::Reg<sr::SR_SPEC>;
#[doc = "I2C_SR_REG"]
pub mod sr;
#[doc = "I2C_TO_REG\n\nRead-write, reset value `0x10`. Fields: [`R`](to::R), [`W`](to::W)."]
pub type TO = crate::Reg<to::TO_SPEC>;
#[doc = "I2C_TO_REG"]
pub mod to;
#[doc = "I2C_SLAVE_ADDR_REG\n\nRead-write, reset value `0`. Fields: [`R`](slave_addr::R), [`W`](slave_addr::W)."]
pub type SLAVE_ADDR = crate::Reg<slave_addr::SLAVE_ADDR_SPEC>;
#[doc = "I2C_SLAVE_ADDR_REG"]
pub mod slave_addr;
#[doc = "I2C_FIFO_ST_REG\n\nRead-only, reset value `0`. Fields: [`R`](fifo_st::R)."]
pub type FIFO_ST = crate::Reg<fifo_st::FIFO_ST_SPEC>;
#[doc = "I2C_FIFO_ST_REG"]
pub mod fifo_st;
#[doc = "I2C_FIFO_CONF_REG\n\nRead-write, reset value `0x408b`. Fields: [`R`](fifo_conf::R), [`W`](fifo_conf::W)."]
pub type FIFO_CONF = crate::Reg<fifo_conf::FIFO_CONF_SPEC>;
#[doc = "I2C_FIFO_CONF_REG"]
pub mod fifo_conf;
#[doc = "I2C_FIFO_DATA_REG\n\nRead-write, reset value `0`. Fields: [`R`](data::R), [`W`](data::W)."]
pub type DATA = crate::Reg<data::DATA_SPEC>;
#[doc = "I2C_FIFO_DATA_REG"]
pub mod data;
#[doc = "I2C_INT_RAW_REG\n\nRead-only, reset value `0x02`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "I2C_INT_RAW_REG"]
pub mod int_raw;
#[doc = "I2C_INT_CLR_REG\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "I2C_INT_CLR_REG"]
pub mod int_clr;
#[doc = "I2C_INT_ENA_REG\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "I2C_INT_ENA_REG"]
pub mod int_ena;
#[doc = "I2C_INT_STATUS_REG\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "I2C_INT_STATUS_REG"]
pub mod int_st;
#[doc = "I2C_SDA_HOLD_REG\n\nRead-write, reset value `0`. Fields: [`R`](sda_hold::R), [`W`](sda_hold::W)."]
pub type SDA_HOLD = crate::Reg<sda_hold::SDA_HOLD_SPEC>;
#[doc = "I2C_SDA_HOLD_REG"]
pub mod sda_hold;
#[doc = "I2C_SDA_SAMPLE_REG\n\nRead-write, reset value `0`. Fields: [`R`](sda_sample::R), [`W`](sda_sample::W)."]
pub type SDA_SAMPLE = crate::Reg<sda_sample::SDA_SAMPLE_SPEC>;
#[doc = "I2C_SDA_SAMPLE_REG"]
pub mod sda_sample;
#[doc = "I2C_SCL_HIGH_PERIOD_REG\n\nRead-write, reset value `0`. Fields: [`R`](scl_high_period::R), [`W`](scl_high_period::W)."]
pub type SCL_HIGH_PERIOD = crate::Reg<scl_high_period::SCL_HIGH_PERIOD_SPEC>;
#[doc = "I2C_SCL_HIGH_PERIOD_REG"]
pub mod scl_high_period;
#[doc = "I2C_SCL_START_HOLD_REG\n\nRead-write, reset value `0x08`. Fields: [`R`](scl_start_hold::R), [`W`](scl_start_hold::W)."]
pub type SCL_START_HOLD = crate::Reg<scl_start_hold::SCL_START_HOLD_SPEC>;
#[doc = "I2C_SCL_START_HOLD_REG"]
pub mod scl_start_hold;
#[doc = "I2C_SCL_RSTART_SETUP_REG\n\nRead-write, reset value `0x08`. Fields: [`R`](scl_rstart_setup::R), [`W`](scl_rstart_setup::W)."]
pub type SCL_RSTART_SETUP = crate::Reg<scl_rstart_setup::SCL_RSTART_SETUP_SPEC>;
#[doc = "I2C_SCL_RSTART_SETUP_REG"]
pub mod scl_rstart_setup;
#[doc = "I2C_SCL_STOP_HOLD_REG\n\nRead-write, reset value `0x08`. Fields: [`R`](scl_stop_hold::R), [`W`](scl_stop_hold::W)."]
pub type SCL_STOP_HOLD = crate::Reg<scl_stop_hold::SCL_STOP_HOLD_SPEC>;
#[doc = "I2C_SCL_STOP_HOLD_REG"]
pub mod scl_stop_hold;
#[doc = "I2C_SCL_STOP_SETUP_REG\n\nRead-write, reset value `0x08`. Fields: [`R`](scl_stop_setup::R), [`W`](scl_stop_setup::W)."]
pub type SCL_STOP_SETUP = crate::Reg<scl_stop_setup::SCL_STOP_SETUP_SPEC>;
#[doc = "I2C_SCL_STOP_SETUP_REG"]
pub mod scl_stop_setup;
#[doc = "I2C_FILTER_CFG_REG\n\nRead-write, reset value `0x0300`. Fields: [`R`](filter_cfg::R), [`W`](filter_cfg::W)."]
pub type FILTER_CFG = crate::Reg<filter_cfg::FILTER_CFG_SPEC>;
#[doc = "I2C_FILTER_CFG_REG"]
pub mod filter_cfg;
#[doc = "I2C_CLK_CONF_REG\n\nRead-write, reset value `0x0020_0000`. Fields: [`R`](clk_conf::R), [`W`](clk_conf::W)."]
pub type CLK_CONF = crate::Reg<clk_conf::CLK_CONF_SPEC>;
#[doc = "I2C_CLK_CONF_REG"]
pub mod clk_conf;
#[doc = "I2C_COMD%s_REG\n\nRead-write, reset value `0`. Fields: [`R`](comd::R), [`W`](comd::W)."]
pub type COMD = crate::Reg<comd::COMD_SPEC>;
#[doc = "I2C_COMD%s_REG"]
pub mod comd;
#[doc = "I2C_SCL_ST_TIME_OUT_REG\n\nRead-write, reset value `0x10`. Fields: [`R`](scl_st_time_out::R), [`W`](scl_st_time_out::W)."]
pub type SCL_ST_TIME_OUT = crate::Reg<scl_st_time_out::SCL_ST_TIME_OUT_SPEC>;
#[doc = "I2C_SCL_ST_TIME_OUT_REG"]
pub mod scl_st_time_out;
#[doc = "I2C_SCL_MAIN_ST_TIME_OUT_REG\n\nRead-write, reset value `0x10`. Fields: [`R`](scl_main_st_time_out::R), [`W`](scl_main_st_time_out::W)."]
pub type SCL_MAIN_ST_TIME_OUT = crate::Reg<scl_main_st_time_out::SCL_MAIN_ST_TIME_OUT_SPEC>;
#[doc = "I2C_SCL_MAIN_ST_TIME_OUT_REG"]
pub mod scl_main_st_time_out;
#[doc = "I2C_SCL_SP_CONF_REG\n\nRead-write, reset value `0`. Fields: [`R`](scl_sp_conf::R), [`W`](scl_sp_conf::W)."]
pub type SCL_SP_CONF = crate::Reg<scl_sp_conf::SCL_SP_CONF_SPEC>;
#[doc = "I2C_SCL_SP_CONF_REG"]
pub mod scl_sp_conf;
#[doc = "I2C_SCL_STRETCH_CONF_REG\n\nRead-write, reset value `0`. Fields: [`R`](scl_stretch_conf::R), [`W`](scl_stretch_conf::W)."]
pub type SCL_STRETCH_CONF = crate::Reg<scl_stretch_conf::SCL_STRETCH_CONF_SPEC>;
#[doc = "I2C_SCL_STRETCH_CONF_REG"]
pub mod scl_stretch_conf;
pub use crate::aes::{date, DATE};
#[doc = "I2C_TXFIFO_START_ADDR_REG\n\nRead-only, reset value `0`. Fields: [`R`](txfifo_start_addr::R)."]
pub type TXFIFO_START_ADDR = crate::Reg<txfifo_start_addr::TXFIFO_START_ADDR_SPEC>;
#[doc = "I2C_TXFIFO_START_ADDR_REG"]
pub mod txfifo_start_addr;
#[doc = "I2C_RXFIFO_START_ADDR_REG\n\nRead-only, reset value `0`. Fields: [`R`](rxfifo_start_addr::R)."]
pub type RXFIFO_START_ADDR = crate::Reg<rxfifo_start_addr::RXFIFO_START_ADDR_SPEC>;
#[doc = "I2C_RXFIFO_START_ADDR_REG"]
pub mod rxfifo_start_addr;
