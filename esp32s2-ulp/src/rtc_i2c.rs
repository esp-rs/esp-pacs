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
    #[doc = "0x00 - Configure the low level width of SCL"]
    #[inline(always)]
    pub const fn scl_low(self) -> SCL_LOW {
        unsafe { <SCL_LOW>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Transmission setting"]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - RTC I2C status"]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Configure RTC I2C timeout"]
    #[inline(always)]
    pub const fn to(self) -> TO {
        unsafe { <TO>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Configure slave address"]
    #[inline(always)]
    pub const fn slave_addr(self) -> SLAVE_ADDR {
        unsafe { <SLAVE_ADDR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Configure the high level width of SCL"]
    #[inline(always)]
    pub const fn scl_high(self) -> SCL_HIGH {
        unsafe { <SCL_HIGH>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Configure the SDA hold time after a negative SCL edge"]
    #[inline(always)]
    pub const fn sda_duty(self) -> SDA_DUTY {
        unsafe { <SDA_DUTY>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Configure the delay between the SDA and SCL negative edge for a start condition"]
    #[inline(always)]
    pub const fn scl_start_period(self) -> SCL_START_PERIOD {
        unsafe { <SCL_START_PERIOD>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Configure the delay between SDA and SCL positive edge for a stop condition"]
    #[inline(always)]
    pub const fn scl_stop_period(self) -> SCL_STOP_PERIOD {
        unsafe { <SCL_STOP_PERIOD>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Clear RTC I2C interrupt"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - RTC I2C raw interrupt"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - RTC I2C interrupt status"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Enable RTC I2C interrupt"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - RTC I2C read data"]
    #[inline(always)]
    pub const fn data(self) -> DATA {
        unsafe { <DATA>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38..0x78 - RTC I2C Command %s"]
    #[inline(always)]
    pub const fn cmd(self, n: usize) -> CMD {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <CMD>::from_ptr(self.ptr.wrapping_add(56 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x38..0x78 - RTC I2C Command %s"]
    #[inline(always)]
    pub fn cmd_iter(self) -> crate::ArrayIter<CMD> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(56), 4, 16) }
    }
    #[doc = "0xfc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Configure the low level width of SCL\n\nRead-write, reset value `0x0100`. Fields: [`R`](scl_low::R), [`W`](scl_low::W)."]
pub type SCL_LOW = crate::Reg<scl_low::SCL_LOW_SPEC>;
#[doc = "Configure the low level width of SCL"]
pub mod scl_low;
#[doc = "Transmission setting\n\nRead-write, reset value `0`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "Transmission setting"]
pub mod ctrl;
#[doc = "RTC I2C status\n\nRead-only, reset value `0`. Fields: [`R`](status::R)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "RTC I2C status"]
pub mod status;
#[doc = "Configure RTC I2C timeout\n\nRead-write, reset value `0x0001_0000`. Fields: [`R`](to::R), [`W`](to::W)."]
pub type TO = crate::Reg<to::TO_SPEC>;
#[doc = "Configure RTC I2C timeout"]
pub mod to;
#[doc = "Configure slave address\n\nRead-write, reset value `0`. Fields: [`R`](slave_addr::R), [`W`](slave_addr::W)."]
pub type SLAVE_ADDR = crate::Reg<slave_addr::SLAVE_ADDR_SPEC>;
#[doc = "Configure slave address"]
pub mod slave_addr;
#[doc = "Configure the high level width of SCL\n\nRead-write, reset value `0x0100`. Fields: [`R`](scl_high::R), [`W`](scl_high::W)."]
pub type SCL_HIGH = crate::Reg<scl_high::SCL_HIGH_SPEC>;
#[doc = "Configure the high level width of SCL"]
pub mod scl_high;
#[doc = "Configure the SDA hold time after a negative SCL edge\n\nRead-write, reset value `0x10`. Fields: [`R`](sda_duty::R), [`W`](sda_duty::W)."]
pub type SDA_DUTY = crate::Reg<sda_duty::SDA_DUTY_SPEC>;
#[doc = "Configure the SDA hold time after a negative SCL edge"]
pub mod sda_duty;
#[doc = "Configure the delay between the SDA and SCL negative edge for a start condition\n\nRead-write, reset value `0x08`. Fields: [`R`](scl_start_period::R), [`W`](scl_start_period::W)."]
pub type SCL_START_PERIOD = crate::Reg<scl_start_period::SCL_START_PERIOD_SPEC>;
#[doc = "Configure the delay between the SDA and SCL negative edge for a start condition"]
pub mod scl_start_period;
#[doc = "Configure the delay between SDA and SCL positive edge for a stop condition\n\nRead-write, reset value `0x08`. Fields: [`R`](scl_stop_period::R), [`W`](scl_stop_period::W)."]
pub type SCL_STOP_PERIOD = crate::Reg<scl_stop_period::SCL_STOP_PERIOD_SPEC>;
#[doc = "Configure the delay between SDA and SCL positive edge for a stop condition"]
pub mod scl_stop_period;
#[doc = "Clear RTC I2C interrupt\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Clear RTC I2C interrupt"]
pub mod int_clr;
#[doc = "RTC I2C raw interrupt\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "RTC I2C raw interrupt"]
pub mod int_raw;
#[doc = "RTC I2C interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "RTC I2C interrupt status"]
pub mod int_st;
#[doc = "Enable RTC I2C interrupt\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Enable RTC I2C interrupt"]
pub mod int_ena;
#[doc = "RTC I2C read data\n\nRead-write, reset value `0`. Fields: [`R`](data::R), [`W`](data::W)."]
pub type DATA = crate::Reg<data::DATA_SPEC>;
#[doc = "RTC I2C read data"]
pub mod data;
#[doc = "RTC I2C Command %s\n\nRead-write, reset value `0x0903`. Fields: [`R`](cmd::R), [`W`](cmd::W)."]
pub type CMD = crate::Reg<cmd::CMD_SPEC>;
#[doc = "RTC I2C Command %s"]
pub mod cmd;
#[doc = "Version control register\n\nRead-write, reset value `0x0190_5310`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
