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
    pub const fn ver_date(self) -> VER_DATE {
        unsafe { <VER_DATE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn clk_sel_ctrl(self) -> CLK_SEL_CTRL {
        unsafe { <CLK_SEL_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn sys_ctrl(self) -> SYS_CTRL {
        unsafe { <SYS_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn lp_clk_ctrl(self) -> LP_CLK_CTRL {
        unsafe { <LP_CLK_CTRL>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn lp_core_boot_addr(self) -> LP_CORE_BOOT_ADDR {
        unsafe { <LP_CORE_BOOT_ADDR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn ext_wakeup1(self) -> EXT_WAKEUP1 {
        unsafe { <EXT_WAKEUP1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn ext_wakeup1_status(self) -> EXT_WAKEUP1_STATUS {
        unsafe { <EXT_WAKEUP1_STATUS>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn lp_tcm_pwr_ctrl(self) -> LP_TCM_PWR_CTRL {
        unsafe { <LP_TCM_PWR_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn boot_addr_hp_lp_reg(self) -> BOOT_ADDR_HP_LP_REG {
        unsafe { <BOOT_ADDR_HP_LP_REG>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c..0x6c - "]
    #[inline(always)]
    pub const fn lp_store(self, n: usize) -> LP_STORE {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <LP_STORE>::from_ptr(self.ptr.wrapping_add(44 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2c..0x6c - "]
    #[inline(always)]
    pub fn lp_store_iter(self) -> crate::ArrayIter<LP_STORE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(44), 4, 16) }
    }
    #[doc = "0x6c - "]
    #[inline(always)]
    pub const fn lp_probea_ctrl(self) -> LP_PROBEA_CTRL {
        unsafe { <LP_PROBEA_CTRL>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - "]
    #[inline(always)]
    pub const fn lp_probeb_ctrl(self) -> LP_PROBEB_CTRL {
        unsafe { <LP_PROBEB_CTRL>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - "]
    #[inline(always)]
    pub const fn lp_probe_out(self) -> LP_PROBE_OUT {
        unsafe { <LP_PROBE_OUT>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x9c - "]
    #[inline(always)]
    pub const fn f2s_apb_brg_cntl(self) -> F2S_APB_BRG_CNTL {
        unsafe { <F2S_APB_BRG_CNTL>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0x100 - "]
    #[inline(always)]
    pub const fn usb_ctrl(self) -> USB_CTRL {
        unsafe { <USB_CTRL>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x10c - "]
    #[inline(always)]
    pub const fn ana_xpd_pad_group(self) -> ANA_XPD_PAD_GROUP {
        unsafe { <ANA_XPD_PAD_GROUP>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - "]
    #[inline(always)]
    pub const fn lp_tcm_ram_rdn_eco_cs(self) -> LP_TCM_RAM_RDN_ECO_CS {
        unsafe { <LP_TCM_RAM_RDN_ECO_CS>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - "]
    #[inline(always)]
    pub const fn lp_tcm_ram_rdn_eco_low(self) -> LP_TCM_RAM_RDN_ECO_LOW {
        unsafe { <LP_TCM_RAM_RDN_ECO_LOW>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - "]
    #[inline(always)]
    pub const fn lp_tcm_ram_rdn_eco_high(self) -> LP_TCM_RAM_RDN_ECO_HIGH {
        unsafe { <LP_TCM_RAM_RDN_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - "]
    #[inline(always)]
    pub const fn lp_tcm_rom_rdn_eco_cs(self) -> LP_TCM_ROM_RDN_ECO_CS {
        unsafe { <LP_TCM_ROM_RDN_ECO_CS>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - "]
    #[inline(always)]
    pub const fn lp_tcm_rom_rdn_eco_low(self) -> LP_TCM_ROM_RDN_ECO_LOW {
        unsafe { <LP_TCM_ROM_RDN_ECO_LOW>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - "]
    #[inline(always)]
    pub const fn lp_tcm_rom_rdn_eco_high(self) -> LP_TCM_ROM_RDN_ECO_HIGH {
        unsafe { <LP_TCM_ROM_RDN_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x130 - "]
    #[inline(always)]
    pub const fn hp_root_clk_ctrl(self) -> HP_ROOT_CLK_CTRL {
        unsafe { <HP_ROOT_CLK_CTRL>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x138 - "]
    #[inline(always)]
    pub const fn lp_pmu_rdn_eco_low(self) -> LP_PMU_RDN_ECO_LOW {
        unsafe { <LP_PMU_RDN_ECO_LOW>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - "]
    #[inline(always)]
    pub const fn lp_pmu_rdn_eco_high(self) -> LP_PMU_RDN_ECO_HIGH {
        unsafe { <LP_PMU_RDN_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x154 - "]
    #[inline(always)]
    pub const fn backup_dma_cfg0(self) -> BACKUP_DMA_CFG0 {
        unsafe { <BACKUP_DMA_CFG0>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - "]
    #[inline(always)]
    pub const fn backup_dma_cfg1(self) -> BACKUP_DMA_CFG1 {
        unsafe { <BACKUP_DMA_CFG1>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - "]
    #[inline(always)]
    pub const fn backup_dma_cfg2(self) -> BACKUP_DMA_CFG2 {
        unsafe { <BACKUP_DMA_CFG2>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x164 - "]
    #[inline(always)]
    pub const fn boot_addr_hp_core1(self) -> BOOT_ADDR_HP_CORE1 {
        unsafe { <BOOT_ADDR_HP_CORE1>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x170 - "]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - "]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - "]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - "]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - "]
    #[inline(always)]
    pub const fn sprf_mem_aux_ctrl(self) -> SPRF_MEM_AUX_CTRL {
        unsafe { <SPRF_MEM_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x190 - "]
    #[inline(always)]
    pub const fn lp_cpu_dbg_pc(self) -> LP_CPU_DBG_PC {
        unsafe { <LP_CPU_DBG_PC>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - "]
    #[inline(always)]
    pub const fn lp_cpu_exc_pc(self) -> LP_CPU_EXC_PC {
        unsafe { <LP_CPU_EXC_PC>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x1a0 - "]
    #[inline(always)]
    pub const fn hp_por_rst_bypass_ctrl(self) -> HP_POR_RST_BYPASS_CTRL {
        unsafe { <HP_POR_RST_BYPASS_CTRL>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a4 - "]
    #[inline(always)]
    pub const fn rng_data(self) -> RNG_DATA {
        unsafe { <RNG_DATA>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1b4 - "]
    #[inline(always)]
    pub const fn lp_core_ibus_timeout_conf(self) -> LP_CORE_IBUS_TIMEOUT_CONF {
        unsafe { <LP_CORE_IBUS_TIMEOUT_CONF>::from_ptr(self.ptr.wrapping_add(436).cast()) }
    }
    #[doc = "0x1b8 - "]
    #[inline(always)]
    pub const fn lp_core_dbus_timeout_conf(self) -> LP_CORE_DBUS_TIMEOUT_CONF {
        unsafe { <LP_CORE_DBUS_TIMEOUT_CONF>::from_ptr(self.ptr.wrapping_add(440).cast()) }
    }
    #[doc = "0x1bc - "]
    #[inline(always)]
    pub const fn lp_core_err_resp_dis(self) -> LP_CORE_ERR_RESP_DIS {
        unsafe { <LP_CORE_ERR_RESP_DIS>::from_ptr(self.ptr.wrapping_add(444).cast()) }
    }
    #[doc = "0x1c0 - "]
    #[inline(always)]
    pub const fn rng_cfg(self) -> RNG_CFG {
        unsafe { <RNG_CFG>::from_ptr(self.ptr.wrapping_add(448).cast()) }
    }
    #[doc = "0x1c4 - "]
    #[inline(always)]
    pub const fn padctrl(self) -> PADCTRL {
        unsafe { <PADCTRL>::from_ptr(self.ptr.wrapping_add(452).cast()) }
    }
    #[doc = "0x1e8 - "]
    #[inline(always)]
    pub const fn sys_power_status(self) -> SYS_POWER_STATUS {
        unsafe { <SYS_POWER_STATUS>::from_ptr(self.ptr.wrapping_add(488).cast()) }
    }
    #[doc = "0x1ec - "]
    #[inline(always)]
    pub const fn ana_dcdc(self) -> ANA_DCDC {
        unsafe { <ANA_DCDC>::from_ptr(self.ptr.wrapping_add(492).cast()) }
    }
    #[doc = "0x1f0 - "]
    #[inline(always)]
    pub const fn por_cur_st(self) -> POR_CUR_ST {
        unsafe { <POR_CUR_ST>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f8 - "]
    #[inline(always)]
    pub const fn spram_mem_aux_ctrl(self) -> SPRAM_MEM_AUX_CTRL {
        unsafe { <SPRAM_MEM_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(504).cast()) }
    }
    #[doc = "0x1fc - "]
    #[inline(always)]
    pub const fn uart_mem_lp_ctrl(self) -> UART_MEM_LP_CTRL {
        unsafe { <UART_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
    #[doc = "0x200 - "]
    #[inline(always)]
    pub const fn huk_mem_lp_ctrl(self) -> HUK_MEM_LP_CTRL {
        unsafe { <HUK_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x204 - "]
    #[inline(always)]
    pub const fn efuse_mem_lp_ctrl(self) -> EFUSE_MEM_LP_CTRL {
        unsafe { <EFUSE_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
    #[doc = "0x208 - "]
    #[inline(always)]
    pub const fn lp_tcm_mem_lp_ctrl(self) -> LP_TCM_MEM_LP_CTRL {
        unsafe { <LP_TCM_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(520).cast()) }
    }
    #[doc = "0x218 - "]
    #[inline(always)]
    pub const fn modem_mem_clk_sel(self) -> MODEM_MEM_CLK_SEL {
        unsafe { <MODEM_MEM_CLK_SEL>::from_ptr(self.ptr.wrapping_add(536).cast()) }
    }
    #[doc = "0x21c - "]
    #[inline(always)]
    pub const fn lp_peri_timeout_conf(self) -> LP_PERI_TIMEOUT_CONF {
        unsafe { <LP_PERI_TIMEOUT_CONF>::from_ptr(self.ptr.wrapping_add(540).cast()) }
    }
    #[doc = "0x220 - "]
    #[inline(always)]
    pub const fn lp_peri_timeout_addr(self) -> LP_PERI_TIMEOUT_ADDR {
        unsafe { <LP_PERI_TIMEOUT_ADDR>::from_ptr(self.ptr.wrapping_add(544).cast()) }
    }
    #[doc = "0x224 - "]
    #[inline(always)]
    pub const fn lp_peri_timeout_uid(self) -> LP_PERI_TIMEOUT_UID {
        unsafe { <LP_PERI_TIMEOUT_UID>::from_ptr(self.ptr.wrapping_add(548).cast()) }
    }
    #[doc = "0x228 - "]
    #[inline(always)]
    pub const fn rtc_en_amux(self) -> RTC_EN_AMUX {
        unsafe { <RTC_EN_AMUX>::from_ptr(self.ptr.wrapping_add(552).cast()) }
    }
    #[doc = "0x22c - "]
    #[inline(always)]
    pub const fn rtc_en_dmux(self) -> RTC_EN_DMUX {
        unsafe { <RTC_EN_DMUX>::from_ptr(self.ptr.wrapping_add(556).cast()) }
    }
    #[doc = "0x230 - "]
    #[inline(always)]
    pub const fn digmux_pad_dsel(self) -> DIGMUX_PAD_DSEL {
        unsafe { <DIGMUX_PAD_DSEL>::from_ptr(self.ptr.wrapping_add(560).cast()) }
    }
    #[doc = "0x234 - "]
    #[inline(always)]
    pub const fn jtag_tdio_mux_sel(self) -> JTAG_TDIO_MUX_SEL {
        unsafe { <JTAG_TDIO_MUX_SEL>::from_ptr(self.ptr.wrapping_add(564).cast()) }
    }
    #[doc = "0x238 - "]
    #[inline(always)]
    pub const fn lp_core_dmactive_lpcore(self) -> LP_CORE_DMACTIVE_LPCORE {
        unsafe { <LP_CORE_DMACTIVE_LPCORE>::from_ptr(self.ptr.wrapping_add(568).cast()) }
    }
    #[doc = "0x23c - "]
    #[inline(always)]
    pub const fn touch_pad_rtc_en_amux(self) -> TOUCH_PAD_RTC_EN_AMUX {
        unsafe { <TOUCH_PAD_RTC_EN_AMUX>::from_ptr(self.ptr.wrapping_add(572).cast()) }
    }
    #[doc = "0x270 - "]
    #[inline(always)]
    pub const fn hp_gpio_o_hold_ctrl1(self) -> HP_GPIO_O_HOLD_CTRL1 {
        unsafe { <HP_GPIO_O_HOLD_CTRL1>::from_ptr(self.ptr.wrapping_add(624).cast()) }
    }
    #[doc = "0x274 - "]
    #[inline(always)]
    pub const fn hp_gpio_o_hold_ctrl0(self) -> HP_GPIO_O_HOLD_CTRL0 {
        unsafe { <HP_GPIO_O_HOLD_CTRL0>::from_ptr(self.ptr.wrapping_add(628).cast()) }
    }
}
#[doc = "Read-write, reset value `0x2025_0923`. Fields: [`R`](ver_date::R), [`W`](ver_date::W)."]
pub type VER_DATE = crate::Reg<ver_date::VER_DATE_SPEC>;
#[doc = ""]
pub mod ver_date;
#[doc = "Read-write, reset value `0`. Fields: [`R`](clk_sel_ctrl::R), [`W`](clk_sel_ctrl::W)."]
pub type CLK_SEL_CTRL = crate::Reg<clk_sel_ctrl::CLK_SEL_CTRL_SPEC>;
#[doc = ""]
pub mod clk_sel_ctrl;
#[doc = "Read-write, reset value `0x1fff_c7f8`. Fields: [`R`](sys_ctrl::R), [`W`](sys_ctrl::W)."]
pub type SYS_CTRL = crate::Reg<sys_ctrl::SYS_CTRL_SPEC>;
#[doc = ""]
pub mod sys_ctrl;
#[doc = "Read-write, reset value `0x4001`. Fields: [`R`](lp_clk_ctrl::R), [`W`](lp_clk_ctrl::W)."]
pub type LP_CLK_CTRL = crate::Reg<lp_clk_ctrl::LP_CLK_CTRL_SPEC>;
#[doc = ""]
pub mod lp_clk_ctrl;
#[doc = "Read-write, reset value `0x2e00_0000`. Fields: [`R`](lp_core_boot_addr::R), [`W`](lp_core_boot_addr::W)."]
pub type LP_CORE_BOOT_ADDR = crate::Reg<lp_core_boot_addr::LP_CORE_BOOT_ADDR_SPEC>;
#[doc = ""]
pub mod lp_core_boot_addr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ext_wakeup1::R), [`W`](ext_wakeup1::W)."]
pub type EXT_WAKEUP1 = crate::Reg<ext_wakeup1::EXT_WAKEUP1_SPEC>;
#[doc = ""]
pub mod ext_wakeup1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](ext_wakeup1_status::R)."]
pub type EXT_WAKEUP1_STATUS = crate::Reg<ext_wakeup1_status::EXT_WAKEUP1_STATUS_SPEC>;
#[doc = ""]
pub mod ext_wakeup1_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](lp_tcm_pwr_ctrl::R), [`W`](lp_tcm_pwr_ctrl::W)."]
pub type LP_TCM_PWR_CTRL = crate::Reg<lp_tcm_pwr_ctrl::LP_TCM_PWR_CTRL_SPEC>;
#[doc = ""]
pub mod lp_tcm_pwr_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](boot_addr_hp_lp_reg::R), [`W`](boot_addr_hp_lp_reg::W)."]
pub type BOOT_ADDR_HP_LP_REG = crate::Reg<boot_addr_hp_lp_reg::BOOT_ADDR_HP_LP_REG_SPEC>;
#[doc = ""]
pub mod boot_addr_hp_lp_reg;
#[doc = "Read-write, reset value `0`. Fields: [`R`](lp_store::R), [`W`](lp_store::W)."]
pub type LP_STORE = crate::Reg<lp_store::LP_STORE_SPEC>;
#[doc = ""]
pub mod lp_store;
#[doc = "Read-write, reset value `0`. Fields: [`R`](lp_probea_ctrl::R), [`W`](lp_probea_ctrl::W)."]
pub type LP_PROBEA_CTRL = crate::Reg<lp_probea_ctrl::LP_PROBEA_CTRL_SPEC>;
#[doc = ""]
pub mod lp_probea_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](lp_probeb_ctrl::R), [`W`](lp_probeb_ctrl::W)."]
pub type LP_PROBEB_CTRL = crate::Reg<lp_probeb_ctrl::LP_PROBEB_CTRL_SPEC>;
#[doc = ""]
pub mod lp_probeb_ctrl;
#[doc = "Read-only, reset value `0`. Fields: [`R`](lp_probe_out::R)."]
pub type LP_PROBE_OUT = crate::Reg<lp_probe_out::LP_PROBE_OUT_SPEC>;
#[doc = ""]
pub mod lp_probe_out;
#[doc = "Read-write, reset value `0`. Fields: [`R`](f2s_apb_brg_cntl::R), [`W`](f2s_apb_brg_cntl::W)."]
pub type F2S_APB_BRG_CNTL = crate::Reg<f2s_apb_brg_cntl::F2S_APB_BRG_CNTL_SPEC>;
#[doc = ""]
pub mod f2s_apb_brg_cntl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](usb_ctrl::R), [`W`](usb_ctrl::W)."]
pub type USB_CTRL = crate::Reg<usb_ctrl::USB_CTRL_SPEC>;
#[doc = ""]
pub mod usb_ctrl;
#[doc = "Read-write, reset value `0xff`. Fields: [`R`](ana_xpd_pad_group::R), [`W`](ana_xpd_pad_group::W)."]
pub type ANA_XPD_PAD_GROUP = crate::Reg<ana_xpd_pad_group::ANA_XPD_PAD_GROUP_SPEC>;
#[doc = ""]
pub mod ana_xpd_pad_group;
#[doc = "Read-write, reset value `0`. Fields: [`R`](lp_tcm_ram_rdn_eco_cs::R), [`W`](lp_tcm_ram_rdn_eco_cs::W)."]
pub type LP_TCM_RAM_RDN_ECO_CS = crate::Reg<lp_tcm_ram_rdn_eco_cs::LP_TCM_RAM_RDN_ECO_CS_SPEC>;
#[doc = ""]
pub mod lp_tcm_ram_rdn_eco_cs;
#[doc = "Read-write, reset value `0`. Fields: [`R`](lp_tcm_ram_rdn_eco_low::R), [`W`](lp_tcm_ram_rdn_eco_low::W)."]
pub type LP_TCM_RAM_RDN_ECO_LOW = crate::Reg<lp_tcm_ram_rdn_eco_low::LP_TCM_RAM_RDN_ECO_LOW_SPEC>;
#[doc = ""]
pub mod lp_tcm_ram_rdn_eco_low;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](lp_tcm_ram_rdn_eco_high::R), [`W`](lp_tcm_ram_rdn_eco_high::W)."]
pub type LP_TCM_RAM_RDN_ECO_HIGH =
    crate::Reg<lp_tcm_ram_rdn_eco_high::LP_TCM_RAM_RDN_ECO_HIGH_SPEC>;
#[doc = ""]
pub mod lp_tcm_ram_rdn_eco_high;
#[doc = "Read-write, reset value `0`. Fields: [`R`](lp_tcm_rom_rdn_eco_cs::R), [`W`](lp_tcm_rom_rdn_eco_cs::W)."]
pub type LP_TCM_ROM_RDN_ECO_CS = crate::Reg<lp_tcm_rom_rdn_eco_cs::LP_TCM_ROM_RDN_ECO_CS_SPEC>;
#[doc = ""]
pub mod lp_tcm_rom_rdn_eco_cs;
#[doc = "Read-write, reset value `0`. Fields: [`R`](lp_tcm_rom_rdn_eco_low::R), [`W`](lp_tcm_rom_rdn_eco_low::W)."]
pub type LP_TCM_ROM_RDN_ECO_LOW = crate::Reg<lp_tcm_rom_rdn_eco_low::LP_TCM_ROM_RDN_ECO_LOW_SPEC>;
#[doc = ""]
pub mod lp_tcm_rom_rdn_eco_low;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](lp_tcm_rom_rdn_eco_high::R), [`W`](lp_tcm_rom_rdn_eco_high::W)."]
pub type LP_TCM_ROM_RDN_ECO_HIGH =
    crate::Reg<lp_tcm_rom_rdn_eco_high::LP_TCM_ROM_RDN_ECO_HIGH_SPEC>;
#[doc = ""]
pub mod lp_tcm_rom_rdn_eco_high;
#[doc = "Read-write, reset value `0x03`. Fields: [`R`](hp_root_clk_ctrl::R), [`W`](hp_root_clk_ctrl::W)."]
pub type HP_ROOT_CLK_CTRL = crate::Reg<hp_root_clk_ctrl::HP_ROOT_CLK_CTRL_SPEC>;
#[doc = ""]
pub mod hp_root_clk_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](lp_pmu_rdn_eco_low::R), [`W`](lp_pmu_rdn_eco_low::W)."]
pub type LP_PMU_RDN_ECO_LOW = crate::Reg<lp_pmu_rdn_eco_low::LP_PMU_RDN_ECO_LOW_SPEC>;
#[doc = ""]
pub mod lp_pmu_rdn_eco_low;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](lp_pmu_rdn_eco_high::R), [`W`](lp_pmu_rdn_eco_high::W)."]
pub type LP_PMU_RDN_ECO_HIGH = crate::Reg<lp_pmu_rdn_eco_high::LP_PMU_RDN_ECO_HIGH_SPEC>;
#[doc = ""]
pub mod lp_pmu_rdn_eco_high;
#[doc = "Read-write, reset value `0x0006_414a`. Fields: [`R`](backup_dma_cfg0::R), [`W`](backup_dma_cfg0::W)."]
pub type BACKUP_DMA_CFG0 = crate::Reg<backup_dma_cfg0::BACKUP_DMA_CFG0_SPEC>;
#[doc = ""]
pub mod backup_dma_cfg0;
#[doc = "Read-write, reset value `0x0001_9064`. Fields: [`R`](backup_dma_cfg1::R), [`W`](backup_dma_cfg1::W)."]
pub type BACKUP_DMA_CFG1 = crate::Reg<backup_dma_cfg1::BACKUP_DMA_CFG1_SPEC>;
#[doc = ""]
pub mod backup_dma_cfg1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](backup_dma_cfg2::R), [`W`](backup_dma_cfg2::W)."]
pub type BACKUP_DMA_CFG2 = crate::Reg<backup_dma_cfg2::BACKUP_DMA_CFG2_SPEC>;
#[doc = ""]
pub mod backup_dma_cfg2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](boot_addr_hp_core1::R), [`W`](boot_addr_hp_core1::W)."]
pub type BOOT_ADDR_HP_CORE1 = crate::Reg<boot_addr_hp_core1::BOOT_ADDR_HP_CORE1_SPEC>;
#[doc = ""]
pub mod boot_addr_hp_core1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = ""]
pub mod int_raw;
#[doc = "Read-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = ""]
pub mod int_st;
#[doc = "Read-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = ""]
pub mod int_ena;
#[doc = "Write-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = ""]
pub mod int_clr;
#[doc = "Read-write, reset value `0x2070`. Fields: [`R`](sprf_mem_aux_ctrl::R), [`W`](sprf_mem_aux_ctrl::W)."]
pub type SPRF_MEM_AUX_CTRL = crate::Reg<sprf_mem_aux_ctrl::SPRF_MEM_AUX_CTRL_SPEC>;
#[doc = ""]
pub mod sprf_mem_aux_ctrl;
#[doc = "Read-only, reset value `0`. Fields: [`R`](lp_cpu_dbg_pc::R)."]
pub type LP_CPU_DBG_PC = crate::Reg<lp_cpu_dbg_pc::LP_CPU_DBG_PC_SPEC>;
#[doc = ""]
pub mod lp_cpu_dbg_pc;
#[doc = "Read-only, reset value `0`. Fields: [`R`](lp_cpu_exc_pc::R)."]
pub type LP_CPU_EXC_PC = crate::Reg<lp_cpu_exc_pc::LP_CPU_EXC_PC_SPEC>;
#[doc = ""]
pub mod lp_cpu_exc_pc;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](hp_por_rst_bypass_ctrl::R), [`W`](hp_por_rst_bypass_ctrl::W)."]
pub type HP_POR_RST_BYPASS_CTRL = crate::Reg<hp_por_rst_bypass_ctrl::HP_POR_RST_BYPASS_CTRL_SPEC>;
#[doc = ""]
pub mod hp_por_rst_bypass_ctrl;
#[doc = "Read-only, reset value `0`. Fields: [`R`](rng_data::R)."]
pub type RNG_DATA = crate::Reg<rng_data::RNG_DATA_SPEC>;
#[doc = ""]
pub mod rng_data;
#[doc = "Read-write, reset value `0x0001_ffff`. Fields: [`R`](lp_core_ibus_timeout_conf::R), [`W`](lp_core_ibus_timeout_conf::W)."]
pub type LP_CORE_IBUS_TIMEOUT_CONF =
    crate::Reg<lp_core_ibus_timeout_conf::LP_CORE_IBUS_TIMEOUT_CONF_SPEC>;
#[doc = ""]
pub mod lp_core_ibus_timeout_conf;
#[doc = "Read-write, reset value `0x0001_ffff`. Fields: [`R`](lp_core_dbus_timeout_conf::R), [`W`](lp_core_dbus_timeout_conf::W)."]
pub type LP_CORE_DBUS_TIMEOUT_CONF =
    crate::Reg<lp_core_dbus_timeout_conf::LP_CORE_DBUS_TIMEOUT_CONF_SPEC>;
#[doc = ""]
pub mod lp_core_dbus_timeout_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](lp_core_err_resp_dis::R), [`W`](lp_core_err_resp_dis::W)."]
pub type LP_CORE_ERR_RESP_DIS = crate::Reg<lp_core_err_resp_dis::LP_CORE_ERR_RESP_DIS_SPEC>;
#[doc = ""]
pub mod lp_core_err_resp_dis;
#[doc = "Read-write, reset value `0x03`. Fields: [`R`](rng_cfg::R), [`W`](rng_cfg::W)."]
pub type RNG_CFG = crate::Reg<rng_cfg::RNG_CFG_SPEC>;
#[doc = ""]
pub mod rng_cfg;
#[doc = "Read-write, reset value `0`. Fields: [`R`](padctrl::R), [`W`](padctrl::W)."]
pub type PADCTRL = crate::Reg<padctrl::PADCTRL_SPEC>;
#[doc = ""]
pub mod padctrl;
#[doc = "Read-only, reset value `0x1f`. Fields: [`R`](sys_power_status::R)."]
pub type SYS_POWER_STATUS = crate::Reg<sys_power_status::SYS_POWER_STATUS_SPEC>;
#[doc = ""]
pub mod sys_power_status;
#[doc = "Read-write, reset value `0x0800`. Fields: [`R`](ana_dcdc::R), [`W`](ana_dcdc::W)."]
pub type ANA_DCDC = crate::Reg<ana_dcdc::ANA_DCDC_SPEC>;
#[doc = ""]
pub mod ana_dcdc;
#[doc = "Read-only, reset value `0`. Fields: [`R`](por_cur_st::R)."]
pub type POR_CUR_ST = crate::Reg<por_cur_st::POR_CUR_ST_SPEC>;
#[doc = ""]
pub mod por_cur_st;
#[doc = "Read-write, reset value `0x2070`. Fields: [`R`](spram_mem_aux_ctrl::R), [`W`](spram_mem_aux_ctrl::W)."]
pub type SPRAM_MEM_AUX_CTRL = crate::Reg<spram_mem_aux_ctrl::SPRAM_MEM_AUX_CTRL_SPEC>;
#[doc = ""]
pub mod spram_mem_aux_ctrl;
#[doc = "Read-write, reset value `0x02`. Fields: [`R`](uart_mem_lp_ctrl::R), [`W`](uart_mem_lp_ctrl::W)."]
pub type UART_MEM_LP_CTRL = crate::Reg<uart_mem_lp_ctrl::UART_MEM_LP_CTRL_SPEC>;
#[doc = ""]
pub mod uart_mem_lp_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](huk_mem_lp_ctrl::R), [`W`](huk_mem_lp_ctrl::W)."]
pub type HUK_MEM_LP_CTRL = crate::Reg<huk_mem_lp_ctrl::HUK_MEM_LP_CTRL_SPEC>;
#[doc = ""]
pub mod huk_mem_lp_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](efuse_mem_lp_ctrl::R), [`W`](efuse_mem_lp_ctrl::W)."]
pub type EFUSE_MEM_LP_CTRL = crate::Reg<efuse_mem_lp_ctrl::EFUSE_MEM_LP_CTRL_SPEC>;
#[doc = ""]
pub mod efuse_mem_lp_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](lp_tcm_mem_lp_ctrl::R), [`W`](lp_tcm_mem_lp_ctrl::W)."]
pub type LP_TCM_MEM_LP_CTRL = crate::Reg<lp_tcm_mem_lp_ctrl::LP_TCM_MEM_LP_CTRL_SPEC>;
#[doc = ""]
pub mod lp_tcm_mem_lp_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](modem_mem_clk_sel::R), [`W`](modem_mem_clk_sel::W)."]
pub type MODEM_MEM_CLK_SEL = crate::Reg<modem_mem_clk_sel::MODEM_MEM_CLK_SEL_SPEC>;
#[doc = ""]
pub mod modem_mem_clk_sel;
#[doc = "Read-write, reset value `0x0002_ffff`. Fields: [`R`](lp_peri_timeout_conf::R), [`W`](lp_peri_timeout_conf::W)."]
pub type LP_PERI_TIMEOUT_CONF = crate::Reg<lp_peri_timeout_conf::LP_PERI_TIMEOUT_CONF_SPEC>;
#[doc = ""]
pub mod lp_peri_timeout_conf;
#[doc = "Read-only, reset value `0`. Fields: [`R`](lp_peri_timeout_addr::R)."]
pub type LP_PERI_TIMEOUT_ADDR = crate::Reg<lp_peri_timeout_addr::LP_PERI_TIMEOUT_ADDR_SPEC>;
#[doc = ""]
pub mod lp_peri_timeout_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](lp_peri_timeout_uid::R)."]
pub type LP_PERI_TIMEOUT_UID = crate::Reg<lp_peri_timeout_uid::LP_PERI_TIMEOUT_UID_SPEC>;
#[doc = ""]
pub mod lp_peri_timeout_uid;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rtc_en_amux::R), [`W`](rtc_en_amux::W)."]
pub type RTC_EN_AMUX = crate::Reg<rtc_en_amux::RTC_EN_AMUX_SPEC>;
#[doc = ""]
pub mod rtc_en_amux;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rtc_en_dmux::R), [`W`](rtc_en_dmux::W)."]
pub type RTC_EN_DMUX = crate::Reg<rtc_en_dmux::RTC_EN_DMUX_SPEC>;
#[doc = ""]
pub mod rtc_en_dmux;
#[doc = "Read-write, reset value `0`. Fields: [`R`](digmux_pad_dsel::R), [`W`](digmux_pad_dsel::W)."]
pub type DIGMUX_PAD_DSEL = crate::Reg<digmux_pad_dsel::DIGMUX_PAD_DSEL_SPEC>;
#[doc = ""]
pub mod digmux_pad_dsel;
#[doc = "Read-write, reset value `0`. Fields: [`R`](jtag_tdio_mux_sel::R), [`W`](jtag_tdio_mux_sel::W)."]
pub type JTAG_TDIO_MUX_SEL = crate::Reg<jtag_tdio_mux_sel::JTAG_TDIO_MUX_SEL_SPEC>;
#[doc = ""]
pub mod jtag_tdio_mux_sel;
#[doc = "Read-only, reset value `0`. Fields: [`R`](lp_core_dmactive_lpcore::R)."]
pub type LP_CORE_DMACTIVE_LPCORE =
    crate::Reg<lp_core_dmactive_lpcore::LP_CORE_DMACTIVE_LPCORE_SPEC>;
#[doc = ""]
pub mod lp_core_dmactive_lpcore;
#[doc = "Read-write, reset value `0`. Fields: [`R`](touch_pad_rtc_en_amux::R), [`W`](touch_pad_rtc_en_amux::W)."]
pub type TOUCH_PAD_RTC_EN_AMUX = crate::Reg<touch_pad_rtc_en_amux::TOUCH_PAD_RTC_EN_AMUX_SPEC>;
#[doc = ""]
pub mod touch_pad_rtc_en_amux;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hp_gpio_o_hold_ctrl1::R), [`W`](hp_gpio_o_hold_ctrl1::W)."]
pub type HP_GPIO_O_HOLD_CTRL1 = crate::Reg<hp_gpio_o_hold_ctrl1::HP_GPIO_O_HOLD_CTRL1_SPEC>;
#[doc = ""]
pub mod hp_gpio_o_hold_ctrl1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hp_gpio_o_hold_ctrl0::R), [`W`](hp_gpio_o_hold_ctrl0::W)."]
pub type HP_GPIO_O_HOLD_CTRL0 = crate::Reg<hp_gpio_o_hold_ctrl0::HP_GPIO_O_HOLD_CTRL0_SPEC>;
#[doc = ""]
pub mod hp_gpio_o_hold_ctrl0;
