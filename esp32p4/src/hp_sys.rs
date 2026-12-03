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
    #[doc = "0x00 - NA"]
    #[inline(always)]
    pub const fn ver_date(self) -> VER_DATE {
        unsafe { <VER_DATE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - NA"]
    #[inline(always)]
    pub const fn clk_en(self) -> CLK_EN {
        unsafe { <CLK_EN>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x10..0x20 - NA"]
    #[inline(always)]
    pub const fn cpu_intr_from_cpu(self, n: usize) -> CPU_INTR_FROM_CPU {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CPU_INTR_FROM_CPU>::from_ptr(self.ptr.wrapping_add(16 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x10..0x20 - NA"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_iter(self) -> crate::ArrayIter<CPU_INTR_FROM_CPU> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(16), 4, 4) }
    }
    #[doc = "0x20 - NA"]
    #[inline(always)]
    pub const fn cache_clk_config(self) -> CACHE_CLK_CONFIG {
        unsafe { <CACHE_CLK_CONFIG>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - NA"]
    #[inline(always)]
    pub const fn cache_reset_config(self) -> CACHE_RESET_CONFIG {
        unsafe { <CACHE_RESET_CONFIG>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x2c - NA"]
    #[inline(always)]
    pub const fn dma_addr_ctrl(self) -> DMA_ADDR_CTRL {
        unsafe { <DMA_ADDR_CTRL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x34 - NA"]
    #[inline(always)]
    pub const fn tcm_ram_wrr_config(self) -> TCM_RAM_WRR_CONFIG {
        unsafe { <TCM_RAM_WRR_CONFIG>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - NA"]
    #[inline(always)]
    pub const fn tcm_sw_parity_bwe_mask(self) -> TCM_SW_PARITY_BWE_MASK {
        unsafe { <TCM_SW_PARITY_BWE_MASK>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - NA"]
    #[inline(always)]
    pub const fn tcm_ram_pwr_ctrl0(self) -> TCM_RAM_PWR_CTRL0 {
        unsafe { <TCM_RAM_PWR_CTRL0>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - NA"]
    #[inline(always)]
    pub const fn l2_rom_pwr_ctrl0(self) -> L2_ROM_PWR_CTRL0 {
        unsafe { <L2_ROM_PWR_CTRL0>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x50 - NA"]
    #[inline(always)]
    pub const fn probea_ctrl(self) -> PROBEA_CTRL {
        unsafe { <PROBEA_CTRL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - NA"]
    #[inline(always)]
    pub const fn probeb_ctrl(self) -> PROBEB_CTRL {
        unsafe { <PROBEB_CTRL>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x5c - NA"]
    #[inline(always)]
    pub const fn probe_out(self) -> PROBE_OUT {
        unsafe { <PROBE_OUT>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - NA"]
    #[inline(always)]
    pub const fn l2_mem_ram_pwr_ctrl0(self) -> L2_MEM_RAM_PWR_CTRL0 {
        unsafe { <L2_MEM_RAM_PWR_CTRL0>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - NA"]
    #[inline(always)]
    pub const fn cpu_corestalled_st(self) -> CPU_CORESTALLED_ST {
        unsafe { <CPU_CORESTALLED_ST>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x70 - NA"]
    #[inline(always)]
    pub const fn crypto_ctrl(self) -> CRYPTO_CTRL {
        unsafe { <CRYPTO_CTRL>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - NA"]
    #[inline(always)]
    pub const fn gpio_o_hold_ctrl0(self) -> GPIO_O_HOLD_CTRL0 {
        unsafe { <GPIO_O_HOLD_CTRL0>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - NA"]
    #[inline(always)]
    pub const fn gpio_o_hold_ctrl1(self) -> GPIO_O_HOLD_CTRL1 {
        unsafe { <GPIO_O_HOLD_CTRL1>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - NA"]
    #[inline(always)]
    pub const fn rdn_eco_cs(self) -> RDN_ECO_CS {
        unsafe { <RDN_ECO_CS>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - NA"]
    #[inline(always)]
    pub const fn cache_apb_postw_en(self) -> CACHE_APB_POSTW_EN {
        unsafe { <CACHE_APB_POSTW_EN>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - NA"]
    #[inline(always)]
    pub const fn l2_mem_subsize(self) -> L2_MEM_SUBSIZE {
        unsafe { <L2_MEM_SUBSIZE>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x9c - NA"]
    #[inline(always)]
    pub const fn l2_mem_int_raw(self) -> L2_MEM_INT_RAW {
        unsafe { <L2_MEM_INT_RAW>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - NA"]
    #[inline(always)]
    pub const fn l2_mem_int_st(self) -> L2_MEM_INT_ST {
        unsafe { <L2_MEM_INT_ST>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - NA"]
    #[inline(always)]
    pub const fn l2_mem_int_ena(self) -> L2_MEM_INT_ENA {
        unsafe { <L2_MEM_INT_ENA>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - NA"]
    #[inline(always)]
    pub const fn l2_mem_int_clr(self) -> L2_MEM_INT_CLR {
        unsafe { <L2_MEM_INT_CLR>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - NA"]
    #[inline(always)]
    pub const fn l2_mem_l2_ram_ecc(self) -> L2_MEM_L2_RAM_ECC {
        unsafe { <L2_MEM_L2_RAM_ECC>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - NA"]
    #[inline(always)]
    pub const fn l2_mem_int_record0(self) -> L2_MEM_INT_RECORD0 {
        unsafe { <L2_MEM_INT_RECORD0>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - NA"]
    #[inline(always)]
    pub const fn l2_mem_int_record1(self) -> L2_MEM_INT_RECORD1 {
        unsafe { <L2_MEM_INT_RECORD1>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xc4 - NA"]
    #[inline(always)]
    pub const fn l2_mem_l2_cache_ecc(self) -> L2_MEM_L2_CACHE_ECC {
        unsafe { <L2_MEM_L2_CACHE_ECC>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - NA"]
    #[inline(always)]
    pub const fn l1cache_bus0_id(self) -> L1CACHE_BUS0_ID {
        unsafe { <L1CACHE_BUS0_ID>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - NA"]
    #[inline(always)]
    pub const fn l1cache_bus1_id(self) -> L1CACHE_BUS1_ID {
        unsafe { <L1CACHE_BUS1_ID>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd8 - NA"]
    #[inline(always)]
    pub const fn l2_mem_rdn_eco_cs(self) -> L2_MEM_RDN_ECO_CS {
        unsafe { <L2_MEM_RDN_ECO_CS>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - NA"]
    #[inline(always)]
    pub const fn l2_mem_rdn_eco_low(self) -> L2_MEM_RDN_ECO_LOW {
        unsafe { <L2_MEM_RDN_ECO_LOW>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - NA"]
    #[inline(always)]
    pub const fn l2_mem_rdn_eco_high(self) -> L2_MEM_RDN_ECO_HIGH {
        unsafe { <L2_MEM_RDN_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - NA"]
    #[inline(always)]
    pub const fn tcm_rdn_eco_cs(self) -> TCM_RDN_ECO_CS {
        unsafe { <TCM_RDN_ECO_CS>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - NA"]
    #[inline(always)]
    pub const fn tcm_rdn_eco_low(self) -> TCM_RDN_ECO_LOW {
        unsafe { <TCM_RDN_ECO_LOW>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - NA"]
    #[inline(always)]
    pub const fn tcm_rdn_eco_high(self) -> TCM_RDN_ECO_HIGH {
        unsafe { <TCM_RDN_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - NA"]
    #[inline(always)]
    pub const fn gpio_ded_hold_ctrl(self) -> GPIO_DED_HOLD_CTRL {
        unsafe { <GPIO_DED_HOLD_CTRL>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - NA"]
    #[inline(always)]
    pub const fn l2_mem_sw_ecc_bwe_mask(self) -> L2_MEM_SW_ECC_BWE_MASK {
        unsafe { <L2_MEM_SW_ECC_BWE_MASK>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - NA"]
    #[inline(always)]
    pub const fn usb20otg_mem_ctrl(self) -> USB20OTG_MEM_CTRL {
        unsafe { <USB20OTG_MEM_CTRL>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - need_des"]
    #[inline(always)]
    pub const fn tcm_int_raw(self) -> TCM_INT_RAW {
        unsafe { <TCM_INT_RAW>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - need_des"]
    #[inline(always)]
    pub const fn tcm_int_st(self) -> TCM_INT_ST {
        unsafe { <TCM_INT_ST>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - need_des"]
    #[inline(always)]
    pub const fn tcm_int_ena(self) -> TCM_INT_ENA {
        unsafe { <TCM_INT_ENA>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - need_des"]
    #[inline(always)]
    pub const fn tcm_int_clr(self) -> TCM_INT_CLR {
        unsafe { <TCM_INT_CLR>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - need_des"]
    #[inline(always)]
    pub const fn tcm_parity_int_record(self) -> TCM_PARITY_INT_RECORD {
        unsafe { <TCM_PARITY_INT_RECORD>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - NA"]
    #[inline(always)]
    pub const fn l1_cache_pwr_ctrl(self) -> L1_CACHE_PWR_CTRL {
        unsafe { <L1_CACHE_PWR_CTRL>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - NA"]
    #[inline(always)]
    pub const fn l2_cache_pwr_ctrl(self) -> L2_CACHE_PWR_CTRL {
        unsafe { <L2_CACHE_PWR_CTRL>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - CPU_WAITI configuration register"]
    #[inline(always)]
    pub const fn cpu_waiti_conf(self) -> CPU_WAITI_CONF {
        unsafe { <CPU_WAITI_CONF>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - Core Debug runstall configure register"]
    #[inline(always)]
    pub const fn core_debug_runstall_conf(self) -> CORE_DEBUG_RUNSTALL_CONF {
        unsafe { <CORE_DEBUG_RUNSTALL_CONF>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - need_des"]
    #[inline(always)]
    pub const fn core_ahb_timeout(self) -> CORE_AHB_TIMEOUT {
        unsafe { <CORE_AHB_TIMEOUT>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - need_des"]
    #[inline(always)]
    pub const fn core_ibus_timeout(self) -> CORE_IBUS_TIMEOUT {
        unsafe { <CORE_IBUS_TIMEOUT>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - need_des"]
    #[inline(always)]
    pub const fn core_dbus_timeout(self) -> CORE_DBUS_TIMEOUT {
        unsafe { <CORE_DBUS_TIMEOUT>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x138 - need_des"]
    #[inline(always)]
    pub const fn icm_cpu_h2x_cfg(self) -> ICM_CPU_H2X_CFG {
        unsafe { <ICM_CPU_H2X_CFG>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - NA"]
    #[inline(always)]
    pub const fn peri1_apb_postw_en(self) -> PERI1_APB_POSTW_EN {
        unsafe { <PERI1_APB_POSTW_EN>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - Bitscrambler Peri Sel"]
    #[inline(always)]
    pub const fn bitscrambler_peri_sel(self) -> BITSCRAMBLER_PERI_SEL {
        unsafe { <BITSCRAMBLER_PERI_SEL>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - N/A"]
    #[inline(always)]
    pub const fn apb_sync_postw_en(self) -> APB_SYNC_POSTW_EN {
        unsafe { <APB_SYNC_POSTW_EN>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - N/A"]
    #[inline(always)]
    pub const fn gdma_ctrl(self) -> GDMA_CTRL {
        unsafe { <GDMA_CTRL>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - N/A"]
    #[inline(always)]
    pub const fn gmac_ctrl0(self) -> GMAC_CTRL0 {
        unsafe { <GMAC_CTRL0>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - N/A"]
    #[inline(always)]
    pub const fn gmac_ctrl1(self) -> GMAC_CTRL1 {
        unsafe { <GMAC_CTRL1>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - N/A"]
    #[inline(always)]
    pub const fn gmac_ctrl2(self) -> GMAC_CTRL2 {
        unsafe { <GMAC_CTRL2>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - N/A"]
    #[inline(always)]
    pub const fn vpu_ctrl(self) -> VPU_CTRL {
        unsafe { <VPU_CTRL>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - N/A"]
    #[inline(always)]
    pub const fn usbotg20_ctrl(self) -> USBOTG20_CTRL {
        unsafe { <USBOTG20_CTRL>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - need_des"]
    #[inline(always)]
    pub const fn tcm_err_resp_ctrl(self) -> TCM_ERR_RESP_CTRL {
        unsafe { <TCM_ERR_RESP_CTRL>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - NA"]
    #[inline(always)]
    pub const fn l2_mem_refresh(self) -> L2_MEM_REFRESH {
        unsafe { <L2_MEM_REFRESH>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - NA"]
    #[inline(always)]
    pub const fn tcm_init(self) -> TCM_INIT {
        unsafe { <TCM_INIT>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - need_des"]
    #[inline(always)]
    pub const fn tcm_parity_check_ctrl(self) -> TCM_PARITY_CHECK_CTRL {
        unsafe { <TCM_PARITY_CHECK_CTRL>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - need_des"]
    #[inline(always)]
    pub const fn design_for_verification0(self) -> DESIGN_FOR_VERIFICATION0 {
        unsafe { <DESIGN_FOR_VERIFICATION0>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - need_des"]
    #[inline(always)]
    pub const fn design_for_verification1(self) -> DESIGN_FOR_VERIFICATION1 {
        unsafe { <DESIGN_FOR_VERIFICATION1>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x180 - need_des"]
    #[inline(always)]
    pub const fn psram_flash_addr_interchange(self) -> PSRAM_FLASH_ADDR_INTERCHANGE {
        unsafe { <PSRAM_FLASH_ADDR_INTERCHANGE>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x188 - NA"]
    #[inline(always)]
    pub const fn ahb2axi_bresp_err_int_raw(self) -> AHB2AXI_BRESP_ERR_INT_RAW {
        unsafe { <AHB2AXI_BRESP_ERR_INT_RAW>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - need_des"]
    #[inline(always)]
    pub const fn ahb2axi_bresp_err_int_st(self) -> AHB2AXI_BRESP_ERR_INT_ST {
        unsafe { <AHB2AXI_BRESP_ERR_INT_ST>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - need_des"]
    #[inline(always)]
    pub const fn ahb2axi_bresp_err_int_ena(self) -> AHB2AXI_BRESP_ERR_INT_ENA {
        unsafe { <AHB2AXI_BRESP_ERR_INT_ENA>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - need_des"]
    #[inline(always)]
    pub const fn ahb2axi_bresp_err_int_clr(self) -> AHB2AXI_BRESP_ERR_INT_CLR {
        unsafe { <AHB2AXI_BRESP_ERR_INT_CLR>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - need_des"]
    #[inline(always)]
    pub const fn l2_mem_err_resp_ctrl(self) -> L2_MEM_ERR_RESP_CTRL {
        unsafe { <L2_MEM_ERR_RESP_CTRL>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - need_des"]
    #[inline(always)]
    pub const fn l2_mem_ahb_buffer_ctrl(self) -> L2_MEM_AHB_BUFFER_CTRL {
        unsafe { <L2_MEM_AHB_BUFFER_CTRL>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - need_des"]
    #[inline(always)]
    pub const fn core_dmactive_lpcore(self) -> CORE_DMACTIVE_LPCORE {
        unsafe { <CORE_DMACTIVE_LPCORE>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a4 - need_des"]
    #[inline(always)]
    pub const fn core_err_resp_dis(self) -> CORE_ERR_RESP_DIS {
        unsafe { <CORE_ERR_RESP_DIS>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1a8 - Hp core bus timeout interrupt raw register"]
    #[inline(always)]
    pub const fn core_timeout_int_raw(self) -> CORE_TIMEOUT_INT_RAW {
        unsafe { <CORE_TIMEOUT_INT_RAW>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - masked interrupt register"]
    #[inline(always)]
    pub const fn core_timeout_int_st(self) -> CORE_TIMEOUT_INT_ST {
        unsafe { <CORE_TIMEOUT_INT_ST>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x1b0 - masked interrupt register"]
    #[inline(always)]
    pub const fn core_timeout_int_ena(self) -> CORE_TIMEOUT_INT_ENA {
        unsafe { <CORE_TIMEOUT_INT_ENA>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x1b4 - interrupt clear register"]
    #[inline(always)]
    pub const fn core_timeout_int_clr(self) -> CORE_TIMEOUT_INT_CLR {
        unsafe { <CORE_TIMEOUT_INT_CLR>::from_ptr(self.ptr.wrapping_add(436).cast()) }
    }
    #[doc = "0x1c0 - NA"]
    #[inline(always)]
    pub const fn gpio_o_hys_ctrl0(self) -> GPIO_O_HYS_CTRL0 {
        unsafe { <GPIO_O_HYS_CTRL0>::from_ptr(self.ptr.wrapping_add(448).cast()) }
    }
    #[doc = "0x1c4 - NA"]
    #[inline(always)]
    pub const fn gpio_o_hys_ctrl1(self) -> GPIO_O_HYS_CTRL1 {
        unsafe { <GPIO_O_HYS_CTRL1>::from_ptr(self.ptr.wrapping_add(452).cast()) }
    }
    #[doc = "0x1d0 - rsa pd ctrl register"]
    #[inline(always)]
    pub const fn rsa_pd_ctrl(self) -> RSA_PD_CTRL {
        unsafe { <RSA_PD_CTRL>::from_ptr(self.ptr.wrapping_add(464).cast()) }
    }
    #[doc = "0x1d4 - ecc pd ctrl register"]
    #[inline(always)]
    pub const fn ecc_pd_ctrl(self) -> ECC_PD_CTRL {
        unsafe { <ECC_PD_CTRL>::from_ptr(self.ptr.wrapping_add(468).cast()) }
    }
    #[doc = "0x1d8 - rng cfg register"]
    #[inline(always)]
    pub const fn rng_cfg(self) -> RNG_CFG {
        unsafe { <RNG_CFG>::from_ptr(self.ptr.wrapping_add(472).cast()) }
    }
    #[doc = "0x1dc - ecc pd ctrl register"]
    #[inline(always)]
    pub const fn uart_pd_ctrl(self) -> UART_PD_CTRL {
        unsafe { <UART_PD_CTRL>::from_ptr(self.ptr.wrapping_add(476).cast()) }
    }
    #[doc = "0x1e0 - hp peri mem clk force on regpster"]
    #[inline(always)]
    pub const fn peri_mem_clk_force_on(self) -> PERI_MEM_CLK_FORCE_ON {
        unsafe { <PERI_MEM_CLK_FORCE_ON>::from_ptr(self.ptr.wrapping_add(480).cast()) }
    }
    #[doc = "0x1e8 - Usb otg2.0 PHY status register"]
    #[inline(always)]
    pub const fn usb_otghs_phy_st(self) -> USB_OTGHS_PHY_ST {
        unsafe { <USB_OTGHS_PHY_ST>::from_ptr(self.ptr.wrapping_add(488).cast()) }
    }
    #[doc = "0x1ec - cpu wakeup event ctrl register"]
    #[inline(always)]
    pub const fn cpu_wakeup_event(self) -> CPU_WAKEUP_EVENT {
        unsafe { <CPU_WAKEUP_EVENT>::from_ptr(self.ptr.wrapping_add(492).cast()) }
    }
    #[doc = "0x1f0 - HpP2LP Interrupt Enable Register Group0"]
    #[inline(always)]
    pub const fn hp2lp_intr_group0_en(self) -> HP2LP_INTR_GROUP0_EN {
        unsafe { <HP2LP_INTR_GROUP0_EN>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f4 - HpP2LP Interrupt Enable Register Group1"]
    #[inline(always)]
    pub const fn hp2lp_intr_group1_en(self) -> HP2LP_INTR_GROUP1_EN {
        unsafe { <HP2LP_INTR_GROUP1_EN>::from_ptr(self.ptr.wrapping_add(500).cast()) }
    }
    #[doc = "0x1f8 - HpP2LP Interrupt Enable Register Group2"]
    #[inline(always)]
    pub const fn hp2lp_intr_group2_en(self) -> HP2LP_INTR_GROUP2_EN {
        unsafe { <HP2LP_INTR_GROUP2_EN>::from_ptr(self.ptr.wrapping_add(504).cast()) }
    }
    #[doc = "0x1fc - HpP2LP Interrupt Enable Register Group3"]
    #[inline(always)]
    pub const fn hp2lp_intr_group3_en(self) -> HP2LP_INTR_GROUP3_EN {
        unsafe { <HP2LP_INTR_GROUP3_EN>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
    #[doc = "0x200 - HpP2LP Interrupt Status Register Group0"]
    #[inline(always)]
    pub const fn hp2lp_intr_group0_st(self) -> HP2LP_INTR_GROUP0_ST {
        unsafe { <HP2LP_INTR_GROUP0_ST>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x204 - HpP2LP Interrupt Enable Register Group1"]
    #[inline(always)]
    pub const fn hp2lp_intr_group1_st(self) -> HP2LP_INTR_GROUP1_ST {
        unsafe { <HP2LP_INTR_GROUP1_ST>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
    #[doc = "0x208 - HpP2LP Interrupt Enable Register Group2"]
    #[inline(always)]
    pub const fn hp2lp_intr_group2_st(self) -> HP2LP_INTR_GROUP2_ST {
        unsafe { <HP2LP_INTR_GROUP2_ST>::from_ptr(self.ptr.wrapping_add(520).cast()) }
    }
    #[doc = "0x20c - HpP2LP Interrupt Enable Register Group3"]
    #[inline(always)]
    pub const fn hp2lp_intr_group3_st(self) -> HP2LP_INTR_GROUP3_ST {
        unsafe { <HP2LP_INTR_GROUP3_ST>::from_ptr(self.ptr.wrapping_add(524).cast()) }
    }
    #[doc = "0x210 - HpP2LP Wakeup Enable Register Group0"]
    #[inline(always)]
    pub const fn hp2lp_wakeup_group0_en(self) -> HP2LP_WAKEUP_GROUP0_EN {
        unsafe { <HP2LP_WAKEUP_GROUP0_EN>::from_ptr(self.ptr.wrapping_add(528).cast()) }
    }
    #[doc = "0x214 - HpP2LP Wakeup Enable Register Group1"]
    #[inline(always)]
    pub const fn hp2lp_wakeup_group1_en(self) -> HP2LP_WAKEUP_GROUP1_EN {
        unsafe { <HP2LP_WAKEUP_GROUP1_EN>::from_ptr(self.ptr.wrapping_add(532).cast()) }
    }
    #[doc = "0x218 - HpP2LP Wakeup Enable Register Group2"]
    #[inline(always)]
    pub const fn hp2lp_wakeup_group2_en(self) -> HP2LP_WAKEUP_GROUP2_EN {
        unsafe { <HP2LP_WAKEUP_GROUP2_EN>::from_ptr(self.ptr.wrapping_add(536).cast()) }
    }
    #[doc = "0x21c - HpP2LP Wakeup Enable Register Group3"]
    #[inline(always)]
    pub const fn hp2lp_wakeup_group3_en(self) -> HP2LP_WAKEUP_GROUP3_EN {
        unsafe { <HP2LP_WAKEUP_GROUP3_EN>::from_ptr(self.ptr.wrapping_add(540).cast()) }
    }
}
#[doc = "NA\n\nRead-write, reset value `0x2025_0307`. Fields: [`R`](ver_date::R), [`W`](ver_date::W)."]
pub type VER_DATE = crate::Reg<ver_date::VER_DATE_SPEC>;
#[doc = "NA"]
pub mod ver_date;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](clk_en::R), [`W`](clk_en::W)."]
pub type CLK_EN = crate::Reg<clk_en::CLK_EN_SPEC>;
#[doc = "NA"]
pub mod clk_en;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](cpu_intr_from_cpu::R), [`W`](cpu_intr_from_cpu::W)."]
pub type CPU_INTR_FROM_CPU = crate::Reg<cpu_intr_from_cpu::CPU_INTR_FROM_CPU_SPEC>;
#[doc = "NA"]
pub mod cpu_intr_from_cpu;
#[doc = "NA\n\nRead-write, reset value `0x33`. Fields: [`R`](cache_clk_config::R), [`W`](cache_clk_config::W)."]
pub type CACHE_CLK_CONFIG = crate::Reg<cache_clk_config::CACHE_CLK_CONFIG_SPEC>;
#[doc = "NA"]
pub mod cache_clk_config;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](cache_reset_config::R), [`W`](cache_reset_config::W)."]
pub type CACHE_RESET_CONFIG = crate::Reg<cache_reset_config::CACHE_RESET_CONFIG_SPEC>;
#[doc = "NA"]
pub mod cache_reset_config;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dma_addr_ctrl::R), [`W`](dma_addr_ctrl::W)."]
pub type DMA_ADDR_CTRL = crate::Reg<dma_addr_ctrl::DMA_ADDR_CTRL_SPEC>;
#[doc = "NA"]
pub mod dma_addr_ctrl;
#[doc = "NA\n\nRead-write, reset value `0x826e_d93f`. Fields: [`R`](tcm_ram_wrr_config::R), [`W`](tcm_ram_wrr_config::W)."]
pub type TCM_RAM_WRR_CONFIG = crate::Reg<tcm_ram_wrr_config::TCM_RAM_WRR_CONFIG_SPEC>;
#[doc = "NA"]
pub mod tcm_ram_wrr_config;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](tcm_sw_parity_bwe_mask::R), [`W`](tcm_sw_parity_bwe_mask::W)."]
pub type TCM_SW_PARITY_BWE_MASK = crate::Reg<tcm_sw_parity_bwe_mask::TCM_SW_PARITY_BWE_MASK_SPEC>;
#[doc = "NA"]
pub mod tcm_sw_parity_bwe_mask;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](tcm_ram_pwr_ctrl0::R), [`W`](tcm_ram_pwr_ctrl0::W)."]
pub type TCM_RAM_PWR_CTRL0 = crate::Reg<tcm_ram_pwr_ctrl0::TCM_RAM_PWR_CTRL0_SPEC>;
#[doc = "NA"]
pub mod tcm_ram_pwr_ctrl0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](l2_rom_pwr_ctrl0::R), [`W`](l2_rom_pwr_ctrl0::W)."]
pub type L2_ROM_PWR_CTRL0 = crate::Reg<l2_rom_pwr_ctrl0::L2_ROM_PWR_CTRL0_SPEC>;
#[doc = "NA"]
pub mod l2_rom_pwr_ctrl0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](probea_ctrl::R), [`W`](probea_ctrl::W)."]
pub type PROBEA_CTRL = crate::Reg<probea_ctrl::PROBEA_CTRL_SPEC>;
#[doc = "NA"]
pub mod probea_ctrl;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](probeb_ctrl::R), [`W`](probeb_ctrl::W)."]
pub type PROBEB_CTRL = crate::Reg<probeb_ctrl::PROBEB_CTRL_SPEC>;
#[doc = "NA"]
pub mod probeb_ctrl;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](probe_out::R)."]
pub type PROBE_OUT = crate::Reg<probe_out::PROBE_OUT_SPEC>;
#[doc = "NA"]
pub mod probe_out;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](l2_mem_ram_pwr_ctrl0::R), [`W`](l2_mem_ram_pwr_ctrl0::W)."]
pub type L2_MEM_RAM_PWR_CTRL0 = crate::Reg<l2_mem_ram_pwr_ctrl0::L2_MEM_RAM_PWR_CTRL0_SPEC>;
#[doc = "NA"]
pub mod l2_mem_ram_pwr_ctrl0;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](cpu_corestalled_st::R)."]
pub type CPU_CORESTALLED_ST = crate::Reg<cpu_corestalled_st::CPU_CORESTALLED_ST_SPEC>;
#[doc = "NA"]
pub mod cpu_corestalled_st;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](crypto_ctrl::R), [`W`](crypto_ctrl::W)."]
pub type CRYPTO_CTRL = crate::Reg<crypto_ctrl::CRYPTO_CTRL_SPEC>;
#[doc = "NA"]
pub mod crypto_ctrl;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](gpio_o_hold_ctrl0::R), [`W`](gpio_o_hold_ctrl0::W)."]
pub type GPIO_O_HOLD_CTRL0 = crate::Reg<gpio_o_hold_ctrl0::GPIO_O_HOLD_CTRL0_SPEC>;
#[doc = "NA"]
pub mod gpio_o_hold_ctrl0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](gpio_o_hold_ctrl1::R), [`W`](gpio_o_hold_ctrl1::W)."]
pub type GPIO_O_HOLD_CTRL1 = crate::Reg<gpio_o_hold_ctrl1::GPIO_O_HOLD_CTRL1_SPEC>;
#[doc = "NA"]
pub mod gpio_o_hold_ctrl1;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](rdn_eco_cs::R), [`W`](rdn_eco_cs::W)."]
pub type RDN_ECO_CS = crate::Reg<rdn_eco_cs::RDN_ECO_CS_SPEC>;
#[doc = "NA"]
pub mod rdn_eco_cs;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](cache_apb_postw_en::R), [`W`](cache_apb_postw_en::W)."]
pub type CACHE_APB_POSTW_EN = crate::Reg<cache_apb_postw_en::CACHE_APB_POSTW_EN_SPEC>;
#[doc = "NA"]
pub mod cache_apb_postw_en;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](l2_mem_subsize::R), [`W`](l2_mem_subsize::W)."]
pub type L2_MEM_SUBSIZE = crate::Reg<l2_mem_subsize::L2_MEM_SUBSIZE_SPEC>;
#[doc = "NA"]
pub mod l2_mem_subsize;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](l2_mem_int_raw::R), [`W`](l2_mem_int_raw::W)."]
pub type L2_MEM_INT_RAW = crate::Reg<l2_mem_int_raw::L2_MEM_INT_RAW_SPEC>;
#[doc = "NA"]
pub mod l2_mem_int_raw;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](l2_mem_int_st::R)."]
pub type L2_MEM_INT_ST = crate::Reg<l2_mem_int_st::L2_MEM_INT_ST_SPEC>;
#[doc = "NA"]
pub mod l2_mem_int_st;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](l2_mem_int_ena::R), [`W`](l2_mem_int_ena::W)."]
pub type L2_MEM_INT_ENA = crate::Reg<l2_mem_int_ena::L2_MEM_INT_ENA_SPEC>;
#[doc = "NA"]
pub mod l2_mem_int_ena;
#[doc = "NA\n\nWrite-only, reset value `0`. Fields: [`W`](l2_mem_int_clr::W)."]
pub type L2_MEM_INT_CLR = crate::Reg<l2_mem_int_clr::L2_MEM_INT_CLR_SPEC>;
#[doc = "NA"]
pub mod l2_mem_int_clr;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](l2_mem_l2_ram_ecc::R), [`W`](l2_mem_l2_ram_ecc::W)."]
pub type L2_MEM_L2_RAM_ECC = crate::Reg<l2_mem_l2_ram_ecc::L2_MEM_L2_RAM_ECC_SPEC>;
#[doc = "NA"]
pub mod l2_mem_l2_ram_ecc;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](l2_mem_int_record0::R)."]
pub type L2_MEM_INT_RECORD0 = crate::Reg<l2_mem_int_record0::L2_MEM_INT_RECORD0_SPEC>;
#[doc = "NA"]
pub mod l2_mem_int_record0;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](l2_mem_int_record1::R)."]
pub type L2_MEM_INT_RECORD1 = crate::Reg<l2_mem_int_record1::L2_MEM_INT_RECORD1_SPEC>;
#[doc = "NA"]
pub mod l2_mem_int_record1;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](l2_mem_l2_cache_ecc::R), [`W`](l2_mem_l2_cache_ecc::W)."]
pub type L2_MEM_L2_CACHE_ECC = crate::Reg<l2_mem_l2_cache_ecc::L2_MEM_L2_CACHE_ECC_SPEC>;
#[doc = "NA"]
pub mod l2_mem_l2_cache_ecc;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](l1cache_bus0_id::R), [`W`](l1cache_bus0_id::W)."]
pub type L1CACHE_BUS0_ID = crate::Reg<l1cache_bus0_id::L1CACHE_BUS0_ID_SPEC>;
#[doc = "NA"]
pub mod l1cache_bus0_id;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](l1cache_bus1_id::R), [`W`](l1cache_bus1_id::W)."]
pub type L1CACHE_BUS1_ID = crate::Reg<l1cache_bus1_id::L1CACHE_BUS1_ID_SPEC>;
#[doc = "NA"]
pub mod l1cache_bus1_id;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](l2_mem_rdn_eco_cs::R), [`W`](l2_mem_rdn_eco_cs::W)."]
pub type L2_MEM_RDN_ECO_CS = crate::Reg<l2_mem_rdn_eco_cs::L2_MEM_RDN_ECO_CS_SPEC>;
#[doc = "NA"]
pub mod l2_mem_rdn_eco_cs;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](l2_mem_rdn_eco_low::R), [`W`](l2_mem_rdn_eco_low::W)."]
pub type L2_MEM_RDN_ECO_LOW = crate::Reg<l2_mem_rdn_eco_low::L2_MEM_RDN_ECO_LOW_SPEC>;
#[doc = "NA"]
pub mod l2_mem_rdn_eco_low;
#[doc = "NA\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](l2_mem_rdn_eco_high::R), [`W`](l2_mem_rdn_eco_high::W)."]
pub type L2_MEM_RDN_ECO_HIGH = crate::Reg<l2_mem_rdn_eco_high::L2_MEM_RDN_ECO_HIGH_SPEC>;
#[doc = "NA"]
pub mod l2_mem_rdn_eco_high;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](tcm_rdn_eco_cs::R), [`W`](tcm_rdn_eco_cs::W)."]
pub type TCM_RDN_ECO_CS = crate::Reg<tcm_rdn_eco_cs::TCM_RDN_ECO_CS_SPEC>;
#[doc = "NA"]
pub mod tcm_rdn_eco_cs;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](tcm_rdn_eco_low::R), [`W`](tcm_rdn_eco_low::W)."]
pub type TCM_RDN_ECO_LOW = crate::Reg<tcm_rdn_eco_low::TCM_RDN_ECO_LOW_SPEC>;
#[doc = "NA"]
pub mod tcm_rdn_eco_low;
#[doc = "NA\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](tcm_rdn_eco_high::R), [`W`](tcm_rdn_eco_high::W)."]
pub type TCM_RDN_ECO_HIGH = crate::Reg<tcm_rdn_eco_high::TCM_RDN_ECO_HIGH_SPEC>;
#[doc = "NA"]
pub mod tcm_rdn_eco_high;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](gpio_ded_hold_ctrl::R), [`W`](gpio_ded_hold_ctrl::W)."]
pub type GPIO_DED_HOLD_CTRL = crate::Reg<gpio_ded_hold_ctrl::GPIO_DED_HOLD_CTRL_SPEC>;
#[doc = "NA"]
pub mod gpio_ded_hold_ctrl;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](l2_mem_sw_ecc_bwe_mask::R), [`W`](l2_mem_sw_ecc_bwe_mask::W)."]
pub type L2_MEM_SW_ECC_BWE_MASK = crate::Reg<l2_mem_sw_ecc_bwe_mask::L2_MEM_SW_ECC_BWE_MASK_SPEC>;
#[doc = "NA"]
pub mod l2_mem_sw_ecc_bwe_mask;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](usb20otg_mem_ctrl::R), [`W`](usb20otg_mem_ctrl::W)."]
pub type USB20OTG_MEM_CTRL = crate::Reg<usb20otg_mem_ctrl::USB20OTG_MEM_CTRL_SPEC>;
#[doc = "NA"]
pub mod usb20otg_mem_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](tcm_int_raw::R), [`W`](tcm_int_raw::W)."]
pub type TCM_INT_RAW = crate::Reg<tcm_int_raw::TCM_INT_RAW_SPEC>;
#[doc = "need_des"]
pub mod tcm_int_raw;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](tcm_int_st::R)."]
pub type TCM_INT_ST = crate::Reg<tcm_int_st::TCM_INT_ST_SPEC>;
#[doc = "need_des"]
pub mod tcm_int_st;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](tcm_int_ena::R), [`W`](tcm_int_ena::W)."]
pub type TCM_INT_ENA = crate::Reg<tcm_int_ena::TCM_INT_ENA_SPEC>;
#[doc = "need_des"]
pub mod tcm_int_ena;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](tcm_int_clr::W)."]
pub type TCM_INT_CLR = crate::Reg<tcm_int_clr::TCM_INT_CLR_SPEC>;
#[doc = "need_des"]
pub mod tcm_int_clr;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](tcm_parity_int_record::R)."]
pub type TCM_PARITY_INT_RECORD = crate::Reg<tcm_parity_int_record::TCM_PARITY_INT_RECORD_SPEC>;
#[doc = "need_des"]
pub mod tcm_parity_int_record;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](l1_cache_pwr_ctrl::R), [`W`](l1_cache_pwr_ctrl::W)."]
pub type L1_CACHE_PWR_CTRL = crate::Reg<l1_cache_pwr_ctrl::L1_CACHE_PWR_CTRL_SPEC>;
#[doc = "NA"]
pub mod l1_cache_pwr_ctrl;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](l2_cache_pwr_ctrl::R), [`W`](l2_cache_pwr_ctrl::W)."]
pub type L2_CACHE_PWR_CTRL = crate::Reg<l2_cache_pwr_ctrl::L2_CACHE_PWR_CTRL_SPEC>;
#[doc = "NA"]
pub mod l2_cache_pwr_ctrl;
#[doc = "CPU_WAITI configuration register\n\nRead-write, reset value `0x01`. Fields: [`R`](cpu_waiti_conf::R), [`W`](cpu_waiti_conf::W)."]
pub type CPU_WAITI_CONF = crate::Reg<cpu_waiti_conf::CPU_WAITI_CONF_SPEC>;
#[doc = "CPU_WAITI configuration register"]
pub mod cpu_waiti_conf;
#[doc = "Core Debug runstall configure register\n\nRead-write, reset value `0`. Fields: [`R`](core_debug_runstall_conf::R), [`W`](core_debug_runstall_conf::W)."]
pub type CORE_DEBUG_RUNSTALL_CONF =
    crate::Reg<core_debug_runstall_conf::CORE_DEBUG_RUNSTALL_CONF_SPEC>;
#[doc = "Core Debug runstall configure register"]
pub mod core_debug_runstall_conf;
#[doc = "need_des\n\nRead-write, reset value `0x0001_ffff`. Fields: [`R`](core_ahb_timeout::R), [`W`](core_ahb_timeout::W)."]
pub type CORE_AHB_TIMEOUT = crate::Reg<core_ahb_timeout::CORE_AHB_TIMEOUT_SPEC>;
#[doc = "need_des"]
pub mod core_ahb_timeout;
#[doc = "need_des\n\nRead-write, reset value `0x0001_ffff`. Fields: [`R`](core_ibus_timeout::R), [`W`](core_ibus_timeout::W)."]
pub type CORE_IBUS_TIMEOUT = crate::Reg<core_ibus_timeout::CORE_IBUS_TIMEOUT_SPEC>;
#[doc = "need_des"]
pub mod core_ibus_timeout;
#[doc = "need_des\n\nRead-write, reset value `0x0001_ffff`. Fields: [`R`](core_dbus_timeout::R), [`W`](core_dbus_timeout::W)."]
pub type CORE_DBUS_TIMEOUT = crate::Reg<core_dbus_timeout::CORE_DBUS_TIMEOUT_SPEC>;
#[doc = "need_des"]
pub mod core_dbus_timeout;
#[doc = "need_des\n\nRead-write, reset value `0x03`. Fields: [`R`](icm_cpu_h2x_cfg::R), [`W`](icm_cpu_h2x_cfg::W)."]
pub type ICM_CPU_H2X_CFG = crate::Reg<icm_cpu_h2x_cfg::ICM_CPU_H2X_CFG_SPEC>;
#[doc = "need_des"]
pub mod icm_cpu_h2x_cfg;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](peri1_apb_postw_en::R), [`W`](peri1_apb_postw_en::W)."]
pub type PERI1_APB_POSTW_EN = crate::Reg<peri1_apb_postw_en::PERI1_APB_POSTW_EN_SPEC>;
#[doc = "NA"]
pub mod peri1_apb_postw_en;
#[doc = "Bitscrambler Peri Sel\n\nRead-write, reset value `0xff`. Fields: [`R`](bitscrambler_peri_sel::R), [`W`](bitscrambler_peri_sel::W)."]
pub type BITSCRAMBLER_PERI_SEL = crate::Reg<bitscrambler_peri_sel::BITSCRAMBLER_PERI_SEL_SPEC>;
#[doc = "Bitscrambler Peri Sel"]
pub mod bitscrambler_peri_sel;
#[doc = "N/A\n\nRead-write, reset value `0`. Fields: [`R`](apb_sync_postw_en::R), [`W`](apb_sync_postw_en::W)."]
pub type APB_SYNC_POSTW_EN = crate::Reg<apb_sync_postw_en::APB_SYNC_POSTW_EN_SPEC>;
#[doc = "N/A"]
pub mod apb_sync_postw_en;
#[doc = "N/A\n\nRead-write, reset value `0`. Fields: [`R`](gdma_ctrl::R), [`W`](gdma_ctrl::W)."]
pub type GDMA_CTRL = crate::Reg<gdma_ctrl::GDMA_CTRL_SPEC>;
#[doc = "N/A"]
pub mod gdma_ctrl;
#[doc = "N/A\n\nRead-write, reset value `0`. Fields: [`R`](gmac_ctrl0::R), [`W`](gmac_ctrl0::W)."]
pub type GMAC_CTRL0 = crate::Reg<gmac_ctrl0::GMAC_CTRL0_SPEC>;
#[doc = "N/A"]
pub mod gmac_ctrl0;
#[doc = "N/A\n\nRead-only, reset value `0`. Fields: [`R`](gmac_ctrl1::R)."]
pub type GMAC_CTRL1 = crate::Reg<gmac_ctrl1::GMAC_CTRL1_SPEC>;
#[doc = "N/A"]
pub mod gmac_ctrl1;
#[doc = "N/A\n\nRead-only, reset value `0`. Fields: [`R`](gmac_ctrl2::R)."]
pub type GMAC_CTRL2 = crate::Reg<gmac_ctrl2::GMAC_CTRL2_SPEC>;
#[doc = "N/A"]
pub mod gmac_ctrl2;
#[doc = "N/A\n\nRead-write, reset value `0`. Fields: [`R`](vpu_ctrl::R), [`W`](vpu_ctrl::W)."]
pub type VPU_CTRL = crate::Reg<vpu_ctrl::VPU_CTRL_SPEC>;
#[doc = "N/A"]
pub mod vpu_ctrl;
#[doc = "N/A\n\nRead-write, reset value `0x0082_2640`. Fields: [`R`](usbotg20_ctrl::R), [`W`](usbotg20_ctrl::W)."]
pub type USBOTG20_CTRL = crate::Reg<usbotg20_ctrl::USBOTG20_CTRL_SPEC>;
#[doc = "N/A"]
pub mod usbotg20_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](tcm_err_resp_ctrl::R), [`W`](tcm_err_resp_ctrl::W)."]
pub type TCM_ERR_RESP_CTRL = crate::Reg<tcm_err_resp_ctrl::TCM_ERR_RESP_CTRL_SPEC>;
#[doc = "need_des"]
pub mod tcm_err_resp_ctrl;
#[doc = "NA\n\nRead-write, reset value `0x40`. Fields: [`R`](l2_mem_refresh::R), [`W`](l2_mem_refresh::W)."]
pub type L2_MEM_REFRESH = crate::Reg<l2_mem_refresh::L2_MEM_REFRESH_SPEC>;
#[doc = "NA"]
pub mod l2_mem_refresh;
#[doc = "NA\n\nRead-write, reset value `0x02`. Fields: [`R`](tcm_init::R), [`W`](tcm_init::W)."]
pub type TCM_INIT = crate::Reg<tcm_init::TCM_INIT_SPEC>;
#[doc = "NA"]
pub mod tcm_init;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](tcm_parity_check_ctrl::R), [`W`](tcm_parity_check_ctrl::W)."]
pub type TCM_PARITY_CHECK_CTRL = crate::Reg<tcm_parity_check_ctrl::TCM_PARITY_CHECK_CTRL_SPEC>;
#[doc = "need_des"]
pub mod tcm_parity_check_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](design_for_verification0::R), [`W`](design_for_verification0::W)."]
pub type DESIGN_FOR_VERIFICATION0 =
    crate::Reg<design_for_verification0::DESIGN_FOR_VERIFICATION0_SPEC>;
#[doc = "need_des"]
pub mod design_for_verification0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](design_for_verification1::R), [`W`](design_for_verification1::W)."]
pub type DESIGN_FOR_VERIFICATION1 =
    crate::Reg<design_for_verification1::DESIGN_FOR_VERIFICATION1_SPEC>;
#[doc = "need_des"]
pub mod design_for_verification1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](psram_flash_addr_interchange::R), [`W`](psram_flash_addr_interchange::W)."]
pub type PSRAM_FLASH_ADDR_INTERCHANGE =
    crate::Reg<psram_flash_addr_interchange::PSRAM_FLASH_ADDR_INTERCHANGE_SPEC>;
#[doc = "need_des"]
pub mod psram_flash_addr_interchange;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](ahb2axi_bresp_err_int_raw::R), [`W`](ahb2axi_bresp_err_int_raw::W)."]
pub type AHB2AXI_BRESP_ERR_INT_RAW =
    crate::Reg<ahb2axi_bresp_err_int_raw::AHB2AXI_BRESP_ERR_INT_RAW_SPEC>;
#[doc = "NA"]
pub mod ahb2axi_bresp_err_int_raw;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](ahb2axi_bresp_err_int_st::R)."]
pub type AHB2AXI_BRESP_ERR_INT_ST =
    crate::Reg<ahb2axi_bresp_err_int_st::AHB2AXI_BRESP_ERR_INT_ST_SPEC>;
#[doc = "need_des"]
pub mod ahb2axi_bresp_err_int_st;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](ahb2axi_bresp_err_int_ena::R), [`W`](ahb2axi_bresp_err_int_ena::W)."]
pub type AHB2AXI_BRESP_ERR_INT_ENA =
    crate::Reg<ahb2axi_bresp_err_int_ena::AHB2AXI_BRESP_ERR_INT_ENA_SPEC>;
#[doc = "need_des"]
pub mod ahb2axi_bresp_err_int_ena;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](ahb2axi_bresp_err_int_clr::W)."]
pub type AHB2AXI_BRESP_ERR_INT_CLR =
    crate::Reg<ahb2axi_bresp_err_int_clr::AHB2AXI_BRESP_ERR_INT_CLR_SPEC>;
#[doc = "need_des"]
pub mod ahb2axi_bresp_err_int_clr;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](l2_mem_err_resp_ctrl::R), [`W`](l2_mem_err_resp_ctrl::W)."]
pub type L2_MEM_ERR_RESP_CTRL = crate::Reg<l2_mem_err_resp_ctrl::L2_MEM_ERR_RESP_CTRL_SPEC>;
#[doc = "need_des"]
pub mod l2_mem_err_resp_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](l2_mem_ahb_buffer_ctrl::R), [`W`](l2_mem_ahb_buffer_ctrl::W)."]
pub type L2_MEM_AHB_BUFFER_CTRL = crate::Reg<l2_mem_ahb_buffer_ctrl::L2_MEM_AHB_BUFFER_CTRL_SPEC>;
#[doc = "need_des"]
pub mod l2_mem_ahb_buffer_ctrl;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](core_dmactive_lpcore::R)."]
pub type CORE_DMACTIVE_LPCORE = crate::Reg<core_dmactive_lpcore::CORE_DMACTIVE_LPCORE_SPEC>;
#[doc = "need_des"]
pub mod core_dmactive_lpcore;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](core_err_resp_dis::R), [`W`](core_err_resp_dis::W)."]
pub type CORE_ERR_RESP_DIS = crate::Reg<core_err_resp_dis::CORE_ERR_RESP_DIS_SPEC>;
#[doc = "need_des"]
pub mod core_err_resp_dis;
#[doc = "Hp core bus timeout interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](core_timeout_int_raw::R), [`W`](core_timeout_int_raw::W)."]
pub type CORE_TIMEOUT_INT_RAW = crate::Reg<core_timeout_int_raw::CORE_TIMEOUT_INT_RAW_SPEC>;
#[doc = "Hp core bus timeout interrupt raw register"]
pub mod core_timeout_int_raw;
#[doc = "masked interrupt register\n\nRead-only, reset value `0`. Fields: [`R`](core_timeout_int_st::R)."]
pub type CORE_TIMEOUT_INT_ST = crate::Reg<core_timeout_int_st::CORE_TIMEOUT_INT_ST_SPEC>;
#[doc = "masked interrupt register"]
pub mod core_timeout_int_st;
#[doc = "masked interrupt register\n\nRead-write, reset value `0`. Fields: [`R`](core_timeout_int_ena::R), [`W`](core_timeout_int_ena::W)."]
pub type CORE_TIMEOUT_INT_ENA = crate::Reg<core_timeout_int_ena::CORE_TIMEOUT_INT_ENA_SPEC>;
#[doc = "masked interrupt register"]
pub mod core_timeout_int_ena;
#[doc = "interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](core_timeout_int_clr::W)."]
pub type CORE_TIMEOUT_INT_CLR = crate::Reg<core_timeout_int_clr::CORE_TIMEOUT_INT_CLR_SPEC>;
#[doc = "interrupt clear register"]
pub mod core_timeout_int_clr;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](gpio_o_hys_ctrl0::R), [`W`](gpio_o_hys_ctrl0::W)."]
pub type GPIO_O_HYS_CTRL0 = crate::Reg<gpio_o_hys_ctrl0::GPIO_O_HYS_CTRL0_SPEC>;
#[doc = "NA"]
pub mod gpio_o_hys_ctrl0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](gpio_o_hys_ctrl1::R), [`W`](gpio_o_hys_ctrl1::W)."]
pub type GPIO_O_HYS_CTRL1 = crate::Reg<gpio_o_hys_ctrl1::GPIO_O_HYS_CTRL1_SPEC>;
#[doc = "NA"]
pub mod gpio_o_hys_ctrl1;
#[doc = "rsa pd ctrl register\n\nRead-write, reset value `0x02`. Fields: [`R`](rsa_pd_ctrl::R), [`W`](rsa_pd_ctrl::W)."]
pub type RSA_PD_CTRL = crate::Reg<rsa_pd_ctrl::RSA_PD_CTRL_SPEC>;
#[doc = "rsa pd ctrl register"]
pub mod rsa_pd_ctrl;
#[doc = "ecc pd ctrl register\n\nRead-write, reset value `0x02`. Fields: [`R`](ecc_pd_ctrl::R), [`W`](ecc_pd_ctrl::W)."]
pub type ECC_PD_CTRL = crate::Reg<ecc_pd_ctrl::ECC_PD_CTRL_SPEC>;
#[doc = "ecc pd ctrl register"]
pub mod ecc_pd_ctrl;
#[doc = "rng cfg register\n\nRead-write, reset value `0`. Fields: [`R`](rng_cfg::R), [`W`](rng_cfg::W)."]
pub type RNG_CFG = crate::Reg<rng_cfg::RNG_CFG_SPEC>;
#[doc = "rng cfg register"]
pub mod rng_cfg;
#[doc = "ecc pd ctrl register\n\nRead-write, reset value `0x02`. Fields: [`R`](uart_pd_ctrl::R), [`W`](uart_pd_ctrl::W)."]
pub type UART_PD_CTRL = crate::Reg<uart_pd_ctrl::UART_PD_CTRL_SPEC>;
#[doc = "ecc pd ctrl register"]
pub mod uart_pd_ctrl;
#[doc = "hp peri mem clk force on regpster\n\nRead-write, reset value `0`. Fields: [`R`](peri_mem_clk_force_on::R), [`W`](peri_mem_clk_force_on::W)."]
pub type PERI_MEM_CLK_FORCE_ON = crate::Reg<peri_mem_clk_force_on::PERI_MEM_CLK_FORCE_ON_SPEC>;
#[doc = "hp peri mem clk force on regpster"]
pub mod peri_mem_clk_force_on;
#[doc = "Usb otg2.0 PHY status register\n\nRead-only, reset value `0`. Fields: [`R`](usb_otghs_phy_st::R)."]
pub type USB_OTGHS_PHY_ST = crate::Reg<usb_otghs_phy_st::USB_OTGHS_PHY_ST_SPEC>;
#[doc = "Usb otg2.0 PHY status register"]
pub mod usb_otghs_phy_st;
#[doc = "cpu wakeup event ctrl register\n\nRead-write, reset value `0`. Fields: [`R`](cpu_wakeup_event::R), [`W`](cpu_wakeup_event::W)."]
pub type CPU_WAKEUP_EVENT = crate::Reg<cpu_wakeup_event::CPU_WAKEUP_EVENT_SPEC>;
#[doc = "cpu wakeup event ctrl register"]
pub mod cpu_wakeup_event;
#[doc = "HpP2LP Interrupt Enable Register Group0\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](hp2lp_intr_group0_en::R), [`W`](hp2lp_intr_group0_en::W)."]
pub type HP2LP_INTR_GROUP0_EN = crate::Reg<hp2lp_intr_group0_en::HP2LP_INTR_GROUP0_EN_SPEC>;
#[doc = "HpP2LP Interrupt Enable Register Group0"]
pub mod hp2lp_intr_group0_en;
#[doc = "HpP2LP Interrupt Enable Register Group1\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](hp2lp_intr_group1_en::R), [`W`](hp2lp_intr_group1_en::W)."]
pub type HP2LP_INTR_GROUP1_EN = crate::Reg<hp2lp_intr_group1_en::HP2LP_INTR_GROUP1_EN_SPEC>;
#[doc = "HpP2LP Interrupt Enable Register Group1"]
pub mod hp2lp_intr_group1_en;
#[doc = "HpP2LP Interrupt Enable Register Group2\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](hp2lp_intr_group2_en::R), [`W`](hp2lp_intr_group2_en::W)."]
pub type HP2LP_INTR_GROUP2_EN = crate::Reg<hp2lp_intr_group2_en::HP2LP_INTR_GROUP2_EN_SPEC>;
#[doc = "HpP2LP Interrupt Enable Register Group2"]
pub mod hp2lp_intr_group2_en;
#[doc = "HpP2LP Interrupt Enable Register Group3\n\nRead-write, reset value `0x3fff`. Fields: [`R`](hp2lp_intr_group3_en::R), [`W`](hp2lp_intr_group3_en::W)."]
pub type HP2LP_INTR_GROUP3_EN = crate::Reg<hp2lp_intr_group3_en::HP2LP_INTR_GROUP3_EN_SPEC>;
#[doc = "HpP2LP Interrupt Enable Register Group3"]
pub mod hp2lp_intr_group3_en;
#[doc = "HpP2LP Interrupt Status Register Group0\n\nRead-only, reset value `0`. Fields: [`R`](hp2lp_intr_group0_st::R)."]
pub type HP2LP_INTR_GROUP0_ST = crate::Reg<hp2lp_intr_group0_st::HP2LP_INTR_GROUP0_ST_SPEC>;
#[doc = "HpP2LP Interrupt Status Register Group0"]
pub mod hp2lp_intr_group0_st;
#[doc = "HpP2LP Interrupt Enable Register Group1\n\nRead-only, reset value `0`. Fields: [`R`](hp2lp_intr_group1_st::R)."]
pub type HP2LP_INTR_GROUP1_ST = crate::Reg<hp2lp_intr_group1_st::HP2LP_INTR_GROUP1_ST_SPEC>;
#[doc = "HpP2LP Interrupt Enable Register Group1"]
pub mod hp2lp_intr_group1_st;
#[doc = "HpP2LP Interrupt Enable Register Group2\n\nRead-only, reset value `0`. Fields: [`R`](hp2lp_intr_group2_st::R)."]
pub type HP2LP_INTR_GROUP2_ST = crate::Reg<hp2lp_intr_group2_st::HP2LP_INTR_GROUP2_ST_SPEC>;
#[doc = "HpP2LP Interrupt Enable Register Group2"]
pub mod hp2lp_intr_group2_st;
#[doc = "HpP2LP Interrupt Enable Register Group3\n\nRead-only, reset value `0`. Fields: [`R`](hp2lp_intr_group3_st::R)."]
pub type HP2LP_INTR_GROUP3_ST = crate::Reg<hp2lp_intr_group3_st::HP2LP_INTR_GROUP3_ST_SPEC>;
#[doc = "HpP2LP Interrupt Enable Register Group3"]
pub mod hp2lp_intr_group3_st;
#[doc = "HpP2LP Wakeup Enable Register Group0\n\nRead-write, reset value `0`. Fields: [`R`](hp2lp_wakeup_group0_en::R), [`W`](hp2lp_wakeup_group0_en::W)."]
pub type HP2LP_WAKEUP_GROUP0_EN = crate::Reg<hp2lp_wakeup_group0_en::HP2LP_WAKEUP_GROUP0_EN_SPEC>;
#[doc = "HpP2LP Wakeup Enable Register Group0"]
pub mod hp2lp_wakeup_group0_en;
#[doc = "HpP2LP Wakeup Enable Register Group1\n\nRead-write, reset value `0`. Fields: [`R`](hp2lp_wakeup_group1_en::R), [`W`](hp2lp_wakeup_group1_en::W)."]
pub type HP2LP_WAKEUP_GROUP1_EN = crate::Reg<hp2lp_wakeup_group1_en::HP2LP_WAKEUP_GROUP1_EN_SPEC>;
#[doc = "HpP2LP Wakeup Enable Register Group1"]
pub mod hp2lp_wakeup_group1_en;
#[doc = "HpP2LP Wakeup Enable Register Group2\n\nRead-write, reset value `0`. Fields: [`R`](hp2lp_wakeup_group2_en::R), [`W`](hp2lp_wakeup_group2_en::W)."]
pub type HP2LP_WAKEUP_GROUP2_EN = crate::Reg<hp2lp_wakeup_group2_en::HP2LP_WAKEUP_GROUP2_EN_SPEC>;
#[doc = "HpP2LP Wakeup Enable Register Group2"]
pub mod hp2lp_wakeup_group2_en;
#[doc = "HpP2LP Wakeup Enable Register Group3\n\nRead-write, reset value `0`. Fields: [`R`](hp2lp_wakeup_group3_en::R), [`W`](hp2lp_wakeup_group3_en::W)."]
pub type HP2LP_WAKEUP_GROUP3_EN = crate::Reg<hp2lp_wakeup_group3_en::HP2LP_WAKEUP_GROUP3_EN_SPEC>;
#[doc = "HpP2LP Wakeup Enable Register Group3"]
pub mod hp2lp_wakeup_group3_en;
