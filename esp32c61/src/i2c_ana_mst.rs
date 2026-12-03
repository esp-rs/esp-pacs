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
    #[doc = "0x00..0x08 - I2C%s_CTRL register"]
    #[inline(always)]
    pub const fn i2c_ctrl(self, n: usize) -> I2C_CTRL {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <I2C_CTRL>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x08 - I2C%s_CTRL register"]
    #[inline(always)]
    pub fn i2c_ctrl_iter(self) -> crate::ArrayIter<I2C_CTRL> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 2) }
    }
    #[doc = "0x08 - I2C0_CONF register"]
    #[inline(always)]
    pub const fn i2c0_conf(self) -> I2C0_CONF {
        unsafe { <I2C0_CONF>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - I2C1_CONF register"]
    #[inline(always)]
    pub const fn i2c1_conf(self) -> I2C1_CONF {
        unsafe { <I2C1_CONF>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - BURST_CONF register"]
    #[inline(always)]
    pub const fn burst_conf(self) -> BURST_CONF {
        unsafe { <BURST_CONF>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - BURST_STATUS register"]
    #[inline(always)]
    pub const fn burst_status(self) -> BURST_STATUS {
        unsafe { <BURST_STATUS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - ANA_CONF0 register"]
    #[inline(always)]
    pub const fn ana_conf0(self) -> ANA_CONF0 {
        unsafe { <ANA_CONF0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - ANA_CONF1 register"]
    #[inline(always)]
    pub const fn ana_conf1(self) -> ANA_CONF1 {
        unsafe { <ANA_CONF1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - ANA_CONF2 register"]
    #[inline(always)]
    pub const fn ana_conf2(self) -> ANA_CONF2 {
        unsafe { <ANA_CONF2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24..0x2c - I2C%s_CTRL1 register"]
    #[inline(always)]
    pub const fn i2c_ctrl1(self, n: usize) -> I2C_CTRL1 {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <I2C_CTRL1>::from_ptr(self.ptr.wrapping_add(36 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x24..0x2c - I2C%s_CTRL1 register"]
    #[inline(always)]
    pub fn i2c_ctrl1_iter(self) -> crate::ArrayIter<I2C_CTRL1> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(36), 4, 2) }
    }
    #[doc = "0x34 - DATE register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
}
#[doc = "I2C%s_CTRL register\n\nRead-write, reset value `0`. Fields: [`R`](i2c_ctrl::R), [`W`](i2c_ctrl::W)."]
pub type I2C_CTRL = crate::Reg<i2c_ctrl::I2C_CTRL_SPEC>;
#[doc = "I2C%s_CTRL register"]
pub mod i2c_ctrl;
#[doc = "I2C0_CONF register\n\nRead-write, reset value `0`. Fields: [`R`](i2c0_conf::R), [`W`](i2c0_conf::W)."]
pub type I2C0_CONF = crate::Reg<i2c0_conf::I2C0_CONF_SPEC>;
#[doc = "I2C0_CONF register"]
pub mod i2c0_conf;
#[doc = "I2C1_CONF register\n\nRead-write, reset value `0`. Fields: [`R`](i2c1_conf::R), [`W`](i2c1_conf::W)."]
pub type I2C1_CONF = crate::Reg<i2c1_conf::I2C1_CONF_SPEC>;
#[doc = "I2C1_CONF register"]
pub mod i2c1_conf;
#[doc = "BURST_CONF register\n\nRead-write, reset value `0`. Fields: [`R`](burst_conf::R), [`W`](burst_conf::W)."]
pub type BURST_CONF = crate::Reg<burst_conf::BURST_CONF_SPEC>;
#[doc = "BURST_CONF register"]
pub mod burst_conf;
#[doc = "BURST_STATUS register\n\nRead-write, reset value `0`. Fields: [`R`](burst_status::R), [`W`](burst_status::W)."]
pub type BURST_STATUS = crate::Reg<burst_status::BURST_STATUS_SPEC>;
#[doc = "BURST_STATUS register"]
pub mod burst_status;
#[doc = "ANA_CONF0 register\n\nRead-write, reset value `0`. Fields: [`R`](ana_conf0::R), [`W`](ana_conf0::W)."]
pub type ANA_CONF0 = crate::Reg<ana_conf0::ANA_CONF0_SPEC>;
#[doc = "ANA_CONF0 register"]
pub mod ana_conf0;
#[doc = "ANA_CONF1 register\n\nRead-write, reset value `0`. Fields: [`R`](ana_conf1::R), [`W`](ana_conf1::W)."]
pub type ANA_CONF1 = crate::Reg<ana_conf1::ANA_CONF1_SPEC>;
#[doc = "ANA_CONF1 register"]
pub mod ana_conf1;
#[doc = "ANA_CONF2 register\n\nRead-write, reset value `0`. Fields: [`R`](ana_conf2::R), [`W`](ana_conf2::W)."]
pub type ANA_CONF2 = crate::Reg<ana_conf2::ANA_CONF2_SPEC>;
#[doc = "ANA_CONF2 register"]
pub mod ana_conf2;
#[doc = "I2C%s_CTRL1 register\n\nRead-write, reset value `0x42`. Fields: [`R`](i2c_ctrl1::R), [`W`](i2c_ctrl1::W)."]
pub type I2C_CTRL1 = crate::Reg<i2c_ctrl1::I2C_CTRL1_SPEC>;
#[doc = "I2C%s_CTRL1 register"]
pub mod i2c_ctrl1;
pub use crate::dma::{date, DATE};
