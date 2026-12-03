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
    #[doc = "0x00 - trng read/write control register"]
    #[inline(always)]
    pub const fn trng_ctrl(self) -> TRNG_CTRL {
        unsafe { <TRNG_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - efuse read/write control register"]
    #[inline(always)]
    pub const fn efuse_ctrl(self) -> EFUSE_CTRL {
        unsafe { <EFUSE_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - pmu read/write control register"]
    #[inline(always)]
    pub const fn pmu_ctrl(self) -> PMU_CTRL {
        unsafe { <PMU_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - clkrst read/write control register"]
    #[inline(always)]
    pub const fn clkrst_ctrl(self) -> CLKRST_CTRL {
        unsafe { <CLKRST_CTRL>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - lp_aon_ctrl read/write control register"]
    #[inline(always)]
    pub const fn lp_aon_ctrl_ctrl(self) -> LP_AON_CTRL_CTRL {
        unsafe { <LP_AON_CTRL_CTRL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - lp_timer read/write control register"]
    #[inline(always)]
    pub const fn lp_timer_ctrl(self) -> LP_TIMER_CTRL {
        unsafe { <LP_TIMER_CTRL>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - lp_wdt read/write control register"]
    #[inline(always)]
    pub const fn lp_wdt_ctrl(self) -> LP_WDT_CTRL {
        unsafe { <LP_WDT_CTRL>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - lpperi read/write control register"]
    #[inline(always)]
    pub const fn lpperi_ctrl(self) -> LPPERI_CTRL {
        unsafe { <LPPERI_CTRL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - lp_ana_peri read/write control register"]
    #[inline(always)]
    pub const fn lp_ana_peri_ctrl(self) -> LP_ANA_PERI_CTRL {
        unsafe { <LP_ANA_PERI_CTRL>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - lp_touch read/write control register"]
    #[inline(always)]
    pub const fn lp_touch_ctrl(self) -> LP_TOUCH_CTRL {
        unsafe { <LP_TOUCH_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - touch_aon read/write control register"]
    #[inline(always)]
    pub const fn touch_aon_ctrl(self) -> TOUCH_AON_CTRL {
        unsafe { <TOUCH_AON_CTRL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - lp_io read/write control register"]
    #[inline(always)]
    pub const fn lp_io_ctrl(self) -> LP_IO_CTRL {
        unsafe { <LP_IO_CTRL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - lp_ble_timer read/write control register"]
    #[inline(always)]
    pub const fn lp_ble_timer_ctrl(self) -> LP_BLE_TIMER_CTRL {
        unsafe { <LP_BLE_TIMER_CTRL>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - lp_tee read/write control register"]
    #[inline(always)]
    pub const fn lp_tee_ctrl(self) -> LP_TEE_CTRL {
        unsafe { <LP_TEE_CTRL>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - lp_tee read/write control register"]
    #[inline(always)]
    pub const fn huk_ctrl(self) -> HUK_CTRL {
        unsafe { <HUK_CTRL>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0xe4 - need des"]
    #[inline(always)]
    pub const fn lp_gpio_security(self) -> LP_GPIO_SECURITY {
        unsafe { <LP_GPIO_SECURITY>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - need des"]
    #[inline(always)]
    pub const fn hp_gpio_security_1(self) -> HP_GPIO_SECURITY_1 {
        unsafe { <HP_GPIO_SECURITY_1>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - need des"]
    #[inline(always)]
    pub const fn hp_gpio_security_2(self) -> HP_GPIO_SECURITY_2 {
        unsafe { <HP_GPIO_SECURITY_2>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - Clock gating register"]
    #[inline(always)]
    pub const fn bus_err_conf(self) -> BUS_ERR_CONF {
        unsafe { <BUS_ERR_CONF>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf8 - Clock gating register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "trng read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](trng_ctrl::R), [`W`](trng_ctrl::W)."]
pub type TRNG_CTRL = crate::Reg<trng_ctrl::TRNG_CTRL_SPEC>;
#[doc = "trng read/write control register"]
pub mod trng_ctrl;
#[doc = "efuse read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](efuse_ctrl::R), [`W`](efuse_ctrl::W)."]
pub type EFUSE_CTRL = crate::Reg<efuse_ctrl::EFUSE_CTRL_SPEC>;
#[doc = "efuse read/write control register"]
pub mod efuse_ctrl;
#[doc = "pmu read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](pmu_ctrl::R), [`W`](pmu_ctrl::W)."]
pub type PMU_CTRL = crate::Reg<pmu_ctrl::PMU_CTRL_SPEC>;
#[doc = "pmu read/write control register"]
pub mod pmu_ctrl;
#[doc = "clkrst read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](clkrst_ctrl::R), [`W`](clkrst_ctrl::W)."]
pub type CLKRST_CTRL = crate::Reg<clkrst_ctrl::CLKRST_CTRL_SPEC>;
#[doc = "clkrst read/write control register"]
pub mod clkrst_ctrl;
#[doc = "lp_aon_ctrl read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_aon_ctrl_ctrl::R), [`W`](lp_aon_ctrl_ctrl::W)."]
pub type LP_AON_CTRL_CTRL = crate::Reg<lp_aon_ctrl_ctrl::LP_AON_CTRL_CTRL_SPEC>;
#[doc = "lp_aon_ctrl read/write control register"]
pub mod lp_aon_ctrl_ctrl;
#[doc = "lp_timer read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_timer_ctrl::R), [`W`](lp_timer_ctrl::W)."]
pub type LP_TIMER_CTRL = crate::Reg<lp_timer_ctrl::LP_TIMER_CTRL_SPEC>;
#[doc = "lp_timer read/write control register"]
pub mod lp_timer_ctrl;
#[doc = "lp_wdt read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_wdt_ctrl::R), [`W`](lp_wdt_ctrl::W)."]
pub type LP_WDT_CTRL = crate::Reg<lp_wdt_ctrl::LP_WDT_CTRL_SPEC>;
#[doc = "lp_wdt read/write control register"]
pub mod lp_wdt_ctrl;
#[doc = "lpperi read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lpperi_ctrl::R), [`W`](lpperi_ctrl::W)."]
pub type LPPERI_CTRL = crate::Reg<lpperi_ctrl::LPPERI_CTRL_SPEC>;
#[doc = "lpperi read/write control register"]
pub mod lpperi_ctrl;
#[doc = "lp_ana_peri read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_ana_peri_ctrl::R), [`W`](lp_ana_peri_ctrl::W)."]
pub type LP_ANA_PERI_CTRL = crate::Reg<lp_ana_peri_ctrl::LP_ANA_PERI_CTRL_SPEC>;
#[doc = "lp_ana_peri read/write control register"]
pub mod lp_ana_peri_ctrl;
#[doc = "lp_touch read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_touch_ctrl::R), [`W`](lp_touch_ctrl::W)."]
pub type LP_TOUCH_CTRL = crate::Reg<lp_touch_ctrl::LP_TOUCH_CTRL_SPEC>;
#[doc = "lp_touch read/write control register"]
pub mod lp_touch_ctrl;
#[doc = "touch_aon read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](touch_aon_ctrl::R), [`W`](touch_aon_ctrl::W)."]
pub type TOUCH_AON_CTRL = crate::Reg<touch_aon_ctrl::TOUCH_AON_CTRL_SPEC>;
#[doc = "touch_aon read/write control register"]
pub mod touch_aon_ctrl;
#[doc = "lp_io read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_io_ctrl::R), [`W`](lp_io_ctrl::W)."]
pub type LP_IO_CTRL = crate::Reg<lp_io_ctrl::LP_IO_CTRL_SPEC>;
#[doc = "lp_io read/write control register"]
pub mod lp_io_ctrl;
#[doc = "lp_ble_timer read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_ble_timer_ctrl::R), [`W`](lp_ble_timer_ctrl::W)."]
pub type LP_BLE_TIMER_CTRL = crate::Reg<lp_ble_timer_ctrl::LP_BLE_TIMER_CTRL_SPEC>;
#[doc = "lp_ble_timer read/write control register"]
pub mod lp_ble_timer_ctrl;
#[doc = "lp_tee read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](lp_tee_ctrl::R), [`W`](lp_tee_ctrl::W)."]
pub type LP_TEE_CTRL = crate::Reg<lp_tee_ctrl::LP_TEE_CTRL_SPEC>;
#[doc = "lp_tee read/write control register"]
pub mod lp_tee_ctrl;
#[doc = "lp_tee read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](huk_ctrl::R), [`W`](huk_ctrl::W)."]
pub type HUK_CTRL = crate::Reg<huk_ctrl::HUK_CTRL_SPEC>;
#[doc = "lp_tee read/write control register"]
pub mod huk_ctrl;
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
#[doc = "Clock gating register\n\nRead-write, reset value `0`. Fields: [`R`](bus_err_conf::R), [`W`](bus_err_conf::W)."]
pub type BUS_ERR_CONF = crate::Reg<bus_err_conf::BUS_ERR_CONF_SPEC>;
#[doc = "Clock gating register"]
pub mod bus_err_conf;
#[doc = "Clock gating register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock gating register"]
pub mod clock_gate;
pub use crate::dma::{date, DATE};
