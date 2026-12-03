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
    pub const fn root_clk_conf(self) -> ROOT_CLK_CONF {
        unsafe { <ROOT_CLK_CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - need_des"]
    #[inline(always)]
    pub const fn lp_clk_po_en(self) -> LP_CLK_PO_EN {
        unsafe { <LP_CLK_PO_EN>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need_des"]
    #[inline(always)]
    pub const fn misc(self) -> MISC {
        unsafe { <MISC>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - need_des"]
    #[inline(always)]
    pub const fn timer(self) -> TIMER {
        unsafe { <TIMER>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - need_des"]
    #[inline(always)]
    pub const fn wdt(self) -> WDT {
        unsafe { <WDT>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - need_des"]
    #[inline(always)]
    pub const fn clockcali(self) -> CLOCKCALI {
        unsafe { <CLOCKCALI>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - need_des"]
    #[inline(always)]
    pub const fn anaperi(self) -> ANAPERI {
        unsafe { <ANAPERI>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - need_des"]
    #[inline(always)]
    pub const fn huk(self) -> HUK {
        unsafe { <HUK>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need_des"]
    #[inline(always)]
    pub const fn fosc_dfreq(self) -> FOSC_DFREQ {
        unsafe { <FOSC_DFREQ>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - need_des"]
    #[inline(always)]
    pub const fn rc32k_dfreq(self) -> RC32K_DFREQ {
        unsafe { <RC32K_DFREQ>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - need_des"]
    #[inline(always)]
    pub const fn sosc_dfreq(self) -> SOSC_DFREQ {
        unsafe { <SOSC_DFREQ>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - need_des"]
    #[inline(always)]
    pub const fn xtal32k(self) -> XTAL32K {
        unsafe { <XTAL32K>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - need_des"]
    #[inline(always)]
    pub const fn hpcore0_reset_cause(self) -> HPCORE0_RESET_CAUSE {
        unsafe { <HPCORE0_RESET_CAUSE>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - need_des"]
    #[inline(always)]
    pub const fn hpcore1_reset_cause(self) -> HPCORE1_RESET_CAUSE {
        unsafe { <HPCORE1_RESET_CAUSE>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - need_des"]
    #[inline(always)]
    pub const fn lpcore_reset_cause(self) -> LPCORE_RESET_CAUSE {
        unsafe { <LPCORE_RESET_CAUSE>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - need_des"]
    #[inline(always)]
    pub const fn hpcore0_reset_ctrl(self) -> HPCORE0_RESET_CTRL {
        unsafe { <HPCORE0_RESET_CTRL>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - need_des"]
    #[inline(always)]
    pub const fn hpcore1_reset_ctrl(self) -> HPCORE1_RESET_CTRL {
        unsafe { <HPCORE1_RESET_CTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - need_des"]
    #[inline(always)]
    pub const fn touch_aon(self) -> TOUCH_AON {
        unsafe { <TOUCH_AON>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - HP Clock Control Register."]
    #[inline(always)]
    pub const fn hp_clk_ctrl(self) -> HP_CLK_CTRL {
        unsafe { <HP_CLK_CTRL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - need_des"]
    #[inline(always)]
    pub const fn cpll_div(self) -> CPLL_DIV {
        unsafe { <CPLL_DIV>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - need_des"]
    #[inline(always)]
    pub const fn apll_div(self) -> APLL_DIV {
        unsafe { <APLL_DIV>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - need_des"]
    #[inline(always)]
    pub const fn mspi_div(self) -> MSPI_DIV {
        unsafe { <MSPI_DIV>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - need_des"]
    #[inline(always)]
    pub const fn lp_adi(self) -> LP_ADI {
        unsafe { <LP_ADI>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - need_des"]
    #[inline(always)]
    pub const fn lproot_clk_div(self) -> LPROOT_CLK_DIV {
        unsafe { <LPROOT_CLK_DIV>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - need_des"]
    #[inline(always)]
    pub const fn cpll_cfg(self) -> CPLL_CFG {
        unsafe { <CPLL_CFG>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - need_des"]
    #[inline(always)]
    pub const fn apll_sdm(self) -> APLL_SDM {
        unsafe { <APLL_SDM>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - need_des"]
    #[inline(always)]
    pub const fn rtc_sar2_pwdet_cct(self) -> RTC_SAR2_PWDET_CCT {
        unsafe { <RTC_SAR2_PWDET_CCT>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x3fc - need_des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0x0400_0000`. Fields: [`R`](root_clk_conf::R), [`W`](root_clk_conf::W)."]
pub type ROOT_CLK_CONF = crate::Reg<root_clk_conf::ROOT_CLK_CONF_SPEC>;
#[doc = "need_des"]
pub mod root_clk_conf;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_clk_po_en::R), [`W`](lp_clk_po_en::W)."]
pub type LP_CLK_PO_EN = crate::Reg<lp_clk_po_en::LP_CLK_PO_EN_SPEC>;
#[doc = "need_des"]
pub mod lp_clk_po_en;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](misc::R), [`W`](misc::W)."]
pub type MISC = crate::Reg<misc::MISC_SPEC>;
#[doc = "need_des"]
pub mod misc;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](timer::R), [`W`](timer::W)."]
pub type TIMER = crate::Reg<timer::TIMER_SPEC>;
#[doc = "need_des"]
pub mod timer;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](wdt::R), [`W`](wdt::W)."]
pub type WDT = crate::Reg<wdt::WDT_SPEC>;
#[doc = "need_des"]
pub mod wdt;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](clockcali::R), [`W`](clockcali::W)."]
pub type CLOCKCALI = crate::Reg<clockcali::CLOCKCALI_SPEC>;
#[doc = "need_des"]
pub mod clockcali;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](anaperi::R), [`W`](anaperi::W)."]
pub type ANAPERI = crate::Reg<anaperi::ANAPERI_SPEC>;
#[doc = "need_des"]
pub mod anaperi;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](huk::R), [`W`](huk::W)."]
pub type HUK = crate::Reg<huk::HUK_SPEC>;
#[doc = "need_des"]
pub mod huk;
#[doc = "need_des\n\nRead-write, reset value `0x4140_0000`. Fields: [`R`](fosc_dfreq::R), [`W`](fosc_dfreq::W)."]
pub type FOSC_DFREQ = crate::Reg<fosc_dfreq::FOSC_DFREQ_SPEC>;
#[doc = "need_des"]
pub mod fosc_dfreq;
#[doc = "need_des\n\nRead-write, reset value `0x028a`. Fields: [`R`](rc32k_dfreq::R), [`W`](rc32k_dfreq::W)."]
pub type RC32K_DFREQ = crate::Reg<rc32k_dfreq::RC32K_DFREQ_SPEC>;
#[doc = "need_des"]
pub mod rc32k_dfreq;
#[doc = "need_des\n\nRead-write, reset value `0x2b00_0000`. Fields: [`R`](sosc_dfreq::R), [`W`](sosc_dfreq::W)."]
pub type SOSC_DFREQ = crate::Reg<sosc_dfreq::SOSC_DFREQ_SPEC>;
#[doc = "need_des"]
pub mod sosc_dfreq;
#[doc = "need_des\n\nRead-write, reset value `0x66c0_0000`. Fields: [`R`](xtal32k::R), [`W`](xtal32k::W)."]
pub type XTAL32K = crate::Reg<xtal32k::XTAL32K_SPEC>;
#[doc = "need_des"]
pub mod xtal32k;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hpcore0_reset_cause::R), [`W`](hpcore0_reset_cause::W)."]
pub type HPCORE0_RESET_CAUSE = crate::Reg<hpcore0_reset_cause::HPCORE0_RESET_CAUSE_SPEC>;
#[doc = "need_des"]
pub mod hpcore0_reset_cause;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](hpcore1_reset_cause::R), [`W`](hpcore1_reset_cause::W)."]
pub type HPCORE1_RESET_CAUSE = crate::Reg<hpcore1_reset_cause::HPCORE1_RESET_CAUSE_SPEC>;
#[doc = "need_des"]
pub mod hpcore1_reset_cause;
#[doc = "need_des\n\nRead-write, reset value `0x2000_0000`. Fields: [`R`](lpcore_reset_cause::R), [`W`](lpcore_reset_cause::W)."]
pub type LPCORE_RESET_CAUSE = crate::Reg<lpcore_reset_cause::LPCORE_RESET_CAUSE_SPEC>;
#[doc = "need_des"]
pub mod lpcore_reset_cause;
#[doc = "need_des\n\nRead-write, reset value `0x4001_0000`. Fields: [`R`](hpcore0_reset_ctrl::R), [`W`](hpcore0_reset_ctrl::W)."]
pub type HPCORE0_RESET_CTRL = crate::Reg<hpcore0_reset_ctrl::HPCORE0_RESET_CTRL_SPEC>;
#[doc = "need_des"]
pub mod hpcore0_reset_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x4001_0000`. Fields: [`R`](hpcore1_reset_ctrl::R), [`W`](hpcore1_reset_ctrl::W)."]
pub type HPCORE1_RESET_CTRL = crate::Reg<hpcore1_reset_ctrl::HPCORE1_RESET_CTRL_SPEC>;
#[doc = "need_des"]
pub mod hpcore1_reset_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_aon::R), [`W`](touch_aon::W)."]
pub type TOUCH_AON = crate::Reg<touch_aon::TOUCH_AON_SPEC>;
#[doc = "need_des"]
pub mod touch_aon;
#[doc = "HP Clock Control Register.\n\nRead-only, reset value `0x28`. Fields: [`R`](hp_clk_ctrl::R)."]
pub type HP_CLK_CTRL = crate::Reg<hp_clk_ctrl::HP_CLK_CTRL_SPEC>;
#[doc = "HP Clock Control Register."]
pub mod hp_clk_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0xf2`. Fields: [`R`](cpll_div::R), [`W`](cpll_div::W)."]
pub type CPLL_DIV = crate::Reg<cpll_div::CPLL_DIV_SPEC>;
#[doc = "need_des"]
pub mod cpll_div;
#[doc = "need_des\n\nRead-write, reset value `0x85`. Fields: [`R`](apll_div::R), [`W`](apll_div::W)."]
pub type APLL_DIV = crate::Reg<apll_div::APLL_DIV_SPEC>;
#[doc = "need_des"]
pub mod apll_div;
#[doc = "need_des\n\nRead-write, reset value `0xc1`. Fields: [`R`](mspi_div::R), [`W`](mspi_div::W)."]
pub type MSPI_DIV = crate::Reg<mspi_div::MSPI_DIV_SPEC>;
#[doc = "need_des"]
pub mod mspi_div;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_adi::R), [`W`](lp_adi::W)."]
pub type LP_ADI = crate::Reg<lp_adi::LP_ADI_SPEC>;
#[doc = "need_des"]
pub mod lp_adi;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lproot_clk_div::R), [`W`](lproot_clk_div::W)."]
pub type LPROOT_CLK_DIV = crate::Reg<lproot_clk_div::LPROOT_CLK_DIV_SPEC>;
#[doc = "need_des"]
pub mod lproot_clk_div;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](cpll_cfg::R), [`W`](cpll_cfg::W)."]
pub type CPLL_CFG = crate::Reg<cpll_cfg::CPLL_CFG_SPEC>;
#[doc = "need_des"]
pub mod cpll_cfg;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](apll_sdm::R), [`W`](apll_sdm::W)."]
pub type APLL_SDM = crate::Reg<apll_sdm::APLL_SDM_SPEC>;
#[doc = "need_des"]
pub mod apll_sdm;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](rtc_sar2_pwdet_cct::R), [`W`](rtc_sar2_pwdet_cct::W)."]
pub type RTC_SAR2_PWDET_CCT = crate::Reg<rtc_sar2_pwdet_cct::RTC_SAR2_PWDET_CCT_SPEC>;
#[doc = "need_des"]
pub mod rtc_sar2_pwdet_cct;
#[doc = "need_des\n\nRead-write, reset value `0x0250_7300`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "need_des"]
pub mod date;
