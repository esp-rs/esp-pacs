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
    #[doc = "0x28 - NA"]
    #[inline(always)]
    pub const fn modem_diag_en(self) -> MODEM_DIAG_EN {
        unsafe { <MODEM_DIAG_EN>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x3c - NA"]
    #[inline(always)]
    pub const fn tcm_ram_pwr_ctrl0(self) -> TCM_RAM_PWR_CTRL0 {
        unsafe { <TCM_RAM_PWR_CTRL0>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - NA"]
    #[inline(always)]
    pub const fn rom_pwr_ctrl0(self) -> ROM_PWR_CTRL0 {
        unsafe { <ROM_PWR_CTRL0>::from_ptr(self.ptr.wrapping_add(64).cast()) }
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
    #[doc = "0x7c - NA"]
    #[inline(always)]
    pub const fn iomux_fpga_debug(self) -> IOMUX_FPGA_DEBUG {
        unsafe { <IOMUX_FPGA_DEBUG>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - NA"]
    #[inline(always)]
    pub const fn rdn_eco_cs(self) -> RDN_ECO_CS {
        unsafe { <RDN_ECO_CS>::from_ptr(self.ptr.wrapping_add(128).cast()) }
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
    #[doc = "0x110 - NA"]
    #[inline(always)]
    pub const fn cache_pwr_ctrl(self) -> CACHE_PWR_CTRL {
        unsafe { <CACHE_PWR_CTRL>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - need_des"]
    #[inline(always)]
    pub const fn tcm_data_dump_ctrl(self) -> TCM_DATA_DUMP_CTRL {
        unsafe { <TCM_DATA_DUMP_CTRL>::from_ptr(self.ptr.wrapping_add(276).cast()) }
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
    #[doc = "0x124 - need_des"]
    #[inline(always)]
    pub const fn core_ibus_timeout_conf(self) -> CORE_IBUS_TIMEOUT_CONF {
        unsafe { <CORE_IBUS_TIMEOUT_CONF>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - need_des"]
    #[inline(always)]
    pub const fn core_dbus_timeout_conf(self) -> CORE_DBUS_TIMEOUT_CONF {
        unsafe { <CORE_DBUS_TIMEOUT_CONF>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x138 - need_des"]
    #[inline(always)]
    pub const fn icm_h2x_cfg(self) -> ICM_H2X_CFG {
        unsafe { <ICM_H2X_CFG>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x140 - Bitscrambler Peri Sel"]
    #[inline(always)]
    pub const fn bitscrambler_peri_sel(self) -> BITSCRAMBLER_PERI_SEL {
        unsafe { <BITSCRAMBLER_PERI_SEL>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x148 - N/A"]
    #[inline(always)]
    pub const fn gdma_ctrl(self) -> GDMA_CTRL {
        unsafe { <GDMA_CTRL>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x158 - N/A"]
    #[inline(always)]
    pub const fn vpu_ctrl(self) -> VPU_CTRL {
        unsafe { <VPU_CTRL>::from_ptr(self.ptr.wrapping_add(344).cast()) }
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
    #[doc = "0x1b8 - pad wakeup event register"]
    #[inline(always)]
    pub const fn core_pad_wakeup_event(self) -> CORE_PAD_WAKEUP_EVENT {
        unsafe { <CORE_PAD_WAKEUP_EVENT>::from_ptr(self.ptr.wrapping_add(440).cast()) }
    }
    #[doc = "0x1c0 - twai0 timestamp low bit reg"]
    #[inline(always)]
    pub const fn twai0_timestamp_l(self) -> TWAI0_TIMESTAMP_L {
        unsafe { <TWAI0_TIMESTAMP_L>::from_ptr(self.ptr.wrapping_add(448).cast()) }
    }
    #[doc = "0x1c4 - twai0 timestamp high bit reg"]
    #[inline(always)]
    pub const fn twai0_timestamp_h(self) -> TWAI0_TIMESTAMP_H {
        unsafe { <TWAI0_TIMESTAMP_H>::from_ptr(self.ptr.wrapping_add(452).cast()) }
    }
    #[doc = "0x1c8 - twai1 timestamp low bit reg"]
    #[inline(always)]
    pub const fn twai1_timestamp_l(self) -> TWAI1_TIMESTAMP_L {
        unsafe { <TWAI1_TIMESTAMP_L>::from_ptr(self.ptr.wrapping_add(456).cast()) }
    }
    #[doc = "0x1cc - twai1 timestamp high bit reg"]
    #[inline(always)]
    pub const fn twai1_timestamp_h(self) -> TWAI1_TIMESTAMP_H {
        unsafe { <TWAI1_TIMESTAMP_H>::from_ptr(self.ptr.wrapping_add(460).cast()) }
    }
    #[doc = "0x1d8 - rng cfg register"]
    #[inline(always)]
    pub const fn rng_cfg(self) -> RNG_CFG {
        unsafe { <RNG_CFG>::from_ptr(self.ptr.wrapping_add(472).cast()) }
    }
    #[doc = "0x1e0 - hp peri mem clk force on regpster"]
    #[inline(always)]
    pub const fn peri_mem_clk_force_on(self) -> PERI_MEM_CLK_FORCE_ON {
        unsafe { <PERI_MEM_CLK_FORCE_ON>::from_ptr(self.ptr.wrapping_add(480).cast()) }
    }
    #[doc = "0x1e8 - hp system prdyn status register"]
    #[inline(always)]
    pub const fn prdyn_st(self) -> PRDYN_ST {
        unsafe { <PRDYN_ST>::from_ptr(self.ptr.wrapping_add(488).cast()) }
    }
    #[doc = "0x1ec - hp system axi icm ctrl register"]
    #[inline(always)]
    pub const fn icm_cfg(self) -> ICM_CFG {
        unsafe { <ICM_CFG>::from_ptr(self.ptr.wrapping_add(492).cast()) }
    }
    #[doc = "0x1f0 - uart memory power control register"]
    #[inline(always)]
    pub const fn uart3_mem_lp_ctrl(self) -> UART3_MEM_LP_CTRL {
        unsafe { <UART3_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x204 - rmt memory power control register"]
    #[inline(always)]
    pub const fn rmt_mem_lp_ctrl(self) -> RMT_MEM_LP_CTRL {
        unsafe { <RMT_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
    #[doc = "0x208 - ledc0 memory power control register"]
    #[inline(always)]
    pub const fn ledc0_mem_lp_ctrl(self) -> LEDC0_MEM_LP_CTRL {
        unsafe { <LEDC0_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(520).cast()) }
    }
    #[doc = "0x20c - key manager memory power control register"]
    #[inline(always)]
    pub const fn km_mem_lp_ctrl(self) -> KM_MEM_LP_CTRL {
        unsafe { <KM_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(524).cast()) }
    }
    #[doc = "0x210 - vpu memory power control register"]
    #[inline(always)]
    pub const fn dma2d_mem_lp_ctrl(self) -> DMA2D_MEM_LP_CTRL {
        unsafe { <DMA2D_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(528).cast()) }
    }
    #[doc = "0x214 - vpu memory power control register"]
    #[inline(always)]
    pub const fn axi_pdma_mem_lp_ctrl(self) -> AXI_PDMA_MEM_LP_CTRL {
        unsafe { <AXI_PDMA_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(532).cast()) }
    }
    #[doc = "0x218 - HP CORE0 & HP CORE1 memory power control register"]
    #[inline(always)]
    pub const fn ecc_mem_lp_ctrl(self) -> ECC_MEM_LP_CTRL {
        unsafe { <ECC_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(536).cast()) }
    }
    #[doc = "0x21c - HP CORE0 & HP CORE1 memory power control register"]
    #[inline(always)]
    pub const fn rsa_mem_lp_ctrl(self) -> RSA_MEM_LP_CTRL {
        unsafe { <RSA_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(540).cast()) }
    }
    #[doc = "0x220 - HP CORE0 & HP CORE1 memory power control register"]
    #[inline(always)]
    pub const fn bitscram_mem_lp_ctrl(self) -> BITSCRAM_MEM_LP_CTRL {
        unsafe { <BITSCRAM_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(544).cast()) }
    }
    #[doc = "0x228 - HP CORE0 & HP CORE1 memory power control register"]
    #[inline(always)]
    pub const fn can0_mem_lp_ctrl(self) -> CAN0_MEM_LP_CTRL {
        unsafe { <CAN0_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(552).cast()) }
    }
    #[doc = "0x234 - HP CORE0 & HP CORE1 memory power control register"]
    #[inline(always)]
    pub const fn mspi_mem_lp_ctrl(self) -> MSPI_MEM_LP_CTRL {
        unsafe { <MSPI_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(564).cast()) }
    }
    #[doc = "0x24c - HP CORE0 & HP CORE1 memory power control register"]
    #[inline(always)]
    pub const fn hpcore_mem_lp_ctrl(self) -> HPCORE_MEM_LP_CTRL {
        unsafe { <HPCORE_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(588).cast()) }
    }
    #[doc = "0x250 - rom power control register"]
    #[inline(always)]
    pub const fn rom_mem_lp_ctrl(self) -> ROM_MEM_LP_CTRL {
        unsafe { <ROM_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(592).cast()) }
    }
    #[doc = "0x25c - HP CORE0 & HP CORE1 memory power control register"]
    #[inline(always)]
    pub const fn l1_cache_mem_lp_ctrl(self) -> L1_CACHE_MEM_LP_CTRL {
        unsafe { <L1_CACHE_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(604).cast()) }
    }
    #[doc = "0x260 - HP CORE0 & HP CORE1 memory power control register"]
    #[inline(always)]
    pub const fn kyber_mem_lp_ctrl(self) -> KYBER_MEM_LP_CTRL {
        unsafe { <KYBER_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(608).cast()) }
    }
    #[doc = "0x264 - HP CORE0 & HP CORE1 memory power control register"]
    #[inline(always)]
    pub const fn lcdcam_mem_lp_ctrl(self) -> LCDCAM_MEM_LP_CTRL {
        unsafe { <LCDCAM_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(612).cast()) }
    }
    #[doc = "0x268 - CPU_PERI0_TIMEOUT configuration register"]
    #[inline(always)]
    pub const fn cpu_peri0_timeout_conf(self) -> CPU_PERI0_TIMEOUT_CONF {
        unsafe { <CPU_PERI0_TIMEOUT_CONF>::from_ptr(self.ptr.wrapping_add(616).cast()) }
    }
    #[doc = "0x26c - CPU_PERI0_TIMEOUT_ADDR register"]
    #[inline(always)]
    pub const fn cpu_peri0_timeout_addr(self) -> CPU_PERI0_TIMEOUT_ADDR {
        unsafe { <CPU_PERI0_TIMEOUT_ADDR>::from_ptr(self.ptr.wrapping_add(620).cast()) }
    }
    #[doc = "0x270 - CPU_PERI0_TIMEOUT_UID register"]
    #[inline(always)]
    pub const fn cpu_peri0_timeout_uid(self) -> CPU_PERI0_TIMEOUT_UID {
        unsafe { <CPU_PERI0_TIMEOUT_UID>::from_ptr(self.ptr.wrapping_add(624).cast()) }
    }
    #[doc = "0x274 - HP_PERI0_TIMEOUT configuration register"]
    #[inline(always)]
    pub const fn peri0_timeout_conf(self) -> PERI0_TIMEOUT_CONF {
        unsafe { <PERI0_TIMEOUT_CONF>::from_ptr(self.ptr.wrapping_add(628).cast()) }
    }
    #[doc = "0x278 - HP_PERI0_TIMEOUT_ADDR register"]
    #[inline(always)]
    pub const fn peri0_timeout_addr(self) -> PERI0_TIMEOUT_ADDR {
        unsafe { <PERI0_TIMEOUT_ADDR>::from_ptr(self.ptr.wrapping_add(632).cast()) }
    }
    #[doc = "0x27c - HP_PERI0_TIMEOUT_UID register"]
    #[inline(always)]
    pub const fn peri0_timeout_uid(self) -> PERI0_TIMEOUT_UID {
        unsafe { <PERI0_TIMEOUT_UID>::from_ptr(self.ptr.wrapping_add(636).cast()) }
    }
    #[doc = "0x280 - HP_PERI1_TIMEOUT configuration register"]
    #[inline(always)]
    pub const fn peri1_timeout_conf(self) -> PERI1_TIMEOUT_CONF {
        unsafe { <PERI1_TIMEOUT_CONF>::from_ptr(self.ptr.wrapping_add(640).cast()) }
    }
    #[doc = "0x284 - HP_PERI1_TIMEOUT_ADDR register"]
    #[inline(always)]
    pub const fn peri1_timeout_addr(self) -> PERI1_TIMEOUT_ADDR {
        unsafe { <PERI1_TIMEOUT_ADDR>::from_ptr(self.ptr.wrapping_add(644).cast()) }
    }
    #[doc = "0x288 - HP_PERI1_TIMEOUT_UID register"]
    #[inline(always)]
    pub const fn peri1_timeout_uid(self) -> PERI1_TIMEOUT_UID {
        unsafe { <PERI1_TIMEOUT_UID>::from_ptr(self.ptr.wrapping_add(648).cast()) }
    }
    #[doc = "0x28c - uart memory power control register"]
    #[inline(always)]
    pub const fn uart0_mem_lp_ctrl(self) -> UART0_MEM_LP_CTRL {
        unsafe { <UART0_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(652).cast()) }
    }
    #[doc = "0x290 - uart memory power control register"]
    #[inline(always)]
    pub const fn uart1_mem_lp_ctrl(self) -> UART1_MEM_LP_CTRL {
        unsafe { <UART1_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(656).cast()) }
    }
    #[doc = "0x294 - uart memory power control register"]
    #[inline(always)]
    pub const fn uart2_mem_lp_ctrl(self) -> UART2_MEM_LP_CTRL {
        unsafe { <UART2_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(660).cast()) }
    }
    #[doc = "0x298 - ledc1 memory power control register"]
    #[inline(always)]
    pub const fn ledc1_mem_lp_ctrl(self) -> LEDC1_MEM_LP_CTRL {
        unsafe { <LEDC1_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(664).cast()) }
    }
    #[doc = "0x29c - vpu memory power control register"]
    #[inline(always)]
    pub const fn ppa_mem_lp_ctrl(self) -> PPA_MEM_LP_CTRL {
        unsafe { <PPA_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(668).cast()) }
    }
    #[doc = "0x2a0 - vpu memory power control register"]
    #[inline(always)]
    pub const fn jpeg_mem_lp_ctrl(self) -> JPEG_MEM_LP_CTRL {
        unsafe { <JPEG_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(672).cast()) }
    }
    #[doc = "0x2a4 - HP CORE0 & HP CORE1 memory power control register"]
    #[inline(always)]
    pub const fn can1_mem_lp_ctrl(self) -> CAN1_MEM_LP_CTRL {
        unsafe { <CAN1_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(676).cast()) }
    }
    #[doc = "0x2a8 - CPU_PERI1_TIMEOUT configuration register"]
    #[inline(always)]
    pub const fn cpu_peri1_timeout_conf(self) -> CPU_PERI1_TIMEOUT_CONF {
        unsafe { <CPU_PERI1_TIMEOUT_CONF>::from_ptr(self.ptr.wrapping_add(680).cast()) }
    }
    #[doc = "0x2ac - CPU_PERI1_TIMEOUT_ADDR register"]
    #[inline(always)]
    pub const fn cpu_peri1_timeout_addr(self) -> CPU_PERI1_TIMEOUT_ADDR {
        unsafe { <CPU_PERI1_TIMEOUT_ADDR>::from_ptr(self.ptr.wrapping_add(684).cast()) }
    }
    #[doc = "0x2b0 - CPU_PERI1_TIMEOUT_UID register"]
    #[inline(always)]
    pub const fn cpu_peri1_timeout_uid(self) -> CPU_PERI1_TIMEOUT_UID {
        unsafe { <CPU_PERI1_TIMEOUT_UID>::from_ptr(self.ptr.wrapping_add(688).cast()) }
    }
    #[doc = "0x2b4 - CPU access Cache data mem configuration register"]
    #[inline(always)]
    pub const fn cpu_acs_cache_mem_conf(self) -> CPU_ACS_CACHE_MEM_CONF {
        unsafe { <CPU_ACS_CACHE_MEM_CONF>::from_ptr(self.ptr.wrapping_add(692).cast()) }
    }
    #[doc = "0x2e0 - need_des"]
    #[inline(always)]
    pub const fn tcm_performace_ctrl(self) -> TCM_PERFORMACE_CTRL {
        unsafe { <TCM_PERFORMACE_CTRL>::from_ptr(self.ptr.wrapping_add(736).cast()) }
    }
    #[doc = "0x2e4 - sdio pad bist control register"]
    #[inline(always)]
    pub const fn sdio_pad_bist_cfg(self) -> SDIO_PAD_BIST_CFG {
        unsafe { <SDIO_PAD_BIST_CFG>::from_ptr(self.ptr.wrapping_add(740).cast()) }
    }
    #[doc = "0x2e8 - sdio pad bist interupt raw register"]
    #[inline(always)]
    pub const fn sdio_pad_bist_int_raw(self) -> SDIO_PAD_BIST_INT_RAW {
        unsafe { <SDIO_PAD_BIST_INT_RAW>::from_ptr(self.ptr.wrapping_add(744).cast()) }
    }
    #[doc = "0x2ec - masked interrupt register"]
    #[inline(always)]
    pub const fn sdio_pad_bist_int_st(self) -> SDIO_PAD_BIST_INT_ST {
        unsafe { <SDIO_PAD_BIST_INT_ST>::from_ptr(self.ptr.wrapping_add(748).cast()) }
    }
    #[doc = "0x2f0 - interrupt enable register"]
    #[inline(always)]
    pub const fn sdio_pad_bist_int_ena(self) -> SDIO_PAD_BIST_INT_ENA {
        unsafe { <SDIO_PAD_BIST_INT_ENA>::from_ptr(self.ptr.wrapping_add(752).cast()) }
    }
    #[doc = "0x2f4 - interrupt clear register"]
    #[inline(always)]
    pub const fn sdio_pad_bist_int_clr(self) -> SDIO_PAD_BIST_INT_CLR {
        unsafe { <SDIO_PAD_BIST_INT_CLR>::from_ptr(self.ptr.wrapping_add(756).cast()) }
    }
    #[doc = "0x2f8 - sdio pad bist status register"]
    #[inline(always)]
    pub const fn sdio_pad_bist_st(self) -> SDIO_PAD_BIST_ST {
        unsafe { <SDIO_PAD_BIST_ST>::from_ptr(self.ptr.wrapping_add(760).cast()) }
    }
    #[doc = "0x2fc - gmac0 pad bist control register"]
    #[inline(always)]
    pub const fn gmac0_pad_bist_cfg(self) -> GMAC0_PAD_BIST_CFG {
        unsafe { <GMAC0_PAD_BIST_CFG>::from_ptr(self.ptr.wrapping_add(764).cast()) }
    }
    #[doc = "0x300 - gmac0 pad bist interupt raw register"]
    #[inline(always)]
    pub const fn gmac0_pad_bist_int_raw(self) -> GMAC0_PAD_BIST_INT_RAW {
        unsafe { <GMAC0_PAD_BIST_INT_RAW>::from_ptr(self.ptr.wrapping_add(768).cast()) }
    }
    #[doc = "0x304 - masked interrupt register"]
    #[inline(always)]
    pub const fn gmac0_pad_bist_int_st(self) -> GMAC0_PAD_BIST_INT_ST {
        unsafe { <GMAC0_PAD_BIST_INT_ST>::from_ptr(self.ptr.wrapping_add(772).cast()) }
    }
    #[doc = "0x308 - interrupt enable register"]
    #[inline(always)]
    pub const fn gmac0_pad_bist_int_ena(self) -> GMAC0_PAD_BIST_INT_ENA {
        unsafe { <GMAC0_PAD_BIST_INT_ENA>::from_ptr(self.ptr.wrapping_add(776).cast()) }
    }
    #[doc = "0x30c - interrupt clear register"]
    #[inline(always)]
    pub const fn gmac0_pad_bist_int_clr(self) -> GMAC0_PAD_BIST_INT_CLR {
        unsafe { <GMAC0_PAD_BIST_INT_CLR>::from_ptr(self.ptr.wrapping_add(780).cast()) }
    }
    #[doc = "0x310 - gmac0 pad bist status register"]
    #[inline(always)]
    pub const fn gmac0_pad_bist_st(self) -> GMAC0_PAD_BIST_ST {
        unsafe { <GMAC0_PAD_BIST_ST>::from_ptr(self.ptr.wrapping_add(784).cast()) }
    }
    #[doc = "0x314 - gmac1 pad bist control register"]
    #[inline(always)]
    pub const fn gmac1_pad_bist_cfg(self) -> GMAC1_PAD_BIST_CFG {
        unsafe { <GMAC1_PAD_BIST_CFG>::from_ptr(self.ptr.wrapping_add(788).cast()) }
    }
    #[doc = "0x318 - gmac1 pad bist interupt raw register"]
    #[inline(always)]
    pub const fn gmac1_pad_bist_int_raw(self) -> GMAC1_PAD_BIST_INT_RAW {
        unsafe { <GMAC1_PAD_BIST_INT_RAW>::from_ptr(self.ptr.wrapping_add(792).cast()) }
    }
    #[doc = "0x31c - masked interrupt register"]
    #[inline(always)]
    pub const fn gmac1_pad_bist_int_st(self) -> GMAC1_PAD_BIST_INT_ST {
        unsafe { <GMAC1_PAD_BIST_INT_ST>::from_ptr(self.ptr.wrapping_add(796).cast()) }
    }
    #[doc = "0x320 - interrupt enable register"]
    #[inline(always)]
    pub const fn gmac1_pad_bist_int_ena(self) -> GMAC1_PAD_BIST_INT_ENA {
        unsafe { <GMAC1_PAD_BIST_INT_ENA>::from_ptr(self.ptr.wrapping_add(800).cast()) }
    }
    #[doc = "0x324 - interrupt clear register"]
    #[inline(always)]
    pub const fn gmac1_pad_bist_int_clr(self) -> GMAC1_PAD_BIST_INT_CLR {
        unsafe { <GMAC1_PAD_BIST_INT_CLR>::from_ptr(self.ptr.wrapping_add(804).cast()) }
    }
    #[doc = "0x328 - gmac1 pad bist status register"]
    #[inline(always)]
    pub const fn gmac1_pad_bist_st(self) -> GMAC1_PAD_BIST_ST {
        unsafe { <GMAC1_PAD_BIST_ST>::from_ptr(self.ptr.wrapping_add(808).cast()) }
    }
    #[doc = "0x32c - gmac0 pad bist status register"]
    #[inline(always)]
    pub const fn sdio_pad_bist_ctrl(self) -> SDIO_PAD_BIST_CTRL {
        unsafe { <SDIO_PAD_BIST_CTRL>::from_ptr(self.ptr.wrapping_add(812).cast()) }
    }
    #[doc = "0x330 - gmac0 pad bist status register"]
    #[inline(always)]
    pub const fn gmac0_pad_bist_ctrl(self) -> GMAC0_PAD_BIST_CTRL {
        unsafe { <GMAC0_PAD_BIST_CTRL>::from_ptr(self.ptr.wrapping_add(816).cast()) }
    }
    #[doc = "0x334 - gmac0 pad bist status register"]
    #[inline(always)]
    pub const fn gmac1_pad_bist_ctrl(self) -> GMAC1_PAD_BIST_CTRL {
        unsafe { <GMAC1_PAD_BIST_CTRL>::from_ptr(self.ptr.wrapping_add(820).cast()) }
    }
    #[doc = "0x338 - Indicate status of core0 and core1 pwait"]
    #[inline(always)]
    pub const fn cpu_pwait_mode(self) -> CPU_PWAIT_MODE {
        unsafe { <CPU_PWAIT_MODE>::from_ptr(self.ptr.wrapping_add(824).cast()) }
    }
}
#[doc = "NA\n\nRead-write, reset value `0x2025_0402`. Fields: [`R`](ver_date::R), [`W`](ver_date::W)."]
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
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](modem_diag_en::R), [`W`](modem_diag_en::W)."]
pub type MODEM_DIAG_EN = crate::Reg<modem_diag_en::MODEM_DIAG_EN_SPEC>;
#[doc = "NA"]
pub mod modem_diag_en;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](tcm_ram_pwr_ctrl0::R), [`W`](tcm_ram_pwr_ctrl0::W)."]
pub type TCM_RAM_PWR_CTRL0 = crate::Reg<tcm_ram_pwr_ctrl0::TCM_RAM_PWR_CTRL0_SPEC>;
#[doc = "NA"]
pub mod tcm_ram_pwr_ctrl0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](rom_pwr_ctrl0::R), [`W`](rom_pwr_ctrl0::W)."]
pub type ROM_PWR_CTRL0 = crate::Reg<rom_pwr_ctrl0::ROM_PWR_CTRL0_SPEC>;
#[doc = "NA"]
pub mod rom_pwr_ctrl0;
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
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](cpu_corestalled_st::R)."]
pub type CPU_CORESTALLED_ST = crate::Reg<cpu_corestalled_st::CPU_CORESTALLED_ST_SPEC>;
#[doc = "NA"]
pub mod cpu_corestalled_st;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](crypto_ctrl::R), [`W`](crypto_ctrl::W)."]
pub type CRYPTO_CTRL = crate::Reg<crypto_ctrl::CRYPTO_CTRL_SPEC>;
#[doc = "NA"]
pub mod crypto_ctrl;
#[doc = "NA\n\nRead-write, reset value `0x01`. Fields: [`R`](iomux_fpga_debug::R), [`W`](iomux_fpga_debug::W)."]
pub type IOMUX_FPGA_DEBUG = crate::Reg<iomux_fpga_debug::IOMUX_FPGA_DEBUG_SPEC>;
#[doc = "NA"]
pub mod iomux_fpga_debug;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](rdn_eco_cs::R), [`W`](rdn_eco_cs::W)."]
pub type RDN_ECO_CS = crate::Reg<rdn_eco_cs::RDN_ECO_CS_SPEC>;
#[doc = "NA"]
pub mod rdn_eco_cs;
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
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](cache_pwr_ctrl::R), [`W`](cache_pwr_ctrl::W)."]
pub type CACHE_PWR_CTRL = crate::Reg<cache_pwr_ctrl::CACHE_PWR_CTRL_SPEC>;
#[doc = "NA"]
pub mod cache_pwr_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](tcm_data_dump_ctrl::R), [`W`](tcm_data_dump_ctrl::W)."]
pub type TCM_DATA_DUMP_CTRL = crate::Reg<tcm_data_dump_ctrl::TCM_DATA_DUMP_CTRL_SPEC>;
#[doc = "need_des"]
pub mod tcm_data_dump_ctrl;
#[doc = "CPU_WAITI configuration register\n\nRead-write, reset value `0x01`. Fields: [`R`](cpu_waiti_conf::R), [`W`](cpu_waiti_conf::W)."]
pub type CPU_WAITI_CONF = crate::Reg<cpu_waiti_conf::CPU_WAITI_CONF_SPEC>;
#[doc = "CPU_WAITI configuration register"]
pub mod cpu_waiti_conf;
#[doc = "Core Debug runstall configure register\n\nRead-write, reset value `0`. Fields: [`R`](core_debug_runstall_conf::R), [`W`](core_debug_runstall_conf::W)."]
pub type CORE_DEBUG_RUNSTALL_CONF =
    crate::Reg<core_debug_runstall_conf::CORE_DEBUG_RUNSTALL_CONF_SPEC>;
