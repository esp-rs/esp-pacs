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
    pub const fn test_conf(self) -> TEST_CONF {
        unsafe { <TEST_CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn lp_timer_conf(self) -> LP_TIMER_CONF {
        unsafe { <LP_TIMER_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn coex_lp_clk_conf(self) -> COEX_LP_CLK_CONF {
        unsafe { <COEX_LP_CLK_CONF>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn wifi_lp_clk_conf(self) -> WIFI_LP_CLK_CONF {
        unsafe { <WIFI_LP_CLK_CONF>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn i2c_mst_clk_conf(self) -> I2C_MST_CLK_CONF {
        unsafe { <I2C_MST_CLK_CONF>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn modem_32k_clk_conf(self) -> MODEM_32K_CLK_CONF {
        unsafe { <MODEM_32K_CLK_CONF>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn clk_conf(self) -> CLK_CONF {
        unsafe { <CLK_CONF>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn clk_conf_force_on(self) -> CLK_CONF_FORCE_ON {
        unsafe { <CLK_CONF_FORCE_ON>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn clk_conf_power_st(self) -> CLK_CONF_POWER_ST {
        unsafe { <CLK_CONF_POWER_ST>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn rst_conf(self) -> RST_CONF {
        unsafe { <RST_CONF>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn mem_conf(self) -> MEM_CONF {
        unsafe { <MEM_CONF>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - AES version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](test_conf::R), [`W`](test_conf::W)."]
pub type TEST_CONF = crate::Reg<test_conf::TEST_CONF_SPEC>;
#[doc = ""]
pub mod test_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](lp_timer_conf::R), [`W`](lp_timer_conf::W)."]
pub type LP_TIMER_CONF = crate::Reg<lp_timer_conf::LP_TIMER_CONF_SPEC>;
#[doc = ""]
pub mod lp_timer_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](coex_lp_clk_conf::R), [`W`](coex_lp_clk_conf::W)."]
pub type COEX_LP_CLK_CONF = crate::Reg<coex_lp_clk_conf::COEX_LP_CLK_CONF_SPEC>;
#[doc = ""]
pub mod coex_lp_clk_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](wifi_lp_clk_conf::R), [`W`](wifi_lp_clk_conf::W)."]
pub type WIFI_LP_CLK_CONF = crate::Reg<wifi_lp_clk_conf::WIFI_LP_CLK_CONF_SPEC>;
#[doc = ""]
pub mod wifi_lp_clk_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](i2c_mst_clk_conf::R), [`W`](i2c_mst_clk_conf::W)."]
pub type I2C_MST_CLK_CONF = crate::Reg<i2c_mst_clk_conf::I2C_MST_CLK_CONF_SPEC>;
#[doc = ""]
pub mod i2c_mst_clk_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](modem_32k_clk_conf::R), [`W`](modem_32k_clk_conf::W)."]
pub type MODEM_32K_CLK_CONF = crate::Reg<modem_32k_clk_conf::MODEM_32K_CLK_CONF_SPEC>;
#[doc = ""]
pub mod modem_32k_clk_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](clk_conf::R), [`W`](clk_conf::W)."]
pub type CLK_CONF = crate::Reg<clk_conf::CLK_CONF_SPEC>;
#[doc = ""]
pub mod clk_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](clk_conf_force_on::R), [`W`](clk_conf_force_on::W)."]
pub type CLK_CONF_FORCE_ON = crate::Reg<clk_conf_force_on::CLK_CONF_FORCE_ON_SPEC>;
#[doc = ""]
pub mod clk_conf_force_on;
#[doc = "Read-write, reset value `0`. Fields: [`R`](clk_conf_power_st::R), [`W`](clk_conf_power_st::W)."]
pub type CLK_CONF_POWER_ST = crate::Reg<clk_conf_power_st::CLK_CONF_POWER_ST_SPEC>;
#[doc = ""]
pub mod clk_conf_power_st;
#[doc = "Write-only, reset value `0`. Fields: [`W`](rst_conf::W)."]
pub type RST_CONF = crate::Reg<rst_conf::RST_CONF_SPEC>;
#[doc = ""]
pub mod rst_conf;
#[doc = "Read-write, reset value `0x0002_0015`. Fields: [`R`](mem_conf::R), [`W`](mem_conf::W)."]
pub type MEM_CONF = crate::Reg<mem_conf::MEM_CONF_SPEC>;
#[doc = ""]
pub mod mem_conf;
pub use crate::aes::{date, DATE};
