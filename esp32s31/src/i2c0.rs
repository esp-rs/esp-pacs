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
    #[doc = "0x00 - Configures the low level width of the SCL Clock"]
    #[inline(always)]
    pub const fn scl_low_period(self) -> SCL_LOW_PERIOD {
        unsafe { <SCL_LOW_PERIOD>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Transmission setting register"]
    #[inline(always)]
    pub const fn ctr(self) -> CTR {
        unsafe { <CTR>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - I2C working status register"]
    #[inline(always)]
    pub const fn sr(self) -> SR {
        unsafe { <SR>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Timeout control register for receiving data"]
    #[inline(always)]
    pub const fn to(self) -> TO {
        unsafe { <TO>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Local slave address setting register"]
    #[inline(always)]
    pub const fn slave_addr(self) -> SLAVE_ADDR {
        unsafe { <SLAVE_ADDR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - FIFO status register"]
    #[inline(always)]
    pub const fn fifo_st(self) -> FIFO_ST {
        unsafe { <FIFO_ST>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - FIFO configuration register"]
    #[inline(always)]
    pub const fn fifo_conf(self) -> FIFO_CONF {
        unsafe { <FIFO_CONF>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Rx FIFO read data"]
    #[inline(always)]
    pub const fn data(self) -> DATA {
        unsafe { <DATA>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Raw interrupt status register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Status register of captured I2C communication events"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Configures the hold time after a negative SCL edge"]
    #[inline(always)]
    pub const fn sda_hold(self) -> SDA_HOLD {
        unsafe { <SDA_HOLD>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Configures the sample time after a positive SCL edge"]
    #[inline(always)]
    pub const fn sda_sample(self) -> SDA_SAMPLE {
        unsafe { <SDA_SAMPLE>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Configures the high level width of SCL"]
    #[inline(always)]
    pub const fn scl_high_period(self) -> SCL_HIGH_PERIOD {
        unsafe { <SCL_HIGH_PERIOD>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x40 - Configures the delay between the SDA and SCL negative edge for a start condition"]
    #[inline(always)]
    pub const fn scl_start_hold(self) -> SCL_START_HOLD {
        unsafe { <SCL_START_HOLD>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Configures the delay between the positive edge of SCL and the negative edge of SDA"]
    #[inline(always)]
    pub const fn scl_rstart_setup(self) -> SCL_RSTART_SETUP {
        unsafe { <SCL_RSTART_SETUP>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Configures the delay after the SCL clock edge for a stop condition"]
    #[inline(always)]
    pub const fn scl_stop_hold(self) -> SCL_STOP_HOLD {
        unsafe { <SCL_STOP_HOLD>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Configures the delay between the SDA and SCL rising edge for a stop condition. Measurement unit: I2C_SCLK"]
    #[inline(always)]
    pub const fn scl_stop_setup(self) -> SCL_STOP_SETUP {
        unsafe { <SCL_STOP_SETUP>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - SCL and SDA filter configuration register"]
    #[inline(always)]
    pub const fn filter_cfg(self) -> FILTER_CFG {
        unsafe { <FILTER_CFG>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - I2C CLK configuration register"]
    #[inline(always)]
    pub const fn clk_conf(self) -> CLK_CONF {
        unsafe { <CLK_CONF>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58..0x78 - I2C command register %s"]
    #[inline(always)]
    pub const fn comd(self, n: usize) -> COMD {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <COMD>::from_ptr(self.ptr.wrapping_add(88 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x58..0x78 - I2C command register %s"]
    #[inline(always)]
    pub fn comd_iter(self) -> crate::ArrayIter<COMD> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(88), 4, 8) }
    }
    #[doc = "0x78 - SCL status timeout register"]
    #[inline(always)]
    pub const fn scl_st_time_out(self) -> SCL_ST_TIME_OUT {
        unsafe { <SCL_ST_TIME_OUT>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - SCL main status timeout register"]
    #[inline(always)]
    pub const fn scl_main_st_time_out(self) -> SCL_MAIN_ST_TIME_OUT {
        unsafe { <SCL_MAIN_ST_TIME_OUT>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - Power configuration register"]
    #[inline(always)]
    pub const fn scl_sp_conf(self) -> SCL_SP_CONF {
        unsafe { <SCL_SP_CONF>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - SCL stretch setting register of I2C slave"]
    #[inline(always)]
    pub const fn scl_stretch_conf(self) -> SCL_STRETCH_CONF {
        unsafe { <SCL_STRETCH_CONF>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0xf8 - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0x100 - I2C TXFIFO base address register"]
    #[inline(always)]
    pub const fn txfifo_start_addr(self) -> TXFIFO_START_ADDR {
        unsafe { <TXFIFO_START_ADDR>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x180 - I2C RXFIFO base address register"]
    #[inline(always)]
    pub const fn rxfifo_start_addr(self) -> RXFIFO_START_ADDR {
        unsafe { <RXFIFO_START_ADDR>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
}
#[doc = "Configures the low level width of the SCL Clock\n\nRead-write, reset value `0`. Fields: [`R`](scl_low_period::R), [`W`](scl_low_period::W)."]
pub type SCL_LOW_PERIOD = crate::Reg<scl_low_period::SCL_LOW_PERIOD_SPEC>;
#[doc = "Configures the low level width of the SCL Clock"]
pub mod scl_low_period;
#[doc = "Transmission setting register\n\nRead-write, reset value `0x0208`. Fields: [`R`](ctr::R), [`W`](ctr::W)."]
pub type CTR = crate::Reg<ctr::CTR_SPEC>;
#[doc = "Transmission setting register"]
pub mod ctr;
#[doc = "I2C working status register\n\nRead-only, reset value `0xc000`. Fields: [`R`](sr::R)."]
pub type SR = crate::Reg<sr::SR_SPEC>;
#[doc = "I2C working status register"]
pub mod sr;
#[doc = "Timeout control register for receiving data\n\nRead-write, reset value `0x10`. Fields: [`R`](to::R), [`W`](to::W)."]
pub type TO = crate::Reg<to::TO_SPEC>;
#[doc = "Timeout control register for receiving data"]
pub mod to;
#[doc = "Local slave address setting register\n\nRead-write, reset value `0`. Fields: [`R`](slave_addr::R), [`W`](slave_addr::W)."]
pub type SLAVE_ADDR = crate::Reg<slave_addr::SLAVE_ADDR_SPEC>;
#[doc = "Local slave address setting register"]
pub mod slave_addr;
#[doc = "FIFO status register\n\nRead-only, reset value `0`. Fields: [`R`](fifo_st::R)."]
pub type FIFO_ST = crate::Reg<fifo_st::FIFO_ST_SPEC>;
#[doc = "FIFO status register"]
pub mod fifo_st;
#[doc = "FIFO configuration register\n\nRead-write, reset value `0x408b`. Fields: [`R`](fifo_conf::R), [`W`](fifo_conf::W)."]
pub type FIFO_CONF = crate::Reg<fifo_conf::FIFO_CONF_SPEC>;
#[doc = "FIFO configuration register"]
pub mod fifo_conf;
#[doc = "Rx FIFO read data\n\nRead-write, reset value `0`. Fields: [`R`](data::R), [`W`](data::W)."]
pub type DATA = crate::Reg<data::DATA_SPEC>;
#[doc = "Rx FIFO read data"]
pub mod data;
#[doc = "Raw interrupt status register\n\nRead-only, reset value `0x02`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Raw interrupt status register"]
pub mod int_raw;
#[doc = "Interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Interrupt clear register"]
pub mod int_clr;
#[doc = "Interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt enable register"]
pub mod int_ena;
#[doc = "Status register of captured I2C communication events\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Status register of captured I2C communication events"]
pub mod int_st;
#[doc = "Configures the hold time after a negative SCL edge\n\nRead-write, reset value `0`. Fields: [`R`](sda_hold::R), [`W`](sda_hold::W)."]
pub type SDA_HOLD = crate::Reg<sda_hold::SDA_HOLD_SPEC>;
#[doc = "Configures the hold time after a negative SCL edge"]
pub mod sda_hold;
#[doc = "Configures the sample time after a positive SCL edge\n\nRead-write, reset value `0`. Fields: [`R`](sda_sample::R), [`W`](sda_sample::W)."]
pub type SDA_SAMPLE = crate::Reg<sda_sample::SDA_SAMPLE_SPEC>;
#[doc = "Configures the sample time after a positive SCL edge"]
pub mod sda_sample;
#[doc = "Configures the high level width of SCL\n\nRead-write, reset value `0`. Fields: [`R`](scl_high_period::R), [`W`](scl_high_period::W)."]
pub type SCL_HIGH_PERIOD = crate::Reg<scl_high_period::SCL_HIGH_PERIOD_SPEC>;
#[doc = "Configures the high level width of SCL"]
pub mod scl_high_period;
#[doc = "Configures the delay between the SDA and SCL negative edge for a start condition\n\nRead-write, reset value `0x08`. Fields: [`R`](scl_start_hold::R), [`W`](scl_start_hold::W)."]
pub type SCL_START_HOLD = crate::Reg<scl_start_hold::SCL_START_HOLD_SPEC>;
#[doc = "Configures the delay between the SDA and SCL negative edge for a start condition"]
pub mod scl_start_hold;
#[doc = "Configures the delay between the positive edge of SCL and the negative edge of SDA\n\nRead-write, reset value `0x08`. Fields: [`R`](scl_rstart_setup::R), [`W`](scl_rstart_setup::W)."]
pub type SCL_RSTART_SETUP = crate::Reg<scl_rstart_setup::SCL_RSTART_SETUP_SPEC>;
#[doc = "Configures the delay between the positive edge of SCL and the negative edge of SDA"]
pub mod scl_rstart_setup;
#[doc = "Configures the delay after the SCL clock edge for a stop condition\n\nRead-write, reset value `0x08`. Fields: [`R`](scl_stop_hold::R), [`W`](scl_stop_hold::W)."]
pub type SCL_STOP_HOLD = crate::Reg<scl_stop_hold::SCL_STOP_HOLD_SPEC>;
#[doc = "Configures the delay after the SCL clock edge for a stop condition"]
pub mod scl_stop_hold;
#[doc = "Configures the delay between the SDA and SCL rising edge for a stop condition. Measurement unit: I2C_SCLK\n\nRead-write, reset value `0x08`. Fields: [`R`](scl_stop_setup::R), [`W`](scl_stop_setup::W)."]
pub type SCL_STOP_SETUP = crate::Reg<scl_stop_setup::SCL_STOP_SETUP_SPEC>;
#[doc = "Configures the delay between the SDA and SCL rising edge for a stop condition. Measurement unit: I2C_SCLK"]
pub mod scl_stop_setup;
#[doc = "SCL and SDA filter configuration register\n\nRead-write, reset value `0x0300`. Fields: [`R`](filter_cfg::R), [`W`](filter_cfg::W)."]
pub type FILTER_CFG = crate::Reg<filter_cfg::FILTER_CFG_SPEC>;
#[doc = "SCL and SDA filter configuration register"]
pub mod filter_cfg;
#[doc = "I2C CLK configuration register\n\nRead-write, reset value `0x0020_0000`. Fields: [`R`](clk_conf::R), [`W`](clk_conf::W)."]
pub type CLK_CONF = crate::Reg<clk_conf::CLK_CONF_SPEC>;
#[doc = "I2C CLK configuration register"]
pub mod clk_conf;
#[doc = "I2C command register %s\n\nRead-write, reset value `0`. Fields: [`R`](comd::R), [`W`](comd::W)."]
pub type COMD = crate::Reg<comd::COMD_SPEC>;
#[doc = "I2C command register %s"]
pub mod comd;
#[doc = "SCL status timeout register\n\nRead-write, reset value `0x10`. Fields: [`R`](scl_st_time_out::R), [`W`](scl_st_time_out::W)."]
pub type SCL_ST_TIME_OUT = crate::Reg<scl_st_time_out::SCL_ST_TIME_OUT_SPEC>;
#[doc = "SCL status timeout register"]
pub mod scl_st_time_out;
#[doc = "SCL main status timeout register\n\nRead-write, reset value `0x10`. Fields: [`R`](scl_main_st_time_out::R), [`W`](scl_main_st_time_out::W)."]
pub type SCL_MAIN_ST_TIME_OUT = crate::Reg<scl_main_st_time_out::SCL_MAIN_ST_TIME_OUT_SPEC>;
#[doc = "SCL main status timeout register"]
pub mod scl_main_st_time_out;
#[doc = "Power configuration register\n\nRead-write, reset value `0`. Fields: [`R`](scl_sp_conf::R), [`W`](scl_sp_conf::W)."]
pub type SCL_SP_CONF = crate::Reg<scl_sp_conf::SCL_SP_CONF_SPEC>;
#[doc = "Power configuration register"]
pub mod scl_sp_conf;
#[doc = "SCL stretch setting register of I2C slave\n\nRead-write, reset value `0`. Fields: [`R`](scl_stretch_conf::R), [`W`](scl_stretch_conf::W)."]
pub type SCL_STRETCH_CONF = crate::Reg<scl_stretch_conf::SCL_STRETCH_CONF_SPEC>;
#[doc = "SCL stretch setting register of I2C slave"]
pub mod scl_stretch_conf;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_5060`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
#[doc = "I2C TXFIFO base address register\n\nRead-only, reset value `0`. Fields: [`R`](txfifo_start_addr::R)."]
pub type TXFIFO_START_ADDR = crate::Reg<txfifo_start_addr::TXFIFO_START_ADDR_SPEC>;
#[doc = "I2C TXFIFO base address register"]
pub mod txfifo_start_addr;
#[doc = "I2C RXFIFO base address register\n\nRead-only, reset value `0`. Fields: [`R`](rxfifo_start_addr::R)."]
pub type RXFIFO_START_ADDR = crate::Reg<rxfifo_start_addr::RXFIFO_START_ADDR_SPEC>;
#[doc = "I2C RXFIFO base address register"]
pub mod rxfifo_start_addr;
