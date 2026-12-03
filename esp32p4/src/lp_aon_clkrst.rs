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
    pub const fn lp_aonclkrst_lp_clk_conf(self) -> LP_AONCLKRST_LP_CLK_CONF {
        unsafe { <LP_AONCLKRST_LP_CLK_CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_lp_clk_po_en(self) -> LP_AONCLKRST_LP_CLK_PO_EN {
        unsafe { <LP_AONCLKRST_LP_CLK_PO_EN>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_lp_clk_en(self) -> LP_AONCLKRST_LP_CLK_EN {
        unsafe { <LP_AONCLKRST_LP_CLK_EN>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_lp_rst_en(self) -> LP_AONCLKRST_LP_RST_EN {
        unsafe { <LP_AONCLKRST_LP_RST_EN>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_reset_cause(self) -> LP_AONCLKRST_RESET_CAUSE {
        unsafe { <LP_AONCLKRST_RESET_CAUSE>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_hpcpu_reset_ctrl0(self) -> LP_AONCLKRST_HPCPU_RESET_CTRL0 {
        unsafe { <LP_AONCLKRST_HPCPU_RESET_CTRL0>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_hpcpu_reset_ctrl1(self) -> LP_AONCLKRST_HPCPU_RESET_CTRL1 {
        unsafe { <LP_AONCLKRST_HPCPU_RESET_CTRL1>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_fosc_cntl(self) -> LP_AONCLKRST_FOSC_CNTL {
        unsafe { <LP_AONCLKRST_FOSC_CNTL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_rc32k_cntl(self) -> LP_AONCLKRST_RC32K_CNTL {
        unsafe { <LP_AONCLKRST_RC32K_CNTL>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_sosc_cntl(self) -> LP_AONCLKRST_SOSC_CNTL {
        unsafe { <LP_AONCLKRST_SOSC_CNTL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_clk_to_hp(self) -> LP_AONCLKRST_CLK_TO_HP {
        unsafe { <LP_AONCLKRST_CLK_TO_HP>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_lpmem_force(self) -> LP_AONCLKRST_LPMEM_FORCE {
        unsafe { <LP_AONCLKRST_LPMEM_FORCE>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_xtal32k(self) -> LP_AONCLKRST_XTAL32K {
        unsafe { <LP_AONCLKRST_XTAL32K>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_mux_hpsys_reset_bypass(self) -> LP_AONCLKRST_MUX_HPSYS_RESET_BYPASS {
        unsafe { <LP_AONCLKRST_MUX_HPSYS_RESET_BYPASS>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_hpsys_0_reset_bypass(self) -> LP_AONCLKRST_HPSYS_0_RESET_BYPASS {
        unsafe { <LP_AONCLKRST_HPSYS_0_RESET_BYPASS>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_hpsys_apm_reset_bypass(self) -> LP_AONCLKRST_HPSYS_APM_RESET_BYPASS {
        unsafe { <LP_AONCLKRST_HPSYS_APM_RESET_BYPASS>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - HP Clock Control Register."]
    #[inline(always)]
    pub const fn lp_aonclkrst_hp_clk_ctrl(self) -> LP_AONCLKRST_HP_CLK_CTRL {
        unsafe { <LP_AONCLKRST_HP_CLK_CTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - HP USB Clock Reset Control Register."]
    #[inline(always)]
    pub const fn lp_aonclkrst_hp_usb_clkrst_ctrl0(self) -> LP_AONCLKRST_HP_USB_CLKRST_CTRL0 {
        unsafe { <LP_AONCLKRST_HP_USB_CLKRST_CTRL0>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - HP USB Clock Reset Control Register."]
    #[inline(always)]
    pub const fn lp_aonclkrst_hp_usb_clkrst_ctrl1(self) -> LP_AONCLKRST_HP_USB_CLKRST_CTRL1 {
        unsafe { <LP_AONCLKRST_HP_USB_CLKRST_CTRL1>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_hp_sdmmc_emac_rst_ctrl(self) -> LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL {
        unsafe { <LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x3fc - need_des"]
    #[inline(always)]
    pub const fn lp_aonclkrst_date(self) -> LP_AONCLKRST_DATE {
        unsafe { <LP_AONCLKRST_DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0x04`. Fields: [`R`](lp_aonclkrst_lp_clk_conf::R), [`W`](lp_aonclkrst_lp_clk_conf::W)."]
pub type LP_AONCLKRST_LP_CLK_CONF =
    crate::Reg<lp_aonclkrst_lp_clk_conf::LP_AONCLKRST_LP_CLK_CONF_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_lp_clk_conf;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_aonclkrst_lp_clk_po_en::R), [`W`](lp_aonclkrst_lp_clk_po_en::W)."]
pub type LP_AONCLKRST_LP_CLK_PO_EN =
    crate::Reg<lp_aonclkrst_lp_clk_po_en::LP_AONCLKRST_LP_CLK_PO_EN_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_lp_clk_po_en;
#[doc = "need_des\n\nRead-write, reset value `0x0800_0000`. Fields: [`R`](lp_aonclkrst_lp_clk_en::R), [`W`](lp_aonclkrst_lp_clk_en::W)."]
pub type LP_AONCLKRST_LP_CLK_EN = crate::Reg<lp_aonclkrst_lp_clk_en::LP_AONCLKRST_LP_CLK_EN_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_lp_clk_en;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_aonclkrst_lp_rst_en::R), [`W`](lp_aonclkrst_lp_rst_en::W)."]
pub type LP_AONCLKRST_LP_RST_EN = crate::Reg<lp_aonclkrst_lp_rst_en::LP_AONCLKRST_LP_RST_EN_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_lp_rst_en;
#[doc = "need_des\n\nRead-write, reset value `0x0200_0000`. Fields: [`R`](lp_aonclkrst_reset_cause::R), [`W`](lp_aonclkrst_reset_cause::W)."]
pub type LP_AONCLKRST_RESET_CAUSE =
    crate::Reg<lp_aonclkrst_reset_cause::LP_AONCLKRST_RESET_CAUSE_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_reset_cause;
#[doc = "need_des\n\nRead-write, reset value `0x8002_8002`. Fields: [`R`](lp_aonclkrst_hpcpu_reset_ctrl0::R), [`W`](lp_aonclkrst_hpcpu_reset_ctrl0::W)."]
pub type LP_AONCLKRST_HPCPU_RESET_CTRL0 =
    crate::Reg<lp_aonclkrst_hpcpu_reset_ctrl0::LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_hpcpu_reset_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_aonclkrst_hpcpu_reset_ctrl1::R), [`W`](lp_aonclkrst_hpcpu_reset_ctrl1::W)."]
pub type LP_AONCLKRST_HPCPU_RESET_CTRL1 =
    crate::Reg<lp_aonclkrst_hpcpu_reset_ctrl1::LP_AONCLKRST_HPCPU_RESET_CTRL1_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_hpcpu_reset_ctrl1;
#[doc = "need_des\n\nRead-write, reset value `0x6400_0000`. Fields: [`R`](lp_aonclkrst_fosc_cntl::R), [`W`](lp_aonclkrst_fosc_cntl::W)."]
pub type LP_AONCLKRST_FOSC_CNTL = crate::Reg<lp_aonclkrst_fosc_cntl::LP_AONCLKRST_FOSC_CNTL_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_fosc_cntl;
#[doc = "need_des\n\nRead-write, reset value `0x028a`. Fields: [`R`](lp_aonclkrst_rc32k_cntl::R), [`W`](lp_aonclkrst_rc32k_cntl::W)."]
pub type LP_AONCLKRST_RC32K_CNTL =
    crate::Reg<lp_aonclkrst_rc32k_cntl::LP_AONCLKRST_RC32K_CNTL_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_rc32k_cntl;
#[doc = "need_des\n\nRead-write, reset value `0x2b00_0000`. Fields: [`R`](lp_aonclkrst_sosc_cntl::R), [`W`](lp_aonclkrst_sosc_cntl::W)."]
pub type LP_AONCLKRST_SOSC_CNTL = crate::Reg<lp_aonclkrst_sosc_cntl::LP_AONCLKRST_SOSC_CNTL_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_sosc_cntl;
#[doc = "need_des\n\nRead-write, reset value `0xf000_0000`. Fields: [`R`](lp_aonclkrst_clk_to_hp::R), [`W`](lp_aonclkrst_clk_to_hp::W)."]
pub type LP_AONCLKRST_CLK_TO_HP = crate::Reg<lp_aonclkrst_clk_to_hp::LP_AONCLKRST_CLK_TO_HP_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_clk_to_hp;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_aonclkrst_lpmem_force::R), [`W`](lp_aonclkrst_lpmem_force::W)."]
pub type LP_AONCLKRST_LPMEM_FORCE =
    crate::Reg<lp_aonclkrst_lpmem_force::LP_AONCLKRST_LPMEM_FORCE_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_lpmem_force;
#[doc = "need_des\n\nRead-write, reset value `0x66c0_0000`. Fields: [`R`](lp_aonclkrst_xtal32k::R), [`W`](lp_aonclkrst_xtal32k::W)."]
pub type LP_AONCLKRST_XTAL32K = crate::Reg<lp_aonclkrst_xtal32k::LP_AONCLKRST_XTAL32K_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_xtal32k;
#[doc = "need_des\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](lp_aonclkrst_mux_hpsys_reset_bypass::R), [`W`](lp_aonclkrst_mux_hpsys_reset_bypass::W)."]
pub type LP_AONCLKRST_MUX_HPSYS_RESET_BYPASS =
    crate::Reg<lp_aonclkrst_mux_hpsys_reset_bypass::LP_AONCLKRST_MUX_HPSYS_RESET_BYPASS_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_mux_hpsys_reset_bypass;
#[doc = "need_des\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](lp_aonclkrst_hpsys_0_reset_bypass::R), [`W`](lp_aonclkrst_hpsys_0_reset_bypass::W)."]
pub type LP_AONCLKRST_HPSYS_0_RESET_BYPASS =
    crate::Reg<lp_aonclkrst_hpsys_0_reset_bypass::LP_AONCLKRST_HPSYS_0_RESET_BYPASS_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_hpsys_0_reset_bypass;
#[doc = "need_des\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](lp_aonclkrst_hpsys_apm_reset_bypass::R), [`W`](lp_aonclkrst_hpsys_apm_reset_bypass::W)."]
pub type LP_AONCLKRST_HPSYS_APM_RESET_BYPASS =
    crate::Reg<lp_aonclkrst_hpsys_apm_reset_bypass::LP_AONCLKRST_HPSYS_APM_RESET_BYPASS_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_hpsys_apm_reset_bypass;
#[doc = "HP Clock Control Register.\n\nRead-write, reset value `0x1fff_fffc`. Fields: [`R`](lp_aonclkrst_hp_clk_ctrl::R), [`W`](lp_aonclkrst_hp_clk_ctrl::W)."]
pub type LP_AONCLKRST_HP_CLK_CTRL =
    crate::Reg<lp_aonclkrst_hp_clk_ctrl::LP_AONCLKRST_HP_CLK_CTRL_SPEC>;
#[doc = "HP Clock Control Register."]
pub mod lp_aonclkrst_hp_clk_ctrl;
#[doc = "HP USB Clock Reset Control Register.\n\nRead-write, reset value `0x09c4_c27a`. Fields: [`R`](lp_aonclkrst_hp_usb_clkrst_ctrl0::R), [`W`](lp_aonclkrst_hp_usb_clkrst_ctrl0::W)."]
pub type LP_AONCLKRST_HP_USB_CLKRST_CTRL0 =
    crate::Reg<lp_aonclkrst_hp_usb_clkrst_ctrl0::LP_AONCLKRST_HP_USB_CLKRST_CTRL0_SPEC>;
#[doc = "HP USB Clock Reset Control Register."]
pub mod lp_aonclkrst_hp_usb_clkrst_ctrl0;
#[doc = "HP USB Clock Reset Control Register.\n\nRead-write, reset value `0xc000_0000`. Fields: [`R`](lp_aonclkrst_hp_usb_clkrst_ctrl1::R), [`W`](lp_aonclkrst_hp_usb_clkrst_ctrl1::W)."]
pub type LP_AONCLKRST_HP_USB_CLKRST_CTRL1 =
    crate::Reg<lp_aonclkrst_hp_usb_clkrst_ctrl1::LP_AONCLKRST_HP_USB_CLKRST_CTRL1_SPEC>;
#[doc = "HP USB Clock Reset Control Register."]
pub mod lp_aonclkrst_hp_usb_clkrst_ctrl1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_aonclkrst_hp_sdmmc_emac_rst_ctrl::R), [`W`](lp_aonclkrst_hp_sdmmc_emac_rst_ctrl::W)."]
pub type LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL =
    crate::Reg<lp_aonclkrst_hp_sdmmc_emac_rst_ctrl::LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_hp_sdmmc_emac_rst_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_aonclkrst_date::R), [`W`](lp_aonclkrst_date::W)."]
pub type LP_AONCLKRST_DATE = crate::Reg<lp_aonclkrst_date::LP_AONCLKRST_DATE_SPEC>;
#[doc = "need_des"]
pub mod lp_aonclkrst_date;
