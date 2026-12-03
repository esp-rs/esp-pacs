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
    #[doc = "0x00 - TEE mode control register"]
    #[inline(always)]
    pub const fn m2_mode_ctrl(self) -> M2_MODE_CTRL {
        unsafe { <M2_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - TEE mode control register"]
    #[inline(always)]
    pub const fn m16_mode_ctrl(self) -> M16_MODE_CTRL {
        unsafe { <M16_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - TEE mode control register"]
    #[inline(always)]
    pub const fn m17_mode_ctrl(self) -> M17_MODE_CTRL {
        unsafe { <M17_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - TEE mode control register"]
    #[inline(always)]
    pub const fn m18_mode_ctrl(self) -> M18_MODE_CTRL {
        unsafe { <M18_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - TEE mode control register"]
    #[inline(always)]
    pub const fn m19_mode_ctrl(self) -> M19_MODE_CTRL {
        unsafe { <M19_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Force access to hpmem configuration register"]
    #[inline(always)]
    pub const fn force_acc_hp(self) -> FORCE_ACC_HP {
        unsafe { <FORCE_ACC_HP>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - need des"]
    #[inline(always)]
    pub const fn lp_gpio_security(self) -> LP_GPIO_SECURITY {
        unsafe { <LP_GPIO_SECURITY>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - need des"]
    #[inline(always)]
    pub const fn hp_gpio_security_1(self) -> HP_GPIO_SECURITY_1 {
        unsafe { <HP_GPIO_SECURITY_1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need des"]
    #[inline(always)]
    pub const fn hp_gpio_security_2(self) -> HP_GPIO_SECURITY_2 {
        unsafe { <HP_GPIO_SECURITY_2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x3f8 - Clock gating register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(1016).cast()) }
    }
    #[doc = "0x3fc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "TEE mode control register\n\nRead-write, reset value `0x03`. Fields: [`R`](m2_mode_ctrl::R), [`W`](m2_mode_ctrl::W)."]
pub type M2_MODE_CTRL = crate::Reg<m2_mode_ctrl::M2_MODE_CTRL_SPEC>;
#[doc = "TEE mode control register"]
pub mod m2_mode_ctrl;
#[doc = "TEE mode control register\n\nRead-write, reset value `0x03`. Fields: [`R`](m16_mode_ctrl::R), [`W`](m16_mode_ctrl::W)."]
pub type M16_MODE_CTRL = crate::Reg<m16_mode_ctrl::M16_MODE_CTRL_SPEC>;
#[doc = "TEE mode control register"]
pub mod m16_mode_ctrl;
#[doc = "TEE mode control register\n\nRead-write, reset value `0x03`. Fields: [`R`](m17_mode_ctrl::R), [`W`](m17_mode_ctrl::W)."]
pub type M17_MODE_CTRL = crate::Reg<m17_mode_ctrl::M17_MODE_CTRL_SPEC>;
#[doc = "TEE mode control register"]
pub mod m17_mode_ctrl;
#[doc = "TEE mode control register\n\nRead-write, reset value `0x03`. Fields: [`R`](m18_mode_ctrl::R), [`W`](m18_mode_ctrl::W)."]
pub type M18_MODE_CTRL = crate::Reg<m18_mode_ctrl::M18_MODE_CTRL_SPEC>;
#[doc = "TEE mode control register"]
pub mod m18_mode_ctrl;
#[doc = "TEE mode control register\n\nRead-write, reset value `0x03`. Fields: [`R`](m19_mode_ctrl::R), [`W`](m19_mode_ctrl::W)."]
pub type M19_MODE_CTRL = crate::Reg<m19_mode_ctrl::M19_MODE_CTRL_SPEC>;
#[doc = "TEE mode control register"]
pub mod m19_mode_ctrl;
#[doc = "Force access to hpmem configuration register\n\nRead-write, reset value `0`. Fields: [`R`](force_acc_hp::R), [`W`](force_acc_hp::W)."]
pub type FORCE_ACC_HP = crate::Reg<force_acc_hp::FORCE_ACC_HP_SPEC>;
#[doc = "Force access to hpmem configuration register"]
pub mod force_acc_hp;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](lp_gpio_security::R), [`W`](lp_gpio_security::W)."]
pub type LP_GPIO_SECURITY = crate::Reg<lp_gpio_security::LP_GPIO_SECURITY_SPEC>;
#[doc = "need des"]
pub mod lp_gpio_security;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](hp_gpio_security_1::R), [`W`](hp_gpio_security_1::W)."]
pub type HP_GPIO_SECURITY_1 = crate::Reg<hp_gpio_security_1::HP_GPIO_SECURITY_1_SPEC>;
#[doc = "need des"]
pub mod hp_gpio_security_1;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](hp_gpio_security_2::R), [`W`](hp_gpio_security_2::W)."]
pub type HP_GPIO_SECURITY_2 = crate::Reg<hp_gpio_security_2::HP_GPIO_SECURITY_2_SPEC>;
#[doc = "need des"]
pub mod hp_gpio_security_2;
#[doc = "Clock gating register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock gating register"]
pub mod clock_gate;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_6240`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
