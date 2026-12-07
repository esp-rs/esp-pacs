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
    pub const fn clk_conf(self) -> CLK_CONF {
        unsafe { <CLK_CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn modem_lp_timer_conf(self) -> MODEM_LP_TIMER_CONF {
        unsafe { <MODEM_LP_TIMER_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn coex_lp_clk_conf(self) -> COEX_LP_CLK_CONF {
        unsafe { <COEX_LP_CLK_CONF>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn ble_timer_clk_conf(self) -> BLE_TIMER_CLK_CONF {
        unsafe { <BLE_TIMER_CLK_CONF>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x0c - APB_CTRL_DATE_REG"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn etm_clk_conf(self) -> ETM_CLK_CONF {
        unsafe { <ETM_CLK_CONF>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](clk_conf::R), [`W`](clk_conf::W)."]
pub type CLK_CONF = crate::Reg<clk_conf::CLK_CONF_SPEC>;
#[doc = ""]
pub mod clk_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](modem_lp_timer_conf::R), [`W`](modem_lp_timer_conf::W)."]
pub type MODEM_LP_TIMER_CONF = crate::Reg<modem_lp_timer_conf::MODEM_LP_TIMER_CONF_SPEC>;
#[doc = ""]
pub mod modem_lp_timer_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](coex_lp_clk_conf::R), [`W`](coex_lp_clk_conf::W)."]
pub type COEX_LP_CLK_CONF = crate::Reg<coex_lp_clk_conf::COEX_LP_CLK_CONF_SPEC>;
#[doc = ""]
pub mod coex_lp_clk_conf;
#[doc = "Read-write, reset value `0x03`. Fields: [`R`](ble_timer_clk_conf::R), [`W`](ble_timer_clk_conf::W)."]
pub type BLE_TIMER_CLK_CONF = crate::Reg<ble_timer_clk_conf::BLE_TIMER_CLK_CONF_SPEC>;
#[doc = ""]
pub mod ble_timer_clk_conf;
pub use crate::apb_ctrl::{date, DATE};
#[doc = "Read-write, reset value `0`. Fields: [`R`](etm_clk_conf::R), [`W`](etm_clk_conf::W)."]
pub type ETM_CLK_CONF = crate::Reg<etm_clk_conf::ETM_CLK_CONF_SPEC>;
#[doc = ""]
pub mod etm_clk_conf;
