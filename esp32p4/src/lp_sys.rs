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
    pub const fn lp_sys_ver_date(self) -> LP_SYS_VER_DATE {
        unsafe { <LP_SYS_VER_DATE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - need_des"]
    #[inline(always)]
    pub const fn clk_sel_ctrl(self) -> CLK_SEL_CTRL {
        unsafe { <CLK_SEL_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need_des"]
    #[inline(always)]
    pub const fn sys_ctrl(self) -> SYS_CTRL {
        unsafe { <SYS_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - need_des"]
    #[inline(always)]
    pub const fn lp_clk_ctrl(self) -> LP_CLK_CTRL {
        unsafe { <LP_CLK_CTRL>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - need_des"]
    #[inline(always)]
    pub const fn lp_rst_ctrl(self) -> LP_RST_CTRL {
        unsafe { <LP_RST_CTRL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x18 - need_des"]
    #[inline(always)]
    pub const fn lp_core_boot_addr(self) -> LP_CORE_BOOT_ADDR {
        unsafe { <LP_CORE_BOOT_ADDR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - need_des"]
    #[inline(always)]
    pub const fn ext_wakeup1(self) -> EXT_WAKEUP1 {
        unsafe { <EXT_WAKEUP1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need_des"]
    #[inline(always)]
    pub const fn ext_wakeup1_status(self) -> EXT_WAKEUP1_STATUS {
        unsafe { <EXT_WAKEUP1_STATUS>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - need_des"]
    #[inline(always)]
    pub const fn lp_tcm_pwr_ctrl(self) -> LP_TCM_PWR_CTRL {
        unsafe { <LP_TCM_PWR_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - need_des"]
    #[inline(always)]
    pub const fn boot_addr_hp_lp(self) -> BOOT_ADDR_HP_LP {
        unsafe { <BOOT_ADDR_HP_LP>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - need_des"]
    #[inline(always)]
    pub const fn lp_store0(self) -> LP_STORE0 {
        unsafe { <LP_STORE0>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - need_des"]
    #[inline(always)]
    pub const fn lp_store1(self) -> LP_STORE1 {
        unsafe { <LP_STORE1>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - need_des"]
    #[inline(always)]
    pub const fn lp_store2(self) -> LP_STORE2 {
        unsafe { <LP_STORE2>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - need_des"]
    #[inline(always)]
    pub const fn lp_store3(self) -> LP_STORE3 {
        unsafe { <LP_STORE3>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - need_des"]
    #[inline(always)]
    pub const fn lp_store4(self) -> LP_STORE4 {
        unsafe { <LP_STORE4>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - need_des"]
    #[inline(always)]
    pub const fn lp_store5(self) -> LP_STORE5 {
        unsafe { <LP_STORE5>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - need_des"]
    #[inline(always)]
    pub const fn lp_store6(self) -> LP_STORE6 {
        unsafe { <LP_STORE6>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - need_des"]
    #[inline(always)]
    pub const fn lp_store7(self) -> LP_STORE7 {
        unsafe { <LP_STORE7>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - need_des"]
    #[inline(always)]
    pub const fn lp_store8(self) -> LP_STORE8 {
        unsafe { <LP_STORE8>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - need_des"]
    #[inline(always)]
    pub const fn lp_store9(self) -> LP_STORE9 {
        unsafe { <LP_STORE9>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - need_des"]
    #[inline(always)]
    pub const fn lp_store10(self) -> LP_STORE10 {
        unsafe { <LP_STORE10>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - need_des"]
    #[inline(always)]
    pub const fn lp_store11(self) -> LP_STORE11 {
        unsafe { <LP_STORE11>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - need_des"]
    #[inline(always)]
    pub const fn lp_store12(self) -> LP_STORE12 {
        unsafe { <LP_STORE12>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - need_des"]
    #[inline(always)]
    pub const fn lp_store13(self) -> LP_STORE13 {
        unsafe { <LP_STORE13>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - need_des"]
    #[inline(always)]
    pub const fn lp_store14(self) -> LP_STORE14 {
        unsafe { <LP_STORE14>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - need_des"]
    #[inline(always)]
    pub const fn lp_store15(self) -> LP_STORE15 {
        unsafe { <LP_STORE15>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - need_des"]
    #[inline(always)]
    pub const fn lp_probea_ctrl(self) -> LP_PROBEA_CTRL {
        unsafe { <LP_PROBEA_CTRL>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - need_des"]
    #[inline(always)]
    pub const fn lp_probeb_ctrl(self) -> LP_PROBEB_CTRL {
        unsafe { <LP_PROBEB_CTRL>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - need_des"]
    #[inline(always)]
    pub const fn lp_probe_out(self) -> LP_PROBE_OUT {
        unsafe { <LP_PROBE_OUT>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x9c - need_des"]
    #[inline(always)]
    pub const fn f2s_apb_brg_cntl(self) -> F2S_APB_BRG_CNTL {
        unsafe { <F2S_APB_BRG_CNTL>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0x100 - need_des"]
    #[inline(always)]
    pub const fn usb_ctrl(self) -> USB_CTRL {
        unsafe { <USB_CTRL>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x10c - need_des"]
    #[inline(always)]
    pub const fn ana_xpd_pad_group(self) -> ANA_XPD_PAD_GROUP {
        unsafe { <ANA_XPD_PAD_GROUP>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - need_des"]
    #[inline(always)]
    pub const fn lp_tcm_ram_rdn_eco_cs(self) -> LP_TCM_RAM_RDN_ECO_CS {
        unsafe { <LP_TCM_RAM_RDN_ECO_CS>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - need_des"]
    #[inline(always)]
    pub const fn lp_tcm_ram_rdn_eco_low(self) -> LP_TCM_RAM_RDN_ECO_LOW {
        unsafe { <LP_TCM_RAM_RDN_ECO_LOW>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - need_des"]
    #[inline(always)]
    pub const fn lp_tcm_ram_rdn_eco_high(self) -> LP_TCM_RAM_RDN_ECO_HIGH {
        unsafe { <LP_TCM_RAM_RDN_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - need_des"]
    #[inline(always)]
    pub const fn lp_tcm_rom_rdn_eco_cs(self) -> LP_TCM_ROM_RDN_ECO_CS {
        unsafe { <LP_TCM_ROM_RDN_ECO_CS>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - need_des"]
    #[inline(always)]
    pub const fn lp_tcm_rom_rdn_eco_low(self) -> LP_TCM_ROM_RDN_ECO_LOW {
        unsafe { <LP_TCM_ROM_RDN_ECO_LOW>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - need_des"]
    #[inline(always)]
    pub const fn lp_tcm_rom_rdn_eco_high(self) -> LP_TCM_ROM_RDN_ECO_HIGH {
        unsafe { <LP_TCM_ROM_RDN_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x130 - need_des"]
    #[inline(always)]
    pub const fn hp_root_clk_ctrl(self) -> HP_ROOT_CLK_CTRL {
        unsafe { <HP_ROOT_CLK_CTRL>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x138 - need_des"]
    #[inline(always)]
    pub const fn lp_pmu_rdn_eco_low(self) -> LP_PMU_RDN_ECO_LOW {
        unsafe { <LP_PMU_RDN_ECO_LOW>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - need_des"]
    #[inline(always)]
    pub const fn lp_pmu_rdn_eco_high(self) -> LP_PMU_RDN_ECO_HIGH {
        unsafe { <LP_PMU_RDN_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x148 - need_des"]
    #[inline(always)]
    pub const fn pad_comp0(self) -> PAD_COMP0 {
        unsafe { <PAD_COMP0>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - need_des"]
    #[inline(always)]
    pub const fn pad_comp1(self) -> PAD_COMP1 {
        unsafe { <PAD_COMP1>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x154 - need_des"]
    #[inline(always)]
    pub const fn backup_dma_cfg0(self) -> BACKUP_DMA_CFG0 {
        unsafe { <BACKUP_DMA_CFG0>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - need_des"]
    #[inline(always)]
    pub const fn backup_dma_cfg1(self) -> BACKUP_DMA_CFG1 {
        unsafe { <BACKUP_DMA_CFG1>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - need_des"]
    #[inline(always)]
    pub const fn backup_dma_cfg2(self) -> BACKUP_DMA_CFG2 {
        unsafe { <BACKUP_DMA_CFG2>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x164 - need_des"]
    #[inline(always)]
    pub const fn boot_addr_hp_core1(self) -> BOOT_ADDR_HP_CORE1 {
        unsafe { <BOOT_ADDR_HP_CORE1>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - need_des"]
    #[inline(always)]
    pub const fn lp_addrhole_addr(self) -> LP_ADDRHOLE_ADDR {
        unsafe { <LP_ADDRHOLE_ADDR>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - need_des"]
    #[inline(always)]
    pub const fn lp_addrhole_info(self) -> LP_ADDRHOLE_INFO {
        unsafe { <LP_ADDRHOLE_INFO>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - raw interrupt register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - masked interrupt register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - masked interrupt register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - need_des"]
    #[inline(always)]
    pub const fn hp_mem_aux_ctrl(self) -> HP_MEM_AUX_CTRL {
        unsafe { <HP_MEM_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - need_des"]
    #[inline(always)]
    pub const fn lp_mem_aux_ctrl(self) -> LP_MEM_AUX_CTRL {
        unsafe { <LP_MEM_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - need_des"]
    #[inline(always)]
    pub const fn hp_rom_aux_ctrl(self) -> HP_ROM_AUX_CTRL {
        unsafe { <HP_ROM_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - need_des"]
    #[inline(always)]
    pub const fn lp_rom_aux_ctrl(self) -> LP_ROM_AUX_CTRL {
        unsafe { <LP_ROM_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - need_des"]
    #[inline(always)]
    pub const fn lp_cpu_dbg_pc(self) -> LP_CPU_DBG_PC {
        unsafe { <LP_CPU_DBG_PC>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - need_des"]
    #[inline(always)]
    pub const fn lp_cpu_exc_pc(self) -> LP_CPU_EXC_PC {
        unsafe { <LP_CPU_EXC_PC>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - need_des"]
    #[inline(always)]
    pub const fn idbus_addrhole_addr(self) -> IDBUS_ADDRHOLE_ADDR {
        unsafe { <IDBUS_ADDRHOLE_ADDR>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - need_des"]
    #[inline(always)]
    pub const fn idbus_addrhole_info(self) -> IDBUS_ADDRHOLE_INFO {
        unsafe { <IDBUS_ADDRHOLE_INFO>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - need_des"]
    #[inline(always)]
    pub const fn hp_por_rst_bypass_ctrl(self) -> HP_POR_RST_BYPASS_CTRL {
        unsafe { <HP_POR_RST_BYPASS_CTRL>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a4 - rng data register"]
    #[inline(always)]
    pub const fn rng_data(self) -> RNG_DATA {
        unsafe { <RNG_DATA>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1b0 - need_des"]
    #[inline(always)]
    pub const fn lp_core_ahb_timeout(self) -> LP_CORE_AHB_TIMEOUT {
        unsafe { <LP_CORE_AHB_TIMEOUT>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x1b4 - need_des"]
    #[inline(always)]
    pub const fn lp_core_ibus_timeout(self) -> LP_CORE_IBUS_TIMEOUT {
        unsafe { <LP_CORE_IBUS_TIMEOUT>::from_ptr(self.ptr.wrapping_add(436).cast()) }
    }
    #[doc = "0x1b8 - need_des"]
    #[inline(always)]
    pub const fn lp_core_dbus_timeout(self) -> LP_CORE_DBUS_TIMEOUT {
        unsafe { <LP_CORE_DBUS_TIMEOUT>::from_ptr(self.ptr.wrapping_add(440).cast()) }
    }
    #[doc = "0x1bc - need_des"]
    #[inline(always)]
    pub const fn lp_core_err_resp_dis(self) -> LP_CORE_ERR_RESP_DIS {
        unsafe { <LP_CORE_ERR_RESP_DIS>::from_ptr(self.ptr.wrapping_add(444).cast()) }
    }
    #[doc = "0x1c0 - rng cfg register"]
    #[inline(always)]
    pub const fn rng_cfg(self) -> RNG_CFG {
        unsafe { <RNG_CFG>::from_ptr(self.ptr.wrapping_add(448).cast()) }
    }
    #[doc = "0x1c4 - enable pad hold ctrl"]
    #[inline(always)]
    pub const fn pad_rtc_hold_ctrl0(self) -> PAD_RTC_HOLD_CTRL0 {
        unsafe { <PAD_RTC_HOLD_CTRL0>::from_ptr(self.ptr.wrapping_add(452).cast()) }
    }
    #[doc = "0x1c8 - enable pad hold ctrl"]
    #[inline(always)]
    pub const fn pad_rtc_hold_ctrl1(self) -> PAD_RTC_HOLD_CTRL1 {
        unsafe { <PAD_RTC_HOLD_CTRL1>::from_ptr(self.ptr.wrapping_add(456).cast()) }
    }
    #[doc = "0x1cc - enable pad hold ctrl"]
    #[inline(always)]
    pub const fn ded_pad_rtc_hold_ctrl(self) -> DED_PAD_RTC_HOLD_CTRL {
        unsafe { <DED_PAD_RTC_HOLD_CTRL>::from_ptr(self.ptr.wrapping_add(460).cast()) }
    }
    #[doc = "0x200 - pufmem / ldo flash power discharge control"]
    #[inline(always)]
    pub const fn discharge(self) -> DISCHARGE {
        unsafe { <DISCHARGE>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x204 - Usb otg2.0 PHY control register"]
    #[inline(always)]
    pub const fn hp_usb_otghs_phy_ctrl(self) -> HP_USB_OTGHS_PHY_CTRL {
        unsafe { <HP_USB_OTGHS_PHY_CTRL>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0x2025_0214`. Fields: [`R`](lp_sys_ver_date::R), [`W`](lp_sys_ver_date::W)."]
pub type LP_SYS_VER_DATE = crate::Reg<lp_sys_ver_date::LP_SYS_VER_DATE_SPEC>;
#[doc = "need_des"]
pub mod lp_sys_ver_date;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](clk_sel_ctrl::R), [`W`](clk_sel_ctrl::W)."]
pub type CLK_SEL_CTRL = crate::Reg<clk_sel_ctrl::CLK_SEL_CTRL_SPEC>;
#[doc = "need_des"]
pub mod clk_sel_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x1fff_c7f8`. Fields: [`R`](sys_ctrl::R), [`W`](sys_ctrl::W)."]
pub type SYS_CTRL = crate::Reg<sys_ctrl::SYS_CTRL_SPEC>;
#[doc = "need_des"]
pub mod sys_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x4001`. Fields: [`R`](lp_clk_ctrl::R), [`W`](lp_clk_ctrl::W)."]
pub type LP_CLK_CTRL = crate::Reg<lp_clk_ctrl::LP_CLK_CTRL_SPEC>;
#[doc = "need_des"]
pub mod lp_clk_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x03`. Fields: [`R`](lp_rst_ctrl::R), [`W`](lp_rst_ctrl::W)."]
pub type LP_RST_CTRL = crate::Reg<lp_rst_ctrl::LP_RST_CTRL_SPEC>;
#[doc = "need_des"]
pub mod lp_rst_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x5010_0000`. Fields: [`R`](lp_core_boot_addr::R), [`W`](lp_core_boot_addr::W)."]
pub type LP_CORE_BOOT_ADDR = crate::Reg<lp_core_boot_addr::LP_CORE_BOOT_ADDR_SPEC>;
#[doc = "need_des"]
pub mod lp_core_boot_addr;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](ext_wakeup1::R), [`W`](ext_wakeup1::W)."]
pub type EXT_WAKEUP1 = crate::Reg<ext_wakeup1::EXT_WAKEUP1_SPEC>;
#[doc = "need_des"]
pub mod ext_wakeup1;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](ext_wakeup1_status::R)."]
pub type EXT_WAKEUP1_STATUS = crate::Reg<ext_wakeup1_status::EXT_WAKEUP1_STATUS_SPEC>;
#[doc = "need_des"]
pub mod ext_wakeup1_status;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_tcm_pwr_ctrl::R), [`W`](lp_tcm_pwr_ctrl::W)."]
pub type LP_TCM_PWR_CTRL = crate::Reg<lp_tcm_pwr_ctrl::LP_TCM_PWR_CTRL_SPEC>;
#[doc = "need_des"]
pub mod lp_tcm_pwr_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](boot_addr_hp_lp::R), [`W`](boot_addr_hp_lp::W)."]
pub type BOOT_ADDR_HP_LP = crate::Reg<boot_addr_hp_lp::BOOT_ADDR_HP_LP_SPEC>;
#[doc = "need_des"]
pub mod boot_addr_hp_lp;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_store0::R), [`W`](lp_store0::W)."]
pub type LP_STORE0 = crate::Reg<lp_store0::LP_STORE0_SPEC>;
#[doc = "need_des"]
pub mod lp_store0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_store1::R), [`W`](lp_store1::W)."]
pub type LP_STORE1 = crate::Reg<lp_store1::LP_STORE1_SPEC>;
#[doc = "need_des"]
pub mod lp_store1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_store2::R), [`W`](lp_store2::W)."]
pub type LP_STORE2 = crate::Reg<lp_store2::LP_STORE2_SPEC>;
#[doc = "need_des"]
pub mod lp_store2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_store3::R), [`W`](lp_store3::W)."]
pub type LP_STORE3 = crate::Reg<lp_store3::LP_STORE3_SPEC>;
#[doc = "need_des"]
pub mod lp_store3;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_store4::R), [`W`](lp_store4::W)."]
pub type LP_STORE4 = crate::Reg<lp_store4::LP_STORE4_SPEC>;
#[doc = "need_des"]
pub mod lp_store4;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_store5::R), [`W`](lp_store5::W)."]
pub type LP_STORE5 = crate::Reg<lp_store5::LP_STORE5_SPEC>;
#[doc = "need_des"]
pub mod lp_store5;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_store6::R), [`W`](lp_store6::W)."]
pub type LP_STORE6 = crate::Reg<lp_store6::LP_STORE6_SPEC>;
#[doc = "need_des"]
pub mod lp_store6;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_store7::R), [`W`](lp_store7::W)."]
pub type LP_STORE7 = crate::Reg<lp_store7::LP_STORE7_SPEC>;
#[doc = "need_des"]
pub mod lp_store7;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_store8::R), [`W`](lp_store8::W)."]
pub type LP_STORE8 = crate::Reg<lp_store8::LP_STORE8_SPEC>;
#[doc = "need_des"]
pub mod lp_store8;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_store9::R), [`W`](lp_store9::W)."]
pub type LP_STORE9 = crate::Reg<lp_store9::LP_STORE9_SPEC>;
#[doc = "need_des"]
pub mod lp_store9;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_store10::R), [`W`](lp_store10::W)."]
pub type LP_STORE10 = crate::Reg<lp_store10::LP_STORE10_SPEC>;
#[doc = "need_des"]
pub mod lp_store10;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_store11::R), [`W`](lp_store11::W)."]
pub type LP_STORE11 = crate::Reg<lp_store11::LP_STORE11_SPEC>;
#[doc = "need_des"]
pub mod lp_store11;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_store12::R), [`W`](lp_store12::W)."]
pub type LP_STORE12 = crate::Reg<lp_store12::LP_STORE12_SPEC>;
#[doc = "need_des"]
pub mod lp_store12;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_store13::R), [`W`](lp_store13::W)."]
pub type LP_STORE13 = crate::Reg<lp_store13::LP_STORE13_SPEC>;
#[doc = "need_des"]
pub mod lp_store13;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_store14::R), [`W`](lp_store14::W)."]
pub type LP_STORE14 = crate::Reg<lp_store14::LP_STORE14_SPEC>;
#[doc = "need_des"]
pub mod lp_store14;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_store15::R), [`W`](lp_store15::W)."]
pub type LP_STORE15 = crate::Reg<lp_store15::LP_STORE15_SPEC>;
#[doc = "need_des"]
pub mod lp_store15;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_probea_ctrl::R), [`W`](lp_probea_ctrl::W)."]
pub type LP_PROBEA_CTRL = crate::Reg<lp_probea_ctrl::LP_PROBEA_CTRL_SPEC>;
#[doc = "need_des"]
pub mod lp_probea_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_probeb_ctrl::R), [`W`](lp_probeb_ctrl::W)."]
pub type LP_PROBEB_CTRL = crate::Reg<lp_probeb_ctrl::LP_PROBEB_CTRL_SPEC>;
#[doc = "need_des"]
pub mod lp_probeb_ctrl;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](lp_probe_out::R)."]
pub type LP_PROBE_OUT = crate::Reg<lp_probe_out::LP_PROBE_OUT_SPEC>;
#[doc = "need_des"]
pub mod lp_probe_out;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](f2s_apb_brg_cntl::R), [`W`](f2s_apb_brg_cntl::W)."]
pub type F2S_APB_BRG_CNTL = crate::Reg<f2s_apb_brg_cntl::F2S_APB_BRG_CNTL_SPEC>;
#[doc = "need_des"]
pub mod f2s_apb_brg_cntl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](usb_ctrl::R), [`W`](usb_ctrl::W)."]
pub type USB_CTRL = crate::Reg<usb_ctrl::USB_CTRL_SPEC>;
#[doc = "need_des"]
pub mod usb_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0xff`. Fields: [`R`](ana_xpd_pad_group::R), [`W`](ana_xpd_pad_group::W)."]
pub type ANA_XPD_PAD_GROUP = crate::Reg<ana_xpd_pad_group::ANA_XPD_PAD_GROUP_SPEC>;
#[doc = "need_des"]
pub mod ana_xpd_pad_group;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_tcm_ram_rdn_eco_cs::R), [`W`](lp_tcm_ram_rdn_eco_cs::W)."]
pub type LP_TCM_RAM_RDN_ECO_CS = crate::Reg<lp_tcm_ram_rdn_eco_cs::LP_TCM_RAM_RDN_ECO_CS_SPEC>;
#[doc = "need_des"]
pub mod lp_tcm_ram_rdn_eco_cs;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_tcm_ram_rdn_eco_low::R), [`W`](lp_tcm_ram_rdn_eco_low::W)."]
pub type LP_TCM_RAM_RDN_ECO_LOW = crate::Reg<lp_tcm_ram_rdn_eco_low::LP_TCM_RAM_RDN_ECO_LOW_SPEC>;
#[doc = "need_des"]
pub mod lp_tcm_ram_rdn_eco_low;
#[doc = "need_des\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](lp_tcm_ram_rdn_eco_high::R), [`W`](lp_tcm_ram_rdn_eco_high::W)."]
pub type LP_TCM_RAM_RDN_ECO_HIGH =
    crate::Reg<lp_tcm_ram_rdn_eco_high::LP_TCM_RAM_RDN_ECO_HIGH_SPEC>;
#[doc = "need_des"]
pub mod lp_tcm_ram_rdn_eco_high;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_tcm_rom_rdn_eco_cs::R), [`W`](lp_tcm_rom_rdn_eco_cs::W)."]
pub type LP_TCM_ROM_RDN_ECO_CS = crate::Reg<lp_tcm_rom_rdn_eco_cs::LP_TCM_ROM_RDN_ECO_CS_SPEC>;
#[doc = "need_des"]
pub mod lp_tcm_rom_rdn_eco_cs;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_tcm_rom_rdn_eco_low::R), [`W`](lp_tcm_rom_rdn_eco_low::W)."]
pub type LP_TCM_ROM_RDN_ECO_LOW = crate::Reg<lp_tcm_rom_rdn_eco_low::LP_TCM_ROM_RDN_ECO_LOW_SPEC>;
#[doc = "need_des"]
pub mod lp_tcm_rom_rdn_eco_low;
#[doc = "need_des\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](lp_tcm_rom_rdn_eco_high::R), [`W`](lp_tcm_rom_rdn_eco_high::W)."]
pub type LP_TCM_ROM_RDN_ECO_HIGH =
    crate::Reg<lp_tcm_rom_rdn_eco_high::LP_TCM_ROM_RDN_ECO_HIGH_SPEC>;
#[doc = "need_des"]
pub mod lp_tcm_rom_rdn_eco_high;
#[doc = "need_des\n\nRead-write, reset value `0x03`. Fields: [`R`](hp_root_clk_ctrl::R), [`W`](hp_root_clk_ctrl::W)."]
pub type HP_ROOT_CLK_CTRL = crate::Reg<hp_root_clk_ctrl::HP_ROOT_CLK_CTRL_SPEC>;
#[doc = "need_des"]
pub mod hp_root_clk_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_pmu_rdn_eco_low::R), [`W`](lp_pmu_rdn_eco_low::W)."]
pub type LP_PMU_RDN_ECO_LOW = crate::Reg<lp_pmu_rdn_eco_low::LP_PMU_RDN_ECO_LOW_SPEC>;
#[doc = "need_des"]
pub mod lp_pmu_rdn_eco_low;
#[doc = "need_des\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](lp_pmu_rdn_eco_high::R), [`W`](lp_pmu_rdn_eco_high::W)."]
pub type LP_PMU_RDN_ECO_HIGH = crate::Reg<lp_pmu_rdn_eco_high::LP_PMU_RDN_ECO_HIGH_SPEC>;
#[doc = "need_des"]
pub mod lp_pmu_rdn_eco_high;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad_comp0::R), [`W`](pad_comp0::W)."]
pub type PAD_COMP0 = crate::Reg<pad_comp0::PAD_COMP0_SPEC>;
#[doc = "need_des"]
pub mod pad_comp0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad_comp1::R), [`W`](pad_comp1::W)."]
pub type PAD_COMP1 = crate::Reg<pad_comp1::PAD_COMP1_SPEC>;
#[doc = "need_des"]
pub mod pad_comp1;
#[doc = "need_des\n\nRead-write, reset value `0x1906_414a`. Fields: [`R`](backup_dma_cfg0::R), [`W`](backup_dma_cfg0::W)."]
pub type BACKUP_DMA_CFG0 = crate::Reg<backup_dma_cfg0::BACKUP_DMA_CFG0_SPEC>;
#[doc = "need_des"]
pub mod backup_dma_cfg0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](backup_dma_cfg1::R), [`W`](backup_dma_cfg1::W)."]
pub type BACKUP_DMA_CFG1 = crate::Reg<backup_dma_cfg1::BACKUP_DMA_CFG1_SPEC>;
#[doc = "need_des"]
pub mod backup_dma_cfg1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](backup_dma_cfg2::R), [`W`](backup_dma_cfg2::W)."]
pub type BACKUP_DMA_CFG2 = crate::Reg<backup_dma_cfg2::BACKUP_DMA_CFG2_SPEC>;
#[doc = "need_des"]
pub mod backup_dma_cfg2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](boot_addr_hp_core1::R), [`W`](boot_addr_hp_core1::W)."]
pub type BOOT_ADDR_HP_CORE1 = crate::Reg<boot_addr_hp_core1::BOOT_ADDR_HP_CORE1_SPEC>;
#[doc = "need_des"]
pub mod boot_addr_hp_core1;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](lp_addrhole_addr::R)."]
pub type LP_ADDRHOLE_ADDR = crate::Reg<lp_addrhole_addr::LP_ADDRHOLE_ADDR_SPEC>;
#[doc = "need_des"]
pub mod lp_addrhole_addr;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](lp_addrhole_info::R)."]
pub type LP_ADDRHOLE_INFO = crate::Reg<lp_addrhole_info::LP_ADDRHOLE_INFO_SPEC>;
#[doc = "need_des"]
pub mod lp_addrhole_info;
#[doc = "raw interrupt register\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "raw interrupt register"]
pub mod int_raw;
#[doc = "masked interrupt register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "masked interrupt register"]
pub mod int_st;
#[doc = "masked interrupt register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "masked interrupt register"]
pub mod int_ena;
#[doc = "interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "interrupt clear register"]
pub mod int_clr;
#[doc = "need_des\n\nRead-write, reset value `0x2070`. Fields: [`R`](hp_mem_aux_ctrl::R), [`W`](hp_mem_aux_ctrl::W)."]
pub type HP_MEM_AUX_CTRL = crate::Reg<hp_mem_aux_ctrl::HP_MEM_AUX_CTRL_SPEC>;
#[doc = "need_des"]
pub mod hp_mem_aux_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x2070`. Fields: [`R`](lp_mem_aux_ctrl::R), [`W`](lp_mem_aux_ctrl::W)."]
pub type LP_MEM_AUX_CTRL = crate::Reg<lp_mem_aux_ctrl::LP_MEM_AUX_CTRL_SPEC>;
#[doc = "need_des"]
pub mod lp_mem_aux_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x70`. Fields: [`R`](hp_rom_aux_ctrl::R), [`W`](hp_rom_aux_ctrl::W)."]
pub type HP_ROM_AUX_CTRL = crate::Reg<hp_rom_aux_ctrl::HP_ROM_AUX_CTRL_SPEC>;
#[doc = "need_des"]
pub mod hp_rom_aux_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x70`. Fields: [`R`](lp_rom_aux_ctrl::R), [`W`](lp_rom_aux_ctrl::W)."]
pub type LP_ROM_AUX_CTRL = crate::Reg<lp_rom_aux_ctrl::LP_ROM_AUX_CTRL_SPEC>;
#[doc = "need_des"]
pub mod lp_rom_aux_ctrl;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](lp_cpu_dbg_pc::R)."]
pub type LP_CPU_DBG_PC = crate::Reg<lp_cpu_dbg_pc::LP_CPU_DBG_PC_SPEC>;
#[doc = "need_des"]
pub mod lp_cpu_dbg_pc;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](lp_cpu_exc_pc::R)."]
pub type LP_CPU_EXC_PC = crate::Reg<lp_cpu_exc_pc::LP_CPU_EXC_PC_SPEC>;
#[doc = "need_des"]
pub mod lp_cpu_exc_pc;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](idbus_addrhole_addr::R)."]
pub type IDBUS_ADDRHOLE_ADDR = crate::Reg<idbus_addrhole_addr::IDBUS_ADDRHOLE_ADDR_SPEC>;
#[doc = "need_des"]
pub mod idbus_addrhole_addr;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](idbus_addrhole_info::R)."]
pub type IDBUS_ADDRHOLE_INFO = crate::Reg<idbus_addrhole_info::IDBUS_ADDRHOLE_INFO_SPEC>;
#[doc = "need_des"]
pub mod idbus_addrhole_info;
#[doc = "need_des\n\nRead-write, reset value `0xff00_ff00`. Fields: [`R`](hp_por_rst_bypass_ctrl::R), [`W`](hp_por_rst_bypass_ctrl::W)."]
pub type HP_POR_RST_BYPASS_CTRL = crate::Reg<hp_por_rst_bypass_ctrl::HP_POR_RST_BYPASS_CTRL_SPEC>;
#[doc = "need_des"]
pub mod hp_por_rst_bypass_ctrl;
#[doc = "rng data register\n\nRead-only, reset value `0`. Fields: [`R`](rng_data::R)."]
pub type RNG_DATA = crate::Reg<rng_data::RNG_DATA_SPEC>;
#[doc = "rng data register"]
pub mod rng_data;
#[doc = "need_des\n\nRead-write, reset value `0x007f_ffff`. Fields: [`R`](lp_core_ahb_timeout::R), [`W`](lp_core_ahb_timeout::W)."]
pub type LP_CORE_AHB_TIMEOUT = crate::Reg<lp_core_ahb_timeout::LP_CORE_AHB_TIMEOUT_SPEC>;
#[doc = "need_des"]
pub mod lp_core_ahb_timeout;
#[doc = "need_des\n\nRead-write, reset value `0x0001_ffff`. Fields: [`R`](lp_core_ibus_timeout::R), [`W`](lp_core_ibus_timeout::W)."]
pub type LP_CORE_IBUS_TIMEOUT = crate::Reg<lp_core_ibus_timeout::LP_CORE_IBUS_TIMEOUT_SPEC>;
#[doc = "need_des"]
pub mod lp_core_ibus_timeout;
#[doc = "need_des\n\nRead-write, reset value `0x0001_ffff`. Fields: [`R`](lp_core_dbus_timeout::R), [`W`](lp_core_dbus_timeout::W)."]
pub type LP_CORE_DBUS_TIMEOUT = crate::Reg<lp_core_dbus_timeout::LP_CORE_DBUS_TIMEOUT_SPEC>;
#[doc = "need_des"]
pub mod lp_core_dbus_timeout;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_core_err_resp_dis::R), [`W`](lp_core_err_resp_dis::W)."]
pub type LP_CORE_ERR_RESP_DIS = crate::Reg<lp_core_err_resp_dis::LP_CORE_ERR_RESP_DIS_SPEC>;
#[doc = "need_des"]
pub mod lp_core_err_resp_dis;
#[doc = "rng cfg register\n\nRead-write, reset value `0x03`. Fields: [`R`](rng_cfg::R), [`W`](rng_cfg::W)."]
pub type RNG_CFG = crate::Reg<rng_cfg::RNG_CFG_SPEC>;
#[doc = "rng cfg register"]
pub mod rng_cfg;
#[doc = "enable pad hold ctrl\n\nRead-write, reset value `0`. Fields: [`R`](pad_rtc_hold_ctrl0::R), [`W`](pad_rtc_hold_ctrl0::W)."]
pub type PAD_RTC_HOLD_CTRL0 = crate::Reg<pad_rtc_hold_ctrl0::PAD_RTC_HOLD_CTRL0_SPEC>;
#[doc = "enable pad hold ctrl"]
pub mod pad_rtc_hold_ctrl0;
#[doc = "enable pad hold ctrl\n\nRead-write, reset value `0`. Fields: [`R`](pad_rtc_hold_ctrl1::R), [`W`](pad_rtc_hold_ctrl1::W)."]
pub type PAD_RTC_HOLD_CTRL1 = crate::Reg<pad_rtc_hold_ctrl1::PAD_RTC_HOLD_CTRL1_SPEC>;
#[doc = "enable pad hold ctrl"]
pub mod pad_rtc_hold_ctrl1;
#[doc = "enable pad hold ctrl\n\nRead-write, reset value `0`. Fields: [`R`](ded_pad_rtc_hold_ctrl::R), [`W`](ded_pad_rtc_hold_ctrl::W)."]
pub type DED_PAD_RTC_HOLD_CTRL = crate::Reg<ded_pad_rtc_hold_ctrl::DED_PAD_RTC_HOLD_CTRL_SPEC>;
#[doc = "enable pad hold ctrl"]
pub mod ded_pad_rtc_hold_ctrl;
#[doc = "pufmem / ldo flash power discharge control\n\nRead-write, reset value `0x04`. Fields: [`R`](discharge::R), [`W`](discharge::W)."]
pub type DISCHARGE = crate::Reg<discharge::DISCHARGE_SPEC>;
#[doc = "pufmem / ldo flash power discharge control"]
pub mod discharge;
#[doc = "Usb otg2.0 PHY control register\n\nRead-write, reset value `0x07`. Fields: [`R`](hp_usb_otghs_phy_ctrl::R), [`W`](hp_usb_otghs_phy_ctrl::W)."]
pub type HP_USB_OTGHS_PHY_CTRL = crate::Reg<hp_usb_otghs_phy_ctrl::HP_USB_OTGHS_PHY_CTRL_SPEC>;
#[doc = "Usb otg2.0 PHY control register"]
pub mod hp_usb_otghs_phy_ctrl;
