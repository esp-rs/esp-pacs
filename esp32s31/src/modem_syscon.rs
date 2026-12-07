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
    #[doc = "0x00 - TEST_CONF"]
    #[inline(always)]
    pub const fn test_conf(self) -> TEST_CONF {
        unsafe { <TEST_CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - CLK_CONF"]
    #[inline(always)]
    pub const fn clk_conf(self) -> CLK_CONF {
        unsafe { <CLK_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - CLK_CONF_FORCE_ON"]
    #[inline(always)]
    pub const fn clk_conf_force_on(self) -> CLK_CONF_FORCE_ON {
        unsafe { <CLK_CONF_FORCE_ON>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - CLK_CONF_POWER_ST"]
    #[inline(always)]
    pub const fn clk_conf_power_st(self) -> CLK_CONF_POWER_ST {
        unsafe { <CLK_CONF_POWER_ST>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - MODEM_RST_CONF"]
    #[inline(always)]
    pub const fn modem_rst_conf(self) -> MODEM_RST_CONF {
        unsafe { <MODEM_RST_CONF>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - CLK_CONF1"]
    #[inline(always)]
    pub const fn clk_conf1(self) -> CLK_CONF1 {
        unsafe { <CLK_CONF1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - WIFI_BB_CFG"]
    #[inline(always)]
    pub const fn wifi_bb_cfg(self) -> WIFI_BB_CFG {
        unsafe { <WIFI_BB_CFG>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - FE_CFG"]
    #[inline(always)]
    pub const fn fe_cfg(self) -> FE_CFG {
        unsafe { <FE_CFG>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - MEM_RF1_CONF"]
    #[inline(always)]
    pub const fn mem_rf1_conf(self) -> MEM_RF1_CONF {
        unsafe { <MEM_RF1_CONF>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - MEM_RF2_CONF"]
    #[inline(always)]
    pub const fn mem_rf2_conf(self) -> MEM_RF2_CONF {
        unsafe { <MEM_RF2_CONF>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - BTMAC_CLK_CFG"]
    #[inline(always)]
    pub const fn btmac_clk_cfg(self) -> BTMAC_CLK_CFG {
        unsafe { <BTMAC_CLK_CFG>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - MEM_MODE_CONF"]
    #[inline(always)]
    pub const fn mem_mode_conf(self) -> MEM_MODE_CONF {
        unsafe { <MEM_MODE_CONF>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - DATE"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
}
#[doc = "TEST_CONF\n\nRead-write, reset value `0x0100`. Fields: [`R`](test_conf::R), [`W`](test_conf::W)."]
pub type TEST_CONF = crate::Reg<test_conf::TEST_CONF_SPEC>;
#[doc = "TEST_CONF"]
pub mod test_conf;
#[doc = "CLK_CONF\n\nRead-write, reset value `0x0020_0002`. Fields: [`R`](clk_conf::R), [`W`](clk_conf::W)."]
pub type CLK_CONF = crate::Reg<clk_conf::CLK_CONF_SPEC>;
#[doc = "CLK_CONF"]
pub mod clk_conf;
#[doc = "CLK_CONF_FORCE_ON\n\nRead-write, reset value `0`. Fields: [`R`](clk_conf_force_on::R), [`W`](clk_conf_force_on::W)."]
pub type CLK_CONF_FORCE_ON = crate::Reg<clk_conf_force_on::CLK_CONF_FORCE_ON_SPEC>;
#[doc = "CLK_CONF_FORCE_ON"]
pub mod clk_conf_force_on;
#[doc = "CLK_CONF_POWER_ST\n\nRead-write, reset value `0`. Fields: [`R`](clk_conf_power_st::R), [`W`](clk_conf_power_st::W)."]
pub type CLK_CONF_POWER_ST = crate::Reg<clk_conf_power_st::CLK_CONF_POWER_ST_SPEC>;
#[doc = "CLK_CONF_POWER_ST"]
pub mod clk_conf_power_st;
#[doc = "MODEM_RST_CONF\n\nRead-write, reset value `0`. Fields: [`R`](modem_rst_conf::R), [`W`](modem_rst_conf::W)."]
pub type MODEM_RST_CONF = crate::Reg<modem_rst_conf::MODEM_RST_CONF_SPEC>;
#[doc = "MODEM_RST_CONF"]
pub mod modem_rst_conf;
#[doc = "CLK_CONF1\n\nRead-write, reset value `0`. Fields: [`R`](clk_conf1::R), [`W`](clk_conf1::W)."]
pub type CLK_CONF1 = crate::Reg<clk_conf1::CLK_CONF1_SPEC>;
#[doc = "CLK_CONF1"]
pub mod clk_conf1;
#[doc = "WIFI_BB_CFG\n\nRead-write, reset value `0`. Fields: [`R`](wifi_bb_cfg::R), [`W`](wifi_bb_cfg::W)."]
pub type WIFI_BB_CFG = crate::Reg<wifi_bb_cfg::WIFI_BB_CFG_SPEC>;
#[doc = "WIFI_BB_CFG"]
pub mod wifi_bb_cfg;
#[doc = "FE_CFG\n\nRead-write, reset value `0`. Fields: [`R`](fe_cfg::R), [`W`](fe_cfg::W)."]
pub type FE_CFG = crate::Reg<fe_cfg::FE_CFG_SPEC>;
#[doc = "FE_CFG"]
pub mod fe_cfg;
#[doc = "MEM_RF1_CONF\n\nRead-write, reset value `0x2070`. Fields: [`R`](mem_rf1_conf::R), [`W`](mem_rf1_conf::W)."]
pub type MEM_RF1_CONF = crate::Reg<mem_rf1_conf::MEM_RF1_CONF_SPEC>;
#[doc = "MEM_RF1_CONF"]
pub mod mem_rf1_conf;
#[doc = "MEM_RF2_CONF\n\nRead-write, reset value `0`. Fields: [`R`](mem_rf2_conf::R), [`W`](mem_rf2_conf::W)."]
pub type MEM_RF2_CONF = crate::Reg<mem_rf2_conf::MEM_RF2_CONF_SPEC>;
#[doc = "MEM_RF2_CONF"]
pub mod mem_rf2_conf;
#[doc = "BTMAC_CLK_CFG\n\nRead-write, reset value `0`. Fields: [`R`](btmac_clk_cfg::R), [`W`](btmac_clk_cfg::W)."]
pub type BTMAC_CLK_CFG = crate::Reg<btmac_clk_cfg::BTMAC_CLK_CFG_SPEC>;
#[doc = "BTMAC_CLK_CFG"]
pub mod btmac_clk_cfg;
#[doc = "MEM_MODE_CONF\n\nRead-write, reset value `0x44`. Fields: [`R`](mem_mode_conf::R), [`W`](mem_mode_conf::W)."]
pub type MEM_MODE_CONF = crate::Reg<mem_mode_conf::MEM_MODE_CONF_SPEC>;
#[doc = "MEM_MODE_CONF"]
pub mod mem_mode_conf;
#[doc = "DATE\n\nRead-write, reset value `0x0250_8080`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "DATE"]
pub mod date;
