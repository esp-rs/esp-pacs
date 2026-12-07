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
    #[doc = "0x04 - LP_TIMER_CONF"]
    #[inline(always)]
    pub const fn lp_timer_conf(self) -> LP_TIMER_CONF {
        unsafe { <LP_TIMER_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - COEX_LP_CLK_CONF"]
    #[inline(always)]
    pub const fn coex_lp_clk_conf(self) -> COEX_LP_CLK_CONF {
        unsafe { <COEX_LP_CLK_CONF>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - WIFI_LP_CLK_CONF"]
    #[inline(always)]
    pub const fn wifi_lp_clk_conf(self) -> WIFI_LP_CLK_CONF {
        unsafe { <WIFI_LP_CLK_CONF>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - MODEM_SRC_CLK_CONF"]
    #[inline(always)]
    pub const fn modem_src_clk_conf(self) -> MODEM_SRC_CLK_CONF {
        unsafe { <MODEM_SRC_CLK_CONF>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - MODEM_32K_CLK_CONF"]
    #[inline(always)]
    pub const fn modem_32k_clk_conf(self) -> MODEM_32K_CLK_CONF {
        unsafe { <MODEM_32K_CLK_CONF>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - CLK_CONF"]
    #[inline(always)]
    pub const fn clk_conf(self) -> CLK_CONF {
        unsafe { <CLK_CONF>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - CLK_CONF_FORCE_ON"]
    #[inline(always)]
    pub const fn clk_conf_force_on(self) -> CLK_CONF_FORCE_ON {
        unsafe { <CLK_CONF_FORCE_ON>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - CLK_CONF_POWER_ST"]
    #[inline(always)]
    pub const fn clk_conf_power_st(self) -> CLK_CONF_POWER_ST {
        unsafe { <CLK_CONF_POWER_ST>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - RST_CONF"]
    #[inline(always)]
    pub const fn rst_conf(self) -> RST_CONF {
        unsafe { <RST_CONF>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - TICK_CONF"]
    #[inline(always)]
    pub const fn tick_conf(self) -> TICK_CONF {
        unsafe { <TICK_CONF>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - MEM_CONF"]
    #[inline(always)]
    pub const fn mem_conf(self) -> MEM_CONF {
        unsafe { <MEM_CONF>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - MEM_RF1_AUX_CTRL"]
    #[inline(always)]
    pub const fn mem_rf1_aux_ctrl(self) -> MEM_RF1_AUX_CTRL {
        unsafe { <MEM_RF1_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - MEM_RF2_AUX_CTRL"]
    #[inline(always)]
    pub const fn mem_rf2_aux_ctrl(self) -> MEM_RF2_AUX_CTRL {
        unsafe { <MEM_RF2_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - APB_MEM_SEL"]
    #[inline(always)]
    pub const fn apb_mem_sel(self) -> APB_MEM_SEL {
        unsafe { <APB_MEM_SEL>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - DCMEM_VALID_0"]
    #[inline(always)]
    pub const fn dcmem_valid_0(self) -> DCMEM_VALID_0 {
        unsafe { <DCMEM_VALID_0>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - DCMEM_VALID_1"]
    #[inline(always)]
    pub const fn dcmem_valid_1(self) -> DCMEM_VALID_1 {
        unsafe { <DCMEM_VALID_1>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - DCMEM_VALID_2"]
    #[inline(always)]
    pub const fn dcmem_valid_2(self) -> DCMEM_VALID_2 {
        unsafe { <DCMEM_VALID_2>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - DCMEM_VALID_3"]
    #[inline(always)]
    pub const fn dcmem_valid_3(self) -> DCMEM_VALID_3 {
        unsafe { <DCMEM_VALID_3>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - MODEM_INTR_WAKEUP_CONF"]
    #[inline(always)]
    pub const fn modem_intr_wakeup_conf(self) -> MODEM_INTR_WAKEUP_CONF {
        unsafe { <MODEM_INTR_WAKEUP_CONF>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - MODEM_INTR_STATUS"]
    #[inline(always)]
    pub const fn modem_intr_status(self) -> MODEM_INTR_STATUS {
        unsafe { <MODEM_INTR_STATUS>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - MEM_CONF2"]
    #[inline(always)]
    pub const fn mem_conf2(self) -> MEM_CONF2 {
        unsafe { <MEM_CONF2>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - DATE"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
}
#[doc = "TEST_CONF\n\nRead-write, reset value `0`. Fields: [`R`](test_conf::R), [`W`](test_conf::W)."]
pub type TEST_CONF = crate::Reg<test_conf::TEST_CONF_SPEC>;
#[doc = "TEST_CONF"]
pub mod test_conf;
#[doc = "LP_TIMER_CONF\n\nRead-write, reset value `0`. Fields: [`R`](lp_timer_conf::R), [`W`](lp_timer_conf::W)."]
pub type LP_TIMER_CONF = crate::Reg<lp_timer_conf::LP_TIMER_CONF_SPEC>;
#[doc = "LP_TIMER_CONF"]
pub mod lp_timer_conf;
#[doc = "COEX_LP_CLK_CONF\n\nRead-write, reset value `0`. Fields: [`R`](coex_lp_clk_conf::R), [`W`](coex_lp_clk_conf::W)."]
pub type COEX_LP_CLK_CONF = crate::Reg<coex_lp_clk_conf::COEX_LP_CLK_CONF_SPEC>;
#[doc = "COEX_LP_CLK_CONF"]
pub mod coex_lp_clk_conf;
#[doc = "WIFI_LP_CLK_CONF\n\nRead-write, reset value `0`. Fields: [`R`](wifi_lp_clk_conf::R), [`W`](wifi_lp_clk_conf::W)."]
pub type WIFI_LP_CLK_CONF = crate::Reg<wifi_lp_clk_conf::WIFI_LP_CLK_CONF_SPEC>;
#[doc = "WIFI_LP_CLK_CONF"]
pub mod wifi_lp_clk_conf;
#[doc = "MODEM_SRC_CLK_CONF\n\nRead-write, reset value `0`. Fields: [`R`](modem_src_clk_conf::R), [`W`](modem_src_clk_conf::W)."]
pub type MODEM_SRC_CLK_CONF = crate::Reg<modem_src_clk_conf::MODEM_SRC_CLK_CONF_SPEC>;
#[doc = "MODEM_SRC_CLK_CONF"]
pub mod modem_src_clk_conf;
#[doc = "MODEM_32K_CLK_CONF\n\nRead-write, reset value `0`. Fields: [`R`](modem_32k_clk_conf::R), [`W`](modem_32k_clk_conf::W)."]
pub type MODEM_32K_CLK_CONF = crate::Reg<modem_32k_clk_conf::MODEM_32K_CLK_CONF_SPEC>;
#[doc = "MODEM_32K_CLK_CONF"]
pub mod modem_32k_clk_conf;
#[doc = "CLK_CONF\n\nRead-write, reset value `0`. Fields: [`R`](clk_conf::R), [`W`](clk_conf::W)."]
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
#[doc = "RST_CONF\n\nRead-write, reset value `0`. Fields: [`R`](rst_conf::R), [`W`](rst_conf::W)."]
pub type RST_CONF = crate::Reg<rst_conf::RST_CONF_SPEC>;
#[doc = "RST_CONF"]
pub mod rst_conf;
#[doc = "TICK_CONF\n\nRead-write, reset value `0x27`. Fields: [`R`](tick_conf::R), [`W`](tick_conf::W)."]
pub type TICK_CONF = crate::Reg<tick_conf::TICK_CONF_SPEC>;
#[doc = "TICK_CONF"]
pub mod tick_conf;
#[doc = "MEM_CONF\n\nRead-write, reset value `0x0888_8888`. Fields: [`R`](mem_conf::R), [`W`](mem_conf::W)."]
pub type MEM_CONF = crate::Reg<mem_conf::MEM_CONF_SPEC>;
#[doc = "MEM_CONF"]
pub mod mem_conf;
#[doc = "MEM_RF1_AUX_CTRL\n\nRead-write, reset value `0x2070`. Fields: [`R`](mem_rf1_aux_ctrl::R), [`W`](mem_rf1_aux_ctrl::W)."]
pub type MEM_RF1_AUX_CTRL = crate::Reg<mem_rf1_aux_ctrl::MEM_RF1_AUX_CTRL_SPEC>;
#[doc = "MEM_RF1_AUX_CTRL"]
pub mod mem_rf1_aux_ctrl;
#[doc = "MEM_RF2_AUX_CTRL\n\nRead-write, reset value `0`. Fields: [`R`](mem_rf2_aux_ctrl::R), [`W`](mem_rf2_aux_ctrl::W)."]
pub type MEM_RF2_AUX_CTRL = crate::Reg<mem_rf2_aux_ctrl::MEM_RF2_AUX_CTRL_SPEC>;
#[doc = "MEM_RF2_AUX_CTRL"]
pub mod mem_rf2_aux_ctrl;
#[doc = "APB_MEM_SEL\n\nRead-write, reset value `0`. Fields: [`R`](apb_mem_sel::R), [`W`](apb_mem_sel::W)."]
pub type APB_MEM_SEL = crate::Reg<apb_mem_sel::APB_MEM_SEL_SPEC>;
#[doc = "APB_MEM_SEL"]
pub mod apb_mem_sel;
#[doc = "DCMEM_VALID_0\n\nRead-write, reset value `0`. Fields: [`R`](dcmem_valid_0::R), [`W`](dcmem_valid_0::W)."]
pub type DCMEM_VALID_0 = crate::Reg<dcmem_valid_0::DCMEM_VALID_0_SPEC>;
#[doc = "DCMEM_VALID_0"]
pub mod dcmem_valid_0;
#[doc = "DCMEM_VALID_1\n\nRead-write, reset value `0`. Fields: [`R`](dcmem_valid_1::R), [`W`](dcmem_valid_1::W)."]
pub type DCMEM_VALID_1 = crate::Reg<dcmem_valid_1::DCMEM_VALID_1_SPEC>;
#[doc = "DCMEM_VALID_1"]
pub mod dcmem_valid_1;
#[doc = "DCMEM_VALID_2\n\nRead-write, reset value `0`. Fields: [`R`](dcmem_valid_2::R), [`W`](dcmem_valid_2::W)."]
pub type DCMEM_VALID_2 = crate::Reg<dcmem_valid_2::DCMEM_VALID_2_SPEC>;
#[doc = "DCMEM_VALID_2"]
pub mod dcmem_valid_2;
#[doc = "DCMEM_VALID_3\n\nRead-write, reset value `0`. Fields: [`R`](dcmem_valid_3::R), [`W`](dcmem_valid_3::W)."]
pub type DCMEM_VALID_3 = crate::Reg<dcmem_valid_3::DCMEM_VALID_3_SPEC>;
#[doc = "DCMEM_VALID_3"]
pub mod dcmem_valid_3;
#[doc = "MODEM_INTR_WAKEUP_CONF\n\nRead-write, reset value `0x3fff`. Fields: [`R`](modem_intr_wakeup_conf::R), [`W`](modem_intr_wakeup_conf::W)."]
pub type MODEM_INTR_WAKEUP_CONF = crate::Reg<modem_intr_wakeup_conf::MODEM_INTR_WAKEUP_CONF_SPEC>;
#[doc = "MODEM_INTR_WAKEUP_CONF"]
pub mod modem_intr_wakeup_conf;
#[doc = "MODEM_INTR_STATUS\n\nRead-write, reset value `0`. Fields: [`R`](modem_intr_status::R), [`W`](modem_intr_status::W)."]
pub type MODEM_INTR_STATUS = crate::Reg<modem_intr_status::MODEM_INTR_STATUS_SPEC>;
#[doc = "MODEM_INTR_STATUS"]
pub mod modem_intr_status;
#[doc = "MEM_CONF2\n\nRead-write, reset value `0x04`. Fields: [`R`](mem_conf2::R), [`W`](mem_conf2::W)."]
pub type MEM_CONF2 = crate::Reg<mem_conf2::MEM_CONF2_SPEC>;
#[doc = "MEM_CONF2"]
pub mod mem_conf2;
#[doc = "DATE\n\nRead-write, reset value `0x0250_8150`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "DATE"]
pub mod date;
