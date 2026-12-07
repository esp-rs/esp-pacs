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
    #[doc = "0x00 - need_des"]
    #[inline(always)]
    pub const fn i2c0_ctrl(self) -> I2C0_CTRL {
        unsafe { <I2C0_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - need_des"]
    #[inline(always)]
    pub const fn i2c0_conf(self) -> I2C0_CONF {
        unsafe { <I2C0_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need_des"]
    #[inline(always)]
    pub const fn i2c0_data(self) -> I2C0_DATA {
        unsafe { <I2C0_DATA>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - need_des"]
    #[inline(always)]
    pub const fn ana_conf1(self) -> ANA_CONF1 {
        unsafe { <ANA_CONF1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - need_des"]
    #[inline(always)]
    pub const fn nouse(self) -> NOUSE {
        unsafe { <NOUSE>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - need_des"]
    #[inline(always)]
    pub const fn device_en(self) -> DEVICE_EN {
        unsafe { <DEVICE_EN>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x3fc - need_des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](i2c0_ctrl::R), [`W`](i2c0_ctrl::W)."]
pub type I2C0_CTRL = crate::Reg<i2c0_ctrl::I2C0_CTRL_SPEC>;
#[doc = "need_des"]
pub mod i2c0_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x0700_0000`. Fields: [`R`](i2c0_conf::R), [`W`](i2c0_conf::W)."]
pub type I2C0_CONF = crate::Reg<i2c0_conf::I2C0_CONF_SPEC>;
#[doc = "need_des"]
pub mod i2c0_conf;
#[doc = "need_des\n\nRead-write, reset value `0x0900`. Fields: [`R`](i2c0_data::R), [`W`](i2c0_data::W)."]
pub type I2C0_DATA = crate::Reg<i2c0_data::I2C0_DATA_SPEC>;
#[doc = "need_des"]
pub mod i2c0_data;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](ana_conf1::R), [`W`](ana_conf1::W)."]
pub type ANA_CONF1 = crate::Reg<ana_conf1::ANA_CONF1_SPEC>;
#[doc = "need_des"]
pub mod ana_conf1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](nouse::R), [`W`](nouse::W)."]
pub type NOUSE = crate::Reg<nouse::NOUSE_SPEC>;
#[doc = "need_des"]
pub mod nouse;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](device_en::R), [`W`](device_en::W)."]
pub type DEVICE_EN = crate::Reg<device_en::DEVICE_EN_SPEC>;
#[doc = "need_des"]
pub mod device_en;
#[doc = "need_des\n\nRead-write, reset value `0x0200_7301`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "need_des"]
pub mod date;
