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
    #[doc = "0x00 - need des"]
    #[inline(always)]
    pub const fn i2c0_ctrl(self) -> I2C0_CTRL {
        unsafe { <I2C0_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - need des"]
    #[inline(always)]
    pub const fn i2c1_ctrl(self) -> I2C1_CTRL {
        unsafe { <I2C1_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need des"]
    #[inline(always)]
    pub const fn i2c0_conf(self) -> I2C0_CONF {
        unsafe { <I2C0_CONF>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - need des"]
    #[inline(always)]
    pub const fn i2c1_conf(self) -> I2C1_CONF {
        unsafe { <I2C1_CONF>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - need des"]
    #[inline(always)]
    pub const fn i2c_burst_conf(self) -> I2C_BURST_CONF {
        unsafe { <I2C_BURST_CONF>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - need des"]
    #[inline(always)]
    pub const fn i2c_burst_status(self) -> I2C_BURST_STATUS {
        unsafe { <I2C_BURST_STATUS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - need des"]
    #[inline(always)]
    pub const fn ana_conf0(self) -> ANA_CONF0 {
        unsafe { <ANA_CONF0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - need des"]
    #[inline(always)]
    pub const fn ana_conf1(self) -> ANA_CONF1 {
        unsafe { <ANA_CONF1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need des"]
    #[inline(always)]
    pub const fn ana_conf2(self) -> ANA_CONF2 {
        unsafe { <ANA_CONF2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - need des"]
    #[inline(always)]
    pub const fn i2c0_ctrl1(self) -> I2C0_CTRL1 {
        unsafe { <I2C0_CTRL1>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - need des"]
    #[inline(always)]
    pub const fn i2c1_ctrl1(self) -> I2C1_CTRL1 {
        unsafe { <I2C1_CTRL1>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - need des"]
    #[inline(always)]
    pub const fn hw_i2c_ctrl(self) -> HW_I2C_CTRL {
        unsafe { <HW_I2C_CTRL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - need des"]
    #[inline(always)]
    pub const fn nouse(self) -> NOUSE {
        unsafe { <NOUSE>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - need des"]
    #[inline(always)]
    pub const fn clk160m(self) -> CLK160M {
        unsafe { <CLK160M>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - need des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
}
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](i2c0_ctrl::R), [`W`](i2c0_ctrl::W)."]
pub type I2C0_CTRL = crate::Reg<i2c0_ctrl::I2C0_CTRL_SPEC>;
#[doc = "need des"]
pub mod i2c0_ctrl;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](i2c1_ctrl::R), [`W`](i2c1_ctrl::W)."]
pub type I2C1_CTRL = crate::Reg<i2c1_ctrl::I2C1_CTRL_SPEC>;
#[doc = "need des"]
pub mod i2c1_ctrl;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](i2c0_conf::R), [`W`](i2c0_conf::W)."]
pub type I2C0_CONF = crate::Reg<i2c0_conf::I2C0_CONF_SPEC>;
#[doc = "need des"]
pub mod i2c0_conf;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](i2c1_conf::R), [`W`](i2c1_conf::W)."]
pub type I2C1_CONF = crate::Reg<i2c1_conf::I2C1_CONF_SPEC>;
#[doc = "need des"]
pub mod i2c1_conf;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](i2c_burst_conf::R), [`W`](i2c_burst_conf::W)."]
pub type I2C_BURST_CONF = crate::Reg<i2c_burst_conf::I2C_BURST_CONF_SPEC>;
#[doc = "need des"]
pub mod i2c_burst_conf;
#[doc = "need des\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](i2c_burst_status::R), [`W`](i2c_burst_status::W)."]
pub type I2C_BURST_STATUS = crate::Reg<i2c_burst_status::I2C_BURST_STATUS_SPEC>;
#[doc = "need des"]
pub mod i2c_burst_status;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](ana_conf0::R), [`W`](ana_conf0::W)."]
pub type ANA_CONF0 = crate::Reg<ana_conf0::ANA_CONF0_SPEC>;
#[doc = "need des"]
pub mod ana_conf0;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](ana_conf1::R), [`W`](ana_conf1::W)."]
pub type ANA_CONF1 = crate::Reg<ana_conf1::ANA_CONF1_SPEC>;
#[doc = "need des"]
pub mod ana_conf1;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](ana_conf2::R), [`W`](ana_conf2::W)."]
pub type ANA_CONF2 = crate::Reg<ana_conf2::ANA_CONF2_SPEC>;
#[doc = "need des"]
pub mod ana_conf2;
#[doc = "need des\n\nRead-write, reset value `0x42`. Fields: [`R`](i2c0_ctrl1::R), [`W`](i2c0_ctrl1::W)."]
pub type I2C0_CTRL1 = crate::Reg<i2c0_ctrl1::I2C0_CTRL1_SPEC>;
#[doc = "need des"]
pub mod i2c0_ctrl1;
#[doc = "need des\n\nRead-write, reset value `0x42`. Fields: [`R`](i2c1_ctrl1::R), [`W`](i2c1_ctrl1::W)."]
pub type I2C1_CTRL1 = crate::Reg<i2c1_ctrl1::I2C1_CTRL1_SPEC>;
#[doc = "need des"]
pub mod i2c1_ctrl1;
#[doc = "need des\n\nRead-write, reset value `0x42`. Fields: [`R`](hw_i2c_ctrl::R), [`W`](hw_i2c_ctrl::W)."]
pub type HW_I2C_CTRL = crate::Reg<hw_i2c_ctrl::HW_I2C_CTRL_SPEC>;
#[doc = "need des"]
pub mod hw_i2c_ctrl;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](nouse::R), [`W`](nouse::W)."]
pub type NOUSE = crate::Reg<nouse::NOUSE_SPEC>;
#[doc = "need des"]
pub mod nouse;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](clk160m::R), [`W`](clk160m::W)."]
pub type CLK160M = crate::Reg<clk160m::CLK160M_SPEC>;
#[doc = "need des"]
pub mod clk160m;
#[doc = "need des\n\nRead-write, reset value `0x0230_4230`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "need des"]
pub mod date;