#[doc = "Core Debug runstall configure register"]
pub mod core_debug_runstall_conf;
#[doc = "need_des\n\nRead-write, reset value `0x0001_ffff`. Fields: [`R`](core_ibus_timeout_conf::R), [`W`](core_ibus_timeout_conf::W)."]
pub type CORE_IBUS_TIMEOUT_CONF = crate::Reg<core_ibus_timeout_conf::CORE_IBUS_TIMEOUT_CONF_SPEC>;
#[doc = "need_des"]
pub mod core_ibus_timeout_conf;
#[doc = "need_des\n\nRead-write, reset value `0x0001_ffff`. Fields: [`R`](core_dbus_timeout_conf::R), [`W`](core_dbus_timeout_conf::W)."]
pub type CORE_DBUS_TIMEOUT_CONF = crate::Reg<core_dbus_timeout_conf::CORE_DBUS_TIMEOUT_CONF_SPEC>;
#[doc = "need_des"]
pub mod core_dbus_timeout_conf;
#[doc = "need_des\n\nRead-write, reset value `0x12`. Fields: [`R`](icm_h2x_cfg::R), [`W`](icm_h2x_cfg::W)."]
pub type ICM_H2X_CFG = crate::Reg<icm_h2x_cfg::ICM_H2X_CFG_SPEC>;
#[doc = "need_des"]
pub mod icm_h2x_cfg;
#[doc = "Bitscrambler Peri Sel\n\nRead-write, reset value `0`. Fields: [`R`](bitscrambler_peri_sel::R), [`W`](bitscrambler_peri_sel::W)."]
pub type BITSCRAMBLER_PERI_SEL = crate::Reg<bitscrambler_peri_sel::BITSCRAMBLER_PERI_SEL_SPEC>;
#[doc = "Bitscrambler Peri Sel"]
pub mod bitscrambler_peri_sel;
#[doc = "N/A\n\nRead-write, reset value `0`. Fields: [`R`](gdma_ctrl::R), [`W`](gdma_ctrl::W)."]
pub type GDMA_CTRL = crate::Reg<gdma_ctrl::GDMA_CTRL_SPEC>;
#[doc = "N/A"]
pub mod gdma_ctrl;
#[doc = "N/A\n\nRead-write, reset value `0`. Fields: [`R`](vpu_ctrl::R), [`W`](vpu_ctrl::W)."]
pub type VPU_CTRL = crate::Reg<vpu_ctrl::VPU_CTRL_SPEC>;
#[doc = "N/A"]
pub mod vpu_ctrl;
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
#[doc = "pad wakeup event register\n\nRead-write, reset value `0`. Fields: [`R`](core_pad_wakeup_event::R), [`W`](core_pad_wakeup_event::W)."]
pub type CORE_PAD_WAKEUP_EVENT = crate::Reg<core_pad_wakeup_event::CORE_PAD_WAKEUP_EVENT_SPEC>;
#[doc = "pad wakeup event register"]
pub mod core_pad_wakeup_event;
#[doc = "twai0 timestamp low bit reg\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](twai0_timestamp_l::R), [`W`](twai0_timestamp_l::W)."]
pub type TWAI0_TIMESTAMP_L = crate::Reg<twai0_timestamp_l::TWAI0_TIMESTAMP_L_SPEC>;
#[doc = "twai0 timestamp low bit reg"]
pub mod twai0_timestamp_l;
#[doc = "twai0 timestamp high bit reg\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](twai0_timestamp_h::R), [`W`](twai0_timestamp_h::W)."]
pub type TWAI0_TIMESTAMP_H = crate::Reg<twai0_timestamp_h::TWAI0_TIMESTAMP_H_SPEC>;
#[doc = "twai0 timestamp high bit reg"]
pub mod twai0_timestamp_h;
#[doc = "twai1 timestamp low bit reg\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](twai1_timestamp_l::R), [`W`](twai1_timestamp_l::W)."]
pub type TWAI1_TIMESTAMP_L = crate::Reg<twai1_timestamp_l::TWAI1_TIMESTAMP_L_SPEC>;
#[doc = "twai1 timestamp low bit reg"]
pub mod twai1_timestamp_l;
#[doc = "twai1 timestamp high bit reg\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](twai1_timestamp_h::R), [`W`](twai1_timestamp_h::W)."]
pub type TWAI1_TIMESTAMP_H = crate::Reg<twai1_timestamp_h::TWAI1_TIMESTAMP_H_SPEC>;
#[doc = "twai1 timestamp high bit reg"]
pub mod twai1_timestamp_h;
#[doc = "rng cfg register\n\nRead-write, reset value `0`. Fields: [`R`](rng_cfg::R), [`W`](rng_cfg::W)."]
pub type RNG_CFG = crate::Reg<rng_cfg::RNG_CFG_SPEC>;
#[doc = "rng cfg register"]
pub mod rng_cfg;
#[doc = "hp peri mem clk force on regpster\n\nRead-write, reset value `0`. Fields: [`R`](peri_mem_clk_force_on::R), [`W`](peri_mem_clk_force_on::W)."]
pub type PERI_MEM_CLK_FORCE_ON = crate::Reg<peri_mem_clk_force_on::PERI_MEM_CLK_FORCE_ON_SPEC>;
#[doc = "hp peri mem clk force on regpster"]
pub mod peri_mem_clk_force_on;
#[doc = "hp system prdyn status register\n\nRead-only, reset value `0x000f_d7da`. Fields: [`R`](prdyn_st::R)."]
pub type PRDYN_ST = crate::Reg<prdyn_st::PRDYN_ST_SPEC>;
#[doc = "hp system prdyn status register"]
pub mod prdyn_st;
#[doc = "hp system axi icm ctrl register\n\nRead-write, reset value `0`. Fields: [`R`](icm_cfg::R), [`W`](icm_cfg::W)."]
pub type ICM_CFG = crate::Reg<icm_cfg::ICM_CFG_SPEC>;
#[doc = "hp system axi icm ctrl register"]
pub mod icm_cfg;
pub use uart0_mem_lp_ctrl as uart3_mem_lp_ctrl;
pub use UART0_MEM_LP_CTRL as UART3_MEM_LP_CTRL;
#[doc = "rmt memory power control register\n\nRead-write, reset value `0x06`. Fields: [`R`](rmt_mem_lp_ctrl::R), [`W`](rmt_mem_lp_ctrl::W)."]
pub type RMT_MEM_LP_CTRL = crate::Reg<rmt_mem_lp_ctrl::RMT_MEM_LP_CTRL_SPEC>;
#[doc = "rmt memory power control register"]
pub mod rmt_mem_lp_ctrl;
#[doc = "ledc0 memory power control register\n\nRead-write, reset value `0x06`. Fields: [`R`](ledc0_mem_lp_ctrl::R), [`W`](ledc0_mem_lp_ctrl::W)."]
pub type LEDC0_MEM_LP_CTRL = crate::Reg<ledc0_mem_lp_ctrl::LEDC0_MEM_LP_CTRL_SPEC>;
#[doc = "ledc0 memory power control register"]
pub mod ledc0_mem_lp_ctrl;
#[doc = "key manager memory power control register\n\nRead-write, reset value `0x02`. Fields: [`R`](km_mem_lp_ctrl::R), [`W`](km_mem_lp_ctrl::W)."]
pub type KM_MEM_LP_CTRL = crate::Reg<km_mem_lp_ctrl::KM_MEM_LP_CTRL_SPEC>;
#[doc = "key manager memory power control register"]
pub mod km_mem_lp_ctrl;
#[doc = "vpu memory power control register\n\nRead-write, reset value `0x06`. Fields: [`R`](dma2d_mem_lp_ctrl::R), [`W`](dma2d_mem_lp_ctrl::W)."]
pub type DMA2D_MEM_LP_CTRL = crate::Reg<dma2d_mem_lp_ctrl::DMA2D_MEM_LP_CTRL_SPEC>;
#[doc = "vpu memory power control register"]
pub mod dma2d_mem_lp_ctrl;
#[doc = "vpu memory power control register\n\nRead-write, reset value `0`. Fields: [`R`](axi_pdma_mem_lp_ctrl::R), [`W`](axi_pdma_mem_lp_ctrl::W)."]
pub type AXI_PDMA_MEM_LP_CTRL = crate::Reg<axi_pdma_mem_lp_ctrl::AXI_PDMA_MEM_LP_CTRL_SPEC>;
#[doc = "vpu memory power control register"]
pub mod axi_pdma_mem_lp_ctrl;
#[doc = "HP CORE0 & HP CORE1 memory power control register\n\nRead-write, reset value `0x02`. Fields: [`R`](ecc_mem_lp_ctrl::R), [`W`](ecc_mem_lp_ctrl::W)."]
pub type ECC_MEM_LP_CTRL = crate::Reg<ecc_mem_lp_ctrl::ECC_MEM_LP_CTRL_SPEC>;
#[doc = "HP CORE0 & HP CORE1 memory power control register"]
pub mod ecc_mem_lp_ctrl;
#[doc = "HP CORE0 & HP CORE1 memory power control register\n\nRead-write, reset value `0x02`. Fields: [`R`](rsa_mem_lp_ctrl::R), [`W`](rsa_mem_lp_ctrl::W)."]
pub type RSA_MEM_LP_CTRL = crate::Reg<rsa_mem_lp_ctrl::RSA_MEM_LP_CTRL_SPEC>;
#[doc = "HP CORE0 & HP CORE1 memory power control register"]
pub mod rsa_mem_lp_ctrl;
#[doc = "HP CORE0 & HP CORE1 memory power control register\n\nRead-write, reset value `0x06`. Fields: [`R`](bitscram_mem_lp_ctrl::R), [`W`](bitscram_mem_lp_ctrl::W)."]
pub type BITSCRAM_MEM_LP_CTRL = crate::Reg<bitscram_mem_lp_ctrl::BITSCRAM_MEM_LP_CTRL_SPEC>;
#[doc = "HP CORE0 & HP CORE1 memory power control register"]
pub mod bitscram_mem_lp_ctrl;
#[doc = "HP CORE0 & HP CORE1 memory power control register\n\nRead-write, reset value `0x06`. Fields: [`R`](can0_mem_lp_ctrl::R), [`W`](can0_mem_lp_ctrl::W)."]
pub type CAN0_MEM_LP_CTRL = crate::Reg<can0_mem_lp_ctrl::CAN0_MEM_LP_CTRL_SPEC>;
#[doc = "HP CORE0 & HP CORE1 memory power control register"]
pub mod can0_mem_lp_ctrl;
#[doc = "HP CORE0 & HP CORE1 memory power control register\n\nRead-write, reset value `0x22`. Fields: [`R`](mspi_mem_lp_ctrl::R), [`W`](mspi_mem_lp_ctrl::W)."]
pub type MSPI_MEM_LP_CTRL = crate::Reg<mspi_mem_lp_ctrl::MSPI_MEM_LP_CTRL_SPEC>;
#[doc = "HP CORE0 & HP CORE1 memory power control register"]
pub mod mspi_mem_lp_ctrl;
#[doc = "HP CORE0 & HP CORE1 memory power control register\n\nRead-write, reset value `0`. Fields: [`R`](hpcore_mem_lp_ctrl::R), [`W`](hpcore_mem_lp_ctrl::W)."]
pub type HPCORE_MEM_LP_CTRL = crate::Reg<hpcore_mem_lp_ctrl::HPCORE_MEM_LP_CTRL_SPEC>;
#[doc = "HP CORE0 & HP CORE1 memory power control register"]
pub mod hpcore_mem_lp_ctrl;
#[doc = "rom power control register\n\nRead-write, reset value `0x02`. Fields: [`R`](rom_mem_lp_ctrl::R), [`W`](rom_mem_lp_ctrl::W)."]
pub type ROM_MEM_LP_CTRL = crate::Reg<rom_mem_lp_ctrl::ROM_MEM_LP_CTRL_SPEC>;
#[doc = "rom power control register"]
pub mod rom_mem_lp_ctrl;
#[doc = "HP CORE0 & HP CORE1 memory power control register\n\nRead-write, reset value `0x02`. Fields: [`R`](l1_cache_mem_lp_ctrl::R), [`W`](l1_cache_mem_lp_ctrl::W)."]
pub type L1_CACHE_MEM_LP_CTRL = crate::Reg<l1_cache_mem_lp_ctrl::L1_CACHE_MEM_LP_CTRL_SPEC>;
#[doc = "HP CORE0 & HP CORE1 memory power control register"]
pub mod l1_cache_mem_lp_ctrl;
#[doc = "HP CORE0 & HP CORE1 memory power control register\n\nRead-write, reset value `0x06`. Fields: [`R`](kyber_mem_lp_ctrl::R), [`W`](kyber_mem_lp_ctrl::W)."]
pub type KYBER_MEM_LP_CTRL = crate::Reg<kyber_mem_lp_ctrl::KYBER_MEM_LP_CTRL_SPEC>;
#[doc = "HP CORE0 & HP CORE1 memory power control register"]
pub mod kyber_mem_lp_ctrl;
#[doc = "HP CORE0 & HP CORE1 memory power control register\n\nRead-write, reset value `0x06`. Fields: [`R`](lcdcam_mem_lp_ctrl::R), [`W`](lcdcam_mem_lp_ctrl::W)."]
pub type LCDCAM_MEM_LP_CTRL = crate::Reg<lcdcam_mem_lp_ctrl::LCDCAM_MEM_LP_CTRL_SPEC>;
#[doc = "HP CORE0 & HP CORE1 memory power control register"]
pub mod lcdcam_mem_lp_ctrl;
#[doc = "CPU_PERI0_TIMEOUT configuration register\n\nRead-write, reset value `0x0002_ffff`. Fields: [`R`](cpu_peri0_timeout_conf::R), [`W`](cpu_peri0_timeout_conf::W)."]
pub type CPU_PERI0_TIMEOUT_CONF = crate::Reg<cpu_peri0_timeout_conf::CPU_PERI0_TIMEOUT_CONF_SPEC>;
#[doc = "CPU_PERI0_TIMEOUT configuration register"]
pub mod cpu_peri0_timeout_conf;
#[doc = "CPU_PERI0_TIMEOUT_ADDR register\n\nRead-only, reset value `0`. Fields: [`R`](cpu_peri0_timeout_addr::R)."]
pub type CPU_PERI0_TIMEOUT_ADDR = crate::Reg<cpu_peri0_timeout_addr::CPU_PERI0_TIMEOUT_ADDR_SPEC>;
#[doc = "CPU_PERI0_TIMEOUT_ADDR register"]
pub mod cpu_peri0_timeout_addr;
#[doc = "CPU_PERI0_TIMEOUT_UID register\n\nRead-only, reset value `0`. Fields: [`R`](cpu_peri0_timeout_uid::R)."]
pub type CPU_PERI0_TIMEOUT_UID = crate::Reg<cpu_peri0_timeout_uid::CPU_PERI0_TIMEOUT_UID_SPEC>;
#[doc = "CPU_PERI0_TIMEOUT_UID register"]
pub mod cpu_peri0_timeout_uid;
#[doc = "HP_PERI0_TIMEOUT configuration register\n\nRead-write, reset value `0x0002_ffff`. Fields: [`R`](peri0_timeout_conf::R), [`W`](peri0_timeout_conf::W)."]
pub type PERI0_TIMEOUT_CONF = crate::Reg<peri0_timeout_conf::PERI0_TIMEOUT_CONF_SPEC>;
#[doc = "HP_PERI0_TIMEOUT configuration register"]
pub mod peri0_timeout_conf;
#[doc = "HP_PERI0_TIMEOUT_ADDR register\n\nRead-only, reset value `0`. Fields: [`R`](peri0_timeout_addr::R)."]
pub type PERI0_TIMEOUT_ADDR = crate::Reg<peri0_timeout_addr::PERI0_TIMEOUT_ADDR_SPEC>;
#[doc = "HP_PERI0_TIMEOUT_ADDR register"]
pub mod peri0_timeout_addr;
#[doc = "HP_PERI0_TIMEOUT_UID register\n\nRead-only, reset value `0`. Fields: [`R`](peri0_timeout_uid::R)."]
pub type PERI0_TIMEOUT_UID = crate::Reg<peri0_timeout_uid::PERI0_TIMEOUT_UID_SPEC>;
#[doc = "HP_PERI0_TIMEOUT_UID register"]
pub mod peri0_timeout_uid;
#[doc = "HP_PERI1_TIMEOUT configuration register\n\nRead-write, reset value `0x0002_ffff`. Fields: [`R`](peri1_timeout_conf::R), [`W`](peri1_timeout_conf::W)."]
pub type PERI1_TIMEOUT_CONF = crate::Reg<peri1_timeout_conf::PERI1_TIMEOUT_CONF_SPEC>;
#[doc = "HP_PERI1_TIMEOUT configuration register"]
pub mod peri1_timeout_conf;
#[doc = "HP_PERI1_TIMEOUT_ADDR register\n\nRead-only, reset value `0`. Fields: [`R`](peri1_timeout_addr::R)."]
pub type PERI1_TIMEOUT_ADDR = crate::Reg<peri1_timeout_addr::PERI1_TIMEOUT_ADDR_SPEC>;
#[doc = "HP_PERI1_TIMEOUT_ADDR register"]
pub mod peri1_timeout_addr;
#[doc = "HP_PERI1_TIMEOUT_UID register\n\nRead-only, reset value `0`. Fields: [`R`](peri1_timeout_uid::R)."]
pub type PERI1_TIMEOUT_UID = crate::Reg<peri1_timeout_uid::PERI1_TIMEOUT_UID_SPEC>;
#[doc = "HP_PERI1_TIMEOUT_UID register"]
pub mod peri1_timeout_uid;
#[doc = "uart memory power control register\n\nRead-write, reset value `0`. Fields: [`R`](uart0_mem_lp_ctrl::R), [`W`](uart0_mem_lp_ctrl::W)."]
pub type UART0_MEM_LP_CTRL = crate::Reg<uart0_mem_lp_ctrl::UART0_MEM_LP_CTRL_SPEC>;
#[doc = "uart memory power control register"]
pub mod uart0_mem_lp_ctrl;
pub use uart0_mem_lp_ctrl as uart1_mem_lp_ctrl;
pub use uart0_mem_lp_ctrl as uart2_mem_lp_ctrl;
pub use UART0_MEM_LP_CTRL as UART1_MEM_LP_CTRL;
pub use UART0_MEM_LP_CTRL as UART2_MEM_LP_CTRL;
#[doc = "ledc1 memory power control register\n\nRead-write, reset value `0x06`. Fields: [`R`](ledc1_mem_lp_ctrl::R), [`W`](ledc1_mem_lp_ctrl::W)."]
pub type LEDC1_MEM_LP_CTRL = crate::Reg<ledc1_mem_lp_ctrl::LEDC1_MEM_LP_CTRL_SPEC>;
#[doc = "ledc1 memory power control register"]
pub mod ledc1_mem_lp_ctrl;
#[doc = "vpu memory power control register\n\nRead-write, reset value `0x06`. Fields: [`R`](ppa_mem_lp_ctrl::R), [`W`](ppa_mem_lp_ctrl::W)."]
pub type PPA_MEM_LP_CTRL = crate::Reg<ppa_mem_lp_ctrl::PPA_MEM_LP_CTRL_SPEC>;
#[doc = "vpu memory power control register"]
pub mod ppa_mem_lp_ctrl;
#[doc = "vpu memory power control register\n\nRead-write, reset value `0x06`. Fields: [`R`](jpeg_mem_lp_ctrl::R), [`W`](jpeg_mem_lp_ctrl::W)."]
pub type JPEG_MEM_LP_CTRL = crate::Reg<jpeg_mem_lp_ctrl::JPEG_MEM_LP_CTRL_SPEC>;
#[doc = "vpu memory power control register"]
pub mod jpeg_mem_lp_ctrl;
#[doc = "HP CORE0 & HP CORE1 memory power control register\n\nRead-write, reset value `0x06`. Fields: [`R`](can1_mem_lp_ctrl::R), [`W`](can1_mem_lp_ctrl::W)."]
pub type CAN1_MEM_LP_CTRL = crate::Reg<can1_mem_lp_ctrl::CAN1_MEM_LP_CTRL_SPEC>;
#[doc = "HP CORE0 & HP CORE1 memory power control register"]
pub mod can1_mem_lp_ctrl;
#[doc = "CPU_PERI1_TIMEOUT configuration register\n\nRead-write, reset value `0x0002_ffff`. Fields: [`R`](cpu_peri1_timeout_conf::R), [`W`](cpu_peri1_timeout_conf::W)."]
pub type CPU_PERI1_TIMEOUT_CONF = crate::Reg<cpu_peri1_timeout_conf::CPU_PERI1_TIMEOUT_CONF_SPEC>;
#[doc = "CPU_PERI1_TIMEOUT configuration register"]
pub mod cpu_peri1_timeout_conf;
#[doc = "CPU_PERI1_TIMEOUT_ADDR register\n\nRead-only, reset value `0`. Fields: [`R`](cpu_peri1_timeout_addr::R)."]
pub type CPU_PERI1_TIMEOUT_ADDR = crate::Reg<cpu_peri1_timeout_addr::CPU_PERI1_TIMEOUT_ADDR_SPEC>;
#[doc = "CPU_PERI1_TIMEOUT_ADDR register"]
pub mod cpu_peri1_timeout_addr;
#[doc = "CPU_PERI1_TIMEOUT_UID register\n\nRead-only, reset value `0`. Fields: [`R`](cpu_peri1_timeout_uid::R)."]
pub type CPU_PERI1_TIMEOUT_UID = crate::Reg<cpu_peri1_timeout_uid::CPU_PERI1_TIMEOUT_UID_SPEC>;
#[doc = "CPU_PERI1_TIMEOUT_UID register"]
pub mod cpu_peri1_timeout_uid;
#[doc = "CPU access Cache data mem configuration register\n\nRead-write, reset value `0`. Fields: [`R`](cpu_acs_cache_mem_conf::R), [`W`](cpu_acs_cache_mem_conf::W)."]
pub type CPU_ACS_CACHE_MEM_CONF = crate::Reg<cpu_acs_cache_mem_conf::CPU_ACS_CACHE_MEM_CONF_SPEC>;
#[doc = "CPU access Cache data mem configuration register"]
pub mod cpu_acs_cache_mem_conf;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](tcm_performace_ctrl::R), [`W`](tcm_performace_ctrl::W)."]
pub type TCM_PERFORMACE_CTRL = crate::Reg<tcm_performace_ctrl::TCM_PERFORMACE_CTRL_SPEC>;
#[doc = "need_des"]
pub mod tcm_performace_ctrl;
#[doc = "sdio pad bist control register\n\nWrite-only, reset value `0`. Fields: [`W`](sdio_pad_bist_cfg::W)."]
pub type SDIO_PAD_BIST_CFG = crate::Reg<sdio_pad_bist_cfg::SDIO_PAD_BIST_CFG_SPEC>;
#[doc = "sdio pad bist control register"]
pub mod sdio_pad_bist_cfg;
#[doc = "sdio pad bist interupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](sdio_pad_bist_int_raw::R), [`W`](sdio_pad_bist_int_raw::W)."]
pub type SDIO_PAD_BIST_INT_RAW = crate::Reg<sdio_pad_bist_int_raw::SDIO_PAD_BIST_INT_RAW_SPEC>;
#[doc = "sdio pad bist interupt raw register"]
pub mod sdio_pad_bist_int_raw;
#[doc = "masked interrupt register\n\nRead-only, reset value `0`. Fields: [`R`](sdio_pad_bist_int_st::R)."]
pub type SDIO_PAD_BIST_INT_ST = crate::Reg<sdio_pad_bist_int_st::SDIO_PAD_BIST_INT_ST_SPEC>;
#[doc = "masked interrupt register"]
pub mod sdio_pad_bist_int_st;
#[doc = "interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](sdio_pad_bist_int_ena::R), [`W`](sdio_pad_bist_int_ena::W)."]
pub type SDIO_PAD_BIST_INT_ENA = crate::Reg<sdio_pad_bist_int_ena::SDIO_PAD_BIST_INT_ENA_SPEC>;
#[doc = "interrupt enable register"]
pub mod sdio_pad_bist_int_ena;
#[doc = "interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](sdio_pad_bist_int_clr::W)."]
pub type SDIO_PAD_BIST_INT_CLR = crate::Reg<sdio_pad_bist_int_clr::SDIO_PAD_BIST_INT_CLR_SPEC>;
#[doc = "interrupt clear register"]
pub mod sdio_pad_bist_int_clr;
#[doc = "sdio pad bist status register\n\nRead-only, reset value `0`. Fields: [`R`](sdio_pad_bist_st::R)."]
pub type SDIO_PAD_BIST_ST = crate::Reg<sdio_pad_bist_st::SDIO_PAD_BIST_ST_SPEC>;
#[doc = "sdio pad bist status register"]
pub mod sdio_pad_bist_st;
#[doc = "gmac0 pad bist control register\n\nWrite-only, reset value `0`. Fields: [`W`](gmac0_pad_bist_cfg::W)."]
pub type GMAC0_PAD_BIST_CFG = crate::Reg<gmac0_pad_bist_cfg::GMAC0_PAD_BIST_CFG_SPEC>;
#[doc = "gmac0 pad bist control register"]
pub mod gmac0_pad_bist_cfg;
#[doc = "gmac0 pad bist interupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](gmac0_pad_bist_int_raw::R), [`W`](gmac0_pad_bist_int_raw::W)."]
pub type GMAC0_PAD_BIST_INT_RAW = crate::Reg<gmac0_pad_bist_int_raw::GMAC0_PAD_BIST_INT_RAW_SPEC>;
#[doc = "gmac0 pad bist interupt raw register"]
pub mod gmac0_pad_bist_int_raw;
#[doc = "masked interrupt register\n\nRead-only, reset value `0`. Fields: [`R`](gmac0_pad_bist_int_st::R)."]
pub type GMAC0_PAD_BIST_INT_ST = crate::Reg<gmac0_pad_bist_int_st::GMAC0_PAD_BIST_INT_ST_SPEC>;
#[doc = "masked interrupt register"]
pub mod gmac0_pad_bist_int_st;
#[doc = "interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](gmac0_pad_bist_int_ena::R), [`W`](gmac0_pad_bist_int_ena::W)."]
pub type GMAC0_PAD_BIST_INT_ENA = crate::Reg<gmac0_pad_bist_int_ena::GMAC0_PAD_BIST_INT_ENA_SPEC>;
#[doc = "interrupt enable register"]
pub mod gmac0_pad_bist_int_ena;
#[doc = "interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](gmac0_pad_bist_int_clr::W)."]
pub type GMAC0_PAD_BIST_INT_CLR = crate::Reg<gmac0_pad_bist_int_clr::GMAC0_PAD_BIST_INT_CLR_SPEC>;
#[doc = "interrupt clear register"]
pub mod gmac0_pad_bist_int_clr;
#[doc = "gmac0 pad bist status register\n\nRead-only, reset value `0`. Fields: [`R`](gmac0_pad_bist_st::R)."]
pub type GMAC0_PAD_BIST_ST = crate::Reg<gmac0_pad_bist_st::GMAC0_PAD_BIST_ST_SPEC>;
#[doc = "gmac0 pad bist status register"]
pub mod gmac0_pad_bist_st;
#[doc = "gmac1 pad bist control register\n\nWrite-only, reset value `0`. Fields: [`W`](gmac1_pad_bist_cfg::W)."]
pub type GMAC1_PAD_BIST_CFG = crate::Reg<gmac1_pad_bist_cfg::GMAC1_PAD_BIST_CFG_SPEC>;
#[doc = "gmac1 pad bist control register"]
pub mod gmac1_pad_bist_cfg;
#[doc = "gmac1 pad bist interupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](gmac1_pad_bist_int_raw::R), [`W`](gmac1_pad_bist_int_raw::W)."]
pub type GMAC1_PAD_BIST_INT_RAW = crate::Reg<gmac1_pad_bist_int_raw::GMAC1_PAD_BIST_INT_RAW_SPEC>;
#[doc = "gmac1 pad bist interupt raw register"]
pub mod gmac1_pad_bist_int_raw;
#[doc = "masked interrupt register\n\nRead-only, reset value `0`. Fields: [`R`](gmac1_pad_bist_int_st::R)."]
pub type GMAC1_PAD_BIST_INT_ST = crate::Reg<gmac1_pad_bist_int_st::GMAC1_PAD_BIST_INT_ST_SPEC>;
#[doc = "masked interrupt register"]
pub mod gmac1_pad_bist_int_st;
#[doc = "interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](gmac1_pad_bist_int_ena::R), [`W`](gmac1_pad_bist_int_ena::W)."]
pub type GMAC1_PAD_BIST_INT_ENA = crate::Reg<gmac1_pad_bist_int_ena::GMAC1_PAD_BIST_INT_ENA_SPEC>;
#[doc = "interrupt enable register"]
pub mod gmac1_pad_bist_int_ena;
#[doc = "interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](gmac1_pad_bist_int_clr::W)."]
pub type GMAC1_PAD_BIST_INT_CLR = crate::Reg<gmac1_pad_bist_int_clr::GMAC1_PAD_BIST_INT_CLR_SPEC>;
#[doc = "interrupt clear register"]
pub mod gmac1_pad_bist_int_clr;
#[doc = "gmac1 pad bist status register\n\nRead-only, reset value `0`. Fields: [`R`](gmac1_pad_bist_st::R)."]
pub type GMAC1_PAD_BIST_ST = crate::Reg<gmac1_pad_bist_st::GMAC1_PAD_BIST_ST_SPEC>;
#[doc = "gmac1 pad bist status register"]
pub mod gmac1_pad_bist_st;
#[doc = "gmac0 pad bist status register\n\nRead-write, reset value `0`. Fields: [`R`](sdio_pad_bist_ctrl::R), [`W`](sdio_pad_bist_ctrl::W)."]
pub type SDIO_PAD_BIST_CTRL = crate::Reg<sdio_pad_bist_ctrl::SDIO_PAD_BIST_CTRL_SPEC>;
#[doc = "gmac0 pad bist status register"]
pub mod sdio_pad_bist_ctrl;
#[doc = "gmac0 pad bist status register\n\nRead-write, reset value `0`. Fields: [`R`](gmac0_pad_bist_ctrl::R), [`W`](gmac0_pad_bist_ctrl::W)."]
pub type GMAC0_PAD_BIST_CTRL = crate::Reg<gmac0_pad_bist_ctrl::GMAC0_PAD_BIST_CTRL_SPEC>;
#[doc = "gmac0 pad bist status register"]
pub mod gmac0_pad_bist_ctrl;
#[doc = "gmac0 pad bist status register\n\nRead-write, reset value `0`. Fields: [`R`](gmac1_pad_bist_ctrl::R), [`W`](gmac1_pad_bist_ctrl::W)."]
pub type GMAC1_PAD_BIST_CTRL = crate::Reg<gmac1_pad_bist_ctrl::GMAC1_PAD_BIST_CTRL_SPEC>;
#[doc = "gmac0 pad bist status register"]
pub mod gmac1_pad_bist_ctrl;
#[doc = "Indicate status of core0 and core1 pwait\n\nRead-only, reset value `0`. Fields: [`R`](cpu_pwait_mode::R)."]
pub type CPU_PWAIT_MODE = crate::Reg<cpu_pwait_mode::CPU_PWAIT_MODE_SPEC>;
#[doc = "Indicate status of core0 and core1 pwait"]
pub mod cpu_pwait_mode;
