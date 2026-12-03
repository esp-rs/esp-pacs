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
    #[doc = "0x00 - I2C0_CTRL"]
    #[inline(always)]
    pub const fn i2c0_ctrl(self) -> I2C0_CTRL {
        unsafe { <I2C0_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - I2C1_CTRL"]
    #[inline(always)]
    pub const fn i2c1_ctrl(self) -> I2C1_CTRL {
        unsafe { <I2C1_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - I2C0_CONF"]
    #[inline(always)]
    pub const fn i2c0_conf(self) -> I2C0_CONF {
        unsafe { <I2C0_CONF>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - I2C1_CONF"]
    #[inline(always)]
    pub const fn i2c1_conf(self) -> I2C1_CONF {
        unsafe { <I2C1_CONF>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - I2C_BURST_CONF"]
    #[inline(always)]
    pub const fn i2c_burst_conf(self) -> I2C_BURST_CONF {
        unsafe { <I2C_BURST_CONF>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - I2C_BURST_STATUS"]
    #[inline(always)]
    pub const fn i2c_burst_status(self) -> I2C_BURST_STATUS {
        unsafe { <I2C_BURST_STATUS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - ANA_CONF0"]
    #[inline(always)]
    pub const fn ana_conf0(self) -> ANA_CONF0 {
        unsafe { <ANA_CONF0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - ANA_CONF1"]
    #[inline(always)]
    pub const fn ana_conf1(self) -> ANA_CONF1 {
        unsafe { <ANA_CONF1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - ANA_CONF2"]
    #[inline(always)]
    pub const fn ana_conf2(self) -> ANA_CONF2 {
        unsafe { <ANA_CONF2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - I2C0_CTRL1"]
    #[inline(always)]
    pub const fn i2c0_ctrl1(self) -> I2C0_CTRL1 {
        unsafe { <I2C0_CTRL1>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - I2C1_CTRL1"]
    #[inline(always)]
    pub const fn i2c1_ctrl1(self) -> I2C1_CTRL1 {
        unsafe { <I2C1_CTRL1>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - HW_I2C_CTRL"]
    #[inline(always)]
    pub const fn hw_i2c_ctrl(self) -> HW_I2C_CTRL {
        unsafe { <HW_I2C_CTRL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - I2C_MST_NOUSE"]
    #[inline(always)]
    pub const fn i2c_mst_nouse(self) -> I2C_MST_NOUSE {
        unsafe { <I2C_MST_NOUSE>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - EXT_I2C_MASK"]
    #[inline(always)]
    pub const fn ext_i2c_mask(self) -> EXT_I2C_MASK {
        unsafe { <EXT_I2C_MASK>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - I2C_MASK"]
    #[inline(always)]
    pub const fn i2c_mask(self) -> I2C_MASK {
        unsafe { <I2C_MASK>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - DATE"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
}
#[doc = "I2C0_CTRL\n\nRead-write, reset value `0`. Fields: [`R`](i2c0_ctrl::R), [`W`](i2c0_ctrl::W)."]
pub type I2C0_CTRL = crate::Reg<i2c0_ctrl::I2C0_CTRL_SPEC>;
#[doc = "I2C0_CTRL"]
pub mod i2c0_ctrl;
#[doc = "I2C1_CTRL\n\nRead-write, reset value `0`. Fields: [`R`](i2c1_ctrl::R), [`W`](i2c1_ctrl::W)."]
pub type I2C1_CTRL = crate::Reg<i2c1_ctrl::I2C1_CTRL_SPEC>;
#[doc = "I2C1_CTRL"]
pub mod i2c1_ctrl;
#[doc = "I2C0_CONF\n\nRead-write, reset value `0`. Fields: [`R`](i2c0_conf::R), [`W`](i2c0_conf::W)."]
pub type I2C0_CONF = crate::Reg<i2c0_conf::I2C0_CONF_SPEC>;
#[doc = "I2C0_CONF"]
pub mod i2c0_conf;
#[doc = "I2C1_CONF\n\nRead-write, reset value `0`. Fields: [`R`](i2c1_conf::R), [`W`](i2c1_conf::W)."]
pub type I2C1_CONF = crate::Reg<i2c1_conf::I2C1_CONF_SPEC>;
#[doc = "I2C1_CONF"]
pub mod i2c1_conf;
#[doc = "I2C_BURST_CONF\n\nRead-write, reset value `0`. Fields: [`R`](i2c_burst_conf::R), [`W`](i2c_burst_conf::W)."]
pub type I2C_BURST_CONF = crate::Reg<i2c_burst_conf::I2C_BURST_CONF_SPEC>;
#[doc = "I2C_BURST_CONF"]
pub mod i2c_burst_conf;
#[doc = "I2C_BURST_STATUS\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](i2c_burst_status::R), [`W`](i2c_burst_status::W)."]
pub type I2C_BURST_STATUS = crate::Reg<i2c_burst_status::I2C_BURST_STATUS_SPEC>;
#[doc = "I2C_BURST_STATUS"]
pub mod i2c_burst_status;
#[doc = "ANA_CONF0\n\nRead-write, reset value `0xe408`. Fields: [`R`](ana_conf0::R), [`W`](ana_conf0::W)."]
pub type ANA_CONF0 = crate::Reg<ana_conf0::ANA_CONF0_SPEC>;
#[doc = "ANA_CONF0"]
pub mod ana_conf0;
#[doc = "ANA_CONF1\n\nRead-write, reset value `0x2d`. Fields: [`R`](ana_conf1::R), [`W`](ana_conf1::W)."]
pub type ANA_CONF1 = crate::Reg<ana_conf1::ANA_CONF1_SPEC>;
#[doc = "ANA_CONF1"]
pub mod ana_conf1;
#[doc = "ANA_CONF2\n\nRead-write, reset value `0x04`. Fields: [`R`](ana_conf2::R), [`W`](ana_conf2::W)."]
pub type ANA_CONF2 = crate::Reg<ana_conf2::ANA_CONF2_SPEC>;
#[doc = "ANA_CONF2"]
pub mod ana_conf2;
#[doc = "I2C0_CTRL1\n\nRead-write, reset value `0x42`. Fields: [`R`](i2c0_ctrl1::R), [`W`](i2c0_ctrl1::W)."]
pub type I2C0_CTRL1 = crate::Reg<i2c0_ctrl1::I2C0_CTRL1_SPEC>;
#[doc = "I2C0_CTRL1"]
pub mod i2c0_ctrl1;
#[doc = "I2C1_CTRL1\n\nRead-write, reset value `0x42`. Fields: [`R`](i2c1_ctrl1::R), [`W`](i2c1_ctrl1::W)."]
pub type I2C1_CTRL1 = crate::Reg<i2c1_ctrl1::I2C1_CTRL1_SPEC>;
#[doc = "I2C1_CTRL1"]
pub mod i2c1_ctrl1;
#[doc = "HW_I2C_CTRL\n\nRead-write, reset value `0x42`. Fields: [`R`](hw_i2c_ctrl::R), [`W`](hw_i2c_ctrl::W)."]
pub type HW_I2C_CTRL = crate::Reg<hw_i2c_ctrl::HW_I2C_CTRL_SPEC>;
#[doc = "HW_I2C_CTRL"]
pub mod hw_i2c_ctrl;
#[doc = "I2C_MST_NOUSE\n\nRead-write, reset value `0`. Fields: [`R`](i2c_mst_nouse::R), [`W`](i2c_mst_nouse::W)."]
pub type I2C_MST_NOUSE = crate::Reg<i2c_mst_nouse::I2C_MST_NOUSE_SPEC>;
#[doc = "I2C_MST_NOUSE"]
pub mod i2c_mst_nouse;
#[doc = "EXT_I2C_MASK\n\nRead-write, reset value `0`. Fields: [`R`](ext_i2c_mask::R), [`W`](ext_i2c_mask::W)."]
pub type EXT_I2C_MASK = crate::Reg<ext_i2c_mask::EXT_I2C_MASK_SPEC>;
#[doc = "EXT_I2C_MASK"]
pub mod ext_i2c_mask;
#[doc = "I2C_MASK\n\nRead-write, reset value `0`. Fields: [`R`](i2c_mask::R), [`W`](i2c_mask::W)."]
pub type I2C_MASK = crate::Reg<i2c_mask::I2C_MASK_SPEC>;
#[doc = "I2C_MASK"]
pub mod i2c_mask;
#[doc = "DATE\n\nRead-write, reset value `0x0241_1290`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "DATE"]
pub mod date;
