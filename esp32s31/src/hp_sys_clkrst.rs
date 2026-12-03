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
    pub const fn soc_clk_sel(self) -> SOC_CLK_SEL {
        unsafe { <SOC_CLK_SEL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - need_des"]
    #[inline(always)]
    pub const fn cpu_freq_ctrl0(self) -> CPU_FREQ_CTRL0 {
        unsafe { <CPU_FREQ_CTRL0>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need_des"]
    #[inline(always)]
    pub const fn mem_freq_ctrl0(self) -> MEM_FREQ_CTRL0 {
        unsafe { <MEM_FREQ_CTRL0>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - need_des"]
    #[inline(always)]
    pub const fn sys_freq_ctrl0(self) -> SYS_FREQ_CTRL0 {
        unsafe { <SYS_FREQ_CTRL0>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - need_des"]
    #[inline(always)]
    pub const fn apb_freq_ctrl0(self) -> APB_FREQ_CTRL0 {
        unsafe { <APB_FREQ_CTRL0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - need_des"]
    #[inline(always)]
    pub const fn root_clk_ctrl0(self) -> ROOT_CLK_CTRL0 {
        unsafe { <ROOT_CLK_CTRL0>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - need_des"]
    #[inline(always)]
    pub const fn cpu_wfi_delay_ctrl0(self) -> CPU_WFI_DELAY_CTRL0 {
        unsafe { <CPU_WFI_DELAY_CTRL0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - need_des"]
    #[inline(always)]
    pub const fn hpcore0_ctrl0(self) -> HPCORE0_CTRL0 {
        unsafe { <HPCORE0_CTRL0>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need_des"]
    #[inline(always)]
    pub const fn hpcore1_ctrl0(self) -> HPCORE1_CTRL0 {
        unsafe { <HPCORE1_CTRL0>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - need_des"]
    #[inline(always)]
    pub const fn trace_ctrl0(self) -> TRACE_CTRL0 {
        unsafe { <TRACE_CTRL0>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - need_des"]
    #[inline(always)]
    pub const fn tcm_ctrl0(self) -> TCM_CTRL0 {
        unsafe { <TCM_CTRL0>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - need_des"]
    #[inline(always)]
    pub const fn tcmmon_ctrl0(self) -> TCMMON_CTRL0 {
        unsafe { <TCMMON_CTRL0>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - need_des"]
    #[inline(always)]
    pub const fn psrammon_ctrl0(self) -> PSRAMMON_CTRL0 {
        unsafe { <PSRAMMON_CTRL0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - need_des"]
    #[inline(always)]
    pub const fn rom_ctrl0(self) -> ROM_CTRL0 {
        unsafe { <ROM_CTRL0>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - need_des"]
    #[inline(always)]
    pub const fn cache_ctrl0(self) -> CACHE_CTRL0 {
        unsafe { <CACHE_CTRL0>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - need_des"]
    #[inline(always)]
    pub const fn icm_ctrl0(self) -> ICM_CTRL0 {
        unsafe { <ICM_CTRL0>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - need_des"]
    #[inline(always)]
    pub const fn modem_ctrl0(self) -> MODEM_CTRL0 {
        unsafe { <MODEM_CTRL0>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - need_des"]
    #[inline(always)]
    pub const fn misc_ctrl0(self) -> MISC_CTRL0 {
        unsafe { <MISC_CTRL0>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - need_des"]
    #[inline(always)]
    pub const fn busmon_ctrl0(self) -> BUSMON_CTRL0 {
        unsafe { <BUSMON_CTRL0>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - need_des"]
    #[inline(always)]
    pub const fn remove_tmp0(self) -> REMOVE_TMP0 {
        unsafe { <REMOVE_TMP0>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - need_des"]
    #[inline(always)]
    pub const fn pvt0_ctrl0(self) -> PVT0_CTRL0 {
        unsafe { <PVT0_CTRL0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - need_des"]
    #[inline(always)]
    pub const fn pvt0_peri_ctrl0(self) -> PVT0_PERI_CTRL0 {
        unsafe { <PVT0_PERI_CTRL0>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - need_des"]
    #[inline(always)]
    pub const fn crypto_ctrl0(self) -> CRYPTO_CTRL0 {
        unsafe { <CRYPTO_CTRL0>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - need_des"]
    #[inline(always)]
    pub const fn key_manager_ctrl0(self) -> KEY_MANAGER_CTRL0 {
        unsafe { <KEY_MANAGER_CTRL0>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - need_des"]
    #[inline(always)]
    pub const fn dpa_ctrl0(self) -> DPA_CTRL0 {
        unsafe { <DPA_CTRL0>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - need_des"]
    #[inline(always)]
    pub const fn flash_ctrl0(self) -> FLASH_CTRL0 {
        unsafe { <FLASH_CTRL0>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - need_des"]
    #[inline(always)]
    pub const fn psram_ctrl0(self) -> PSRAM_CTRL0 {
        unsafe { <PSRAM_CTRL0>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - need_des"]
    #[inline(always)]
    pub const fn gpspi2_ctrl0(self) -> GPSPI2_CTRL0 {
        unsafe { <GPSPI2_CTRL0>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - need_des"]
    #[inline(always)]
    pub const fn gpspi3_ctrl0(self) -> GPSPI3_CTRL0 {
        unsafe { <GPSPI3_CTRL0>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - need_des"]
    #[inline(always)]
    pub const fn gdma_ctrl0(self) -> GDMA_CTRL0 {
        unsafe { <GDMA_CTRL0>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - need_des"]
    #[inline(always)]
    pub const fn axi_pdma_ctrl0(self) -> AXI_PDMA_CTRL0 {
        unsafe { <AXI_PDMA_CTRL0>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - need_des"]
    #[inline(always)]
    pub const fn ahb_pdma_ctrl0(self) -> AHB_PDMA_CTRL0 {
        unsafe { <AHB_PDMA_CTRL0>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - need_des"]
    #[inline(always)]
    pub const fn regdma_ctrl0(self) -> REGDMA_CTRL0 {
        unsafe { <REGDMA_CTRL0>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - need_des"]
    #[inline(always)]
    pub const fn uhci_ctrl0(self) -> UHCI_CTRL0 {
        unsafe { <UHCI_CTRL0>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88..0x98 - need_des"]
    #[inline(always)]
    pub const fn uart_ctrl0(self, n: usize) -> UART_CTRL0 {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <UART_CTRL0>::from_ptr(self.ptr.wrapping_add(136 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x88..0x98 - need_des"]
    #[inline(always)]
    pub fn uart_ctrl0_iter(self) -> crate::ArrayIter<UART_CTRL0> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(136), 4, 4) }
    }
    #[doc = "0x98 - need_des"]
    #[inline(always)]
    pub const fn parlio_ctrl0(self) -> PARLIO_CTRL0 {
        unsafe { <PARLIO_CTRL0>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - need_des"]
    #[inline(always)]
    pub const fn parlio_rx_ctrl0(self) -> PARLIO_RX_CTRL0 {
        unsafe { <PARLIO_RX_CTRL0>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - need_des"]
    #[inline(always)]
    pub const fn parlio_tx_ctrl0(self) -> PARLIO_TX_CTRL0 {
        unsafe { <PARLIO_TX_CTRL0>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - need_des"]
    #[inline(always)]
    pub const fn bitscrambler_ctrl0(self) -> BITSCRAMBLER_CTRL0 {
        unsafe { <BITSCRAMBLER_CTRL0>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - need_des"]
    #[inline(always)]
    pub const fn etm_ctrl0(self) -> ETM_CTRL0 {
        unsafe { <ETM_CTRL0>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - need_des"]
    #[inline(always)]
    pub const fn usb_otghs_ctrl0(self) -> USB_OTGHS_CTRL0 {
        unsafe { <USB_OTGHS_CTRL0>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - need_des"]
    #[inline(always)]
    pub const fn dma2d_ctrl0(self) -> DMA2D_CTRL0 {
        unsafe { <DMA2D_CTRL0>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - need_des"]
    #[inline(always)]
    pub const fn ppa_ctrl0(self) -> PPA_CTRL0 {
        unsafe { <PPA_CTRL0>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - need_des"]
    #[inline(always)]
    pub const fn jpeg_ctrl0(self) -> JPEG_CTRL0 {
        unsafe { <JPEG_CTRL0>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - need_des"]
    #[inline(always)]
    pub const fn rmt_ctrl0(self) -> RMT_CTRL0 {
        unsafe { <RMT_CTRL0>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - need_des"]
    #[inline(always)]
    pub const fn sdio_host_ctrl0(self) -> SDIO_HOST_CTRL0 {
        unsafe { <SDIO_HOST_CTRL0>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - need_des"]
    #[inline(always)]
    pub const fn sdio_host_func_ctrl0(self) -> SDIO_HOST_FUNC_CTRL0 {
        unsafe { <SDIO_HOST_FUNC_CTRL0>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - need_des"]
    #[inline(always)]
    pub const fn emac_ctrl0(self) -> EMAC_CTRL0 {
        unsafe { <EMAC_CTRL0>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - need_des"]
    #[inline(always)]
    pub const fn dsi_ctrl0(self) -> DSI_CTRL0 {
        unsafe { <DSI_CTRL0>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - need_des"]
    #[inline(always)]
    pub const fn dsi_phy_ctrl0(self) -> DSI_PHY_CTRL0 {
        unsafe { <DSI_PHY_CTRL0>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - need_des"]
    #[inline(always)]
    pub const fn dsi_dpi_ctrl0(self) -> DSI_DPI_CTRL0 {
        unsafe { <DSI_DPI_CTRL0>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - need_des"]
    #[inline(always)]
    pub const fn mspi_pad_ctrl0(self) -> MSPI_PAD_CTRL0 {
        unsafe { <MSPI_PAD_CTRL0>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc..0xe4 - need_des"]
    #[inline(always)]
    pub const fn i2c_ctrl0(self, n: usize) -> I2C_CTRL0 {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <I2C_CTRL0>::from_ptr(self.ptr.wrapping_add(220 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xdc..0xe4 - need_des"]
    #[inline(always)]
    pub fn i2c_ctrl0_iter(self) -> crate::ArrayIter<I2C_CTRL0> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(220), 4, 2) }
    }
    #[doc = "0xe4 - need_des"]
    #[inline(always)]
    pub const fn i2s0_ctrl0(self) -> I2S0_CTRL0 {
        unsafe { <I2S0_CTRL0>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - need_des"]
    #[inline(always)]
    pub const fn i2s0_rx_ctrl0(self) -> I2S0_RX_CTRL0 {
        unsafe { <I2S0_RX_CTRL0>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - need_des"]
    #[inline(always)]
    pub const fn i2s0_rx_div_ctrl0(self) -> I2S0_RX_DIV_CTRL0 {
        unsafe { <I2S0_RX_DIV_CTRL0>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - need_des"]
    #[inline(always)]
    pub const fn i2s0_tx_ctrl0(self) -> I2S0_TX_CTRL0 {
        unsafe { <I2S0_TX_CTRL0>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - need_des"]
    #[inline(always)]
    pub const fn i2s0_tx_div_ctrl0(self) -> I2S0_TX_DIV_CTRL0 {
        unsafe { <I2S0_TX_DIV_CTRL0>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - need_des"]
    #[inline(always)]
    pub const fn i2s1_ctrl0(self) -> I2S1_CTRL0 {
        unsafe { <I2S1_CTRL0>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - need_des"]
    #[inline(always)]
    pub const fn i2s1_rx_ctrl0(self) -> I2S1_RX_CTRL0 {
        unsafe { <I2S1_RX_CTRL0>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - need_des"]
    #[inline(always)]
    pub const fn i2s1_rx_div_ctrl0(self) -> I2S1_RX_DIV_CTRL0 {
        unsafe { <I2S1_RX_DIV_CTRL0>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - need_des"]
    #[inline(always)]
    pub const fn i2s1_tx_ctrl0(self) -> I2S1_TX_CTRL0 {
        unsafe { <I2S1_TX_CTRL0>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - need_des"]
    #[inline(always)]
    pub const fn i2s1_tx_div_ctrl0(self) -> I2S1_TX_DIV_CTRL0 {
        unsafe { <I2S1_TX_DIV_CTRL0>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - need_des"]
    #[inline(always)]
    pub const fn twai0_ctrl0(self) -> TWAI0_CTRL0 {
        unsafe { <TWAI0_CTRL0>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - need_des"]
    #[inline(always)]
    pub const fn twai1_ctrl0(self) -> TWAI1_CTRL0 {
        unsafe { <TWAI1_CTRL0>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - need_des"]
    #[inline(always)]
    pub const fn timergrp0_ctrl0(self) -> TIMERGRP0_CTRL0 {
        unsafe { <TIMERGRP0_CTRL0>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - need_des"]
    #[inline(always)]
    pub const fn timergrp0_tgrt_ctrl0(self) -> TIMERGRP0_TGRT_CTRL0 {
        unsafe { <TIMERGRP0_TGRT_CTRL0>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - need_des"]
    #[inline(always)]
    pub const fn timergrp1_ctrl0(self) -> TIMERGRP1_CTRL0 {
        unsafe { <TIMERGRP1_CTRL0>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - need_des"]
    #[inline(always)]
    pub const fn systimer_ctrl0(self) -> SYSTIMER_CTRL0 {
        unsafe { <SYSTIMER_CTRL0>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - need_des"]
    #[inline(always)]
    pub const fn mcpwm0_ctrl0(self) -> MCPWM0_CTRL0 {
        unsafe { <MCPWM0_CTRL0>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - need_des"]
    #[inline(always)]
    pub const fn mcpwm1_ctrl0(self) -> MCPWM1_CTRL0 {
        unsafe { <MCPWM1_CTRL0>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - need_des"]
    #[inline(always)]
    pub const fn mcpwm2_ctrl0(self) -> MCPWM2_CTRL0 {
        unsafe { <MCPWM2_CTRL0>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - need_des"]
    #[inline(always)]
    pub const fn mcpwm3_ctrl0(self) -> MCPWM3_CTRL0 {
        unsafe { <MCPWM3_CTRL0>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - need_des"]
    #[inline(always)]
    pub const fn intrmtx_ctrl0(self) -> INTRMTX_CTRL0 {
        unsafe { <INTRMTX_CTRL0>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - need_des"]
    #[inline(always)]
    pub const fn pcnt_ctrl0(self) -> PCNT_CTRL0 {
        unsafe { <PCNT_CTRL0>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x144 - need_des"]
    #[inline(always)]
    pub const fn usb_device_ctrl0(self) -> USB_DEVICE_CTRL0 {
        unsafe { <USB_DEVICE_CTRL0>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - need_des"]
    #[inline(always)]
    pub const fn ledc_ctrl0(self) -> LEDC_CTRL0 {
        unsafe { <LEDC_CTRL0>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - need_des"]
    #[inline(always)]
    pub const fn lcdcam_ctrl0(self) -> LCDCAM_CTRL0 {
        unsafe { <LCDCAM_CTRL0>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - need_des"]
    #[inline(always)]
    pub const fn lcdcam_lcd_ctrl0(self) -> LCDCAM_LCD_CTRL0 {
        unsafe { <LCDCAM_LCD_CTRL0>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - need_des"]
    #[inline(always)]
    pub const fn lcdcam_lcdcam_ctrl0(self) -> LCDCAM_LCDCAM_CTRL0 {
        unsafe { <LCDCAM_LCDCAM_CTRL0>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - need_des"]
    #[inline(always)]
    pub const fn lcdcam_cam_ctrl0(self) -> LCDCAM_CAM_CTRL0 {
        unsafe { <LCDCAM_CAM_CTRL0>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - need_des"]
    #[inline(always)]
    pub const fn iomux_ctrl0(self) -> IOMUX_CTRL0 {
        unsafe { <IOMUX_CTRL0>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - need_des"]
    #[inline(always)]
    pub const fn hpwdt_core0_rst_ctrl0(self) -> HPWDT_CORE0_RST_CTRL0 {
        unsafe { <HPWDT_CORE0_RST_CTRL0>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - need_des"]
    #[inline(always)]
    pub const fn hpwdt_core1_rst_ctrl0(self) -> HPWDT_CORE1_RST_CTRL0 {
        unsafe { <HPWDT_CORE1_RST_CTRL0>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - CPU Source Frequency"]
    #[inline(always)]
    pub const fn cpu_src_freq0(self) -> CPU_SRC_FREQ0 {
        unsafe { <CPU_SRC_FREQ0>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - CPU Clock Status"]
    #[inline(always)]
    pub const fn cpu_clk_status0(self) -> CPU_CLK_STATUS0 {
        unsafe { <CPU_CLK_STATUS0>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - need_des"]
    #[inline(always)]
    pub const fn hpcore_wdt_reset_source0(self) -> HPCORE_WDT_RESET_SOURCE0 {
        unsafe { <HPCORE_WDT_RESET_SOURCE0>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - need_des"]
    #[inline(always)]
    pub const fn ana_pll_ctrl0(self) -> ANA_PLL_CTRL0 {
        unsafe { <ANA_PLL_CTRL0>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - need_des"]
    #[inline(always)]
    pub const fn ref_500m_ctrl0(self) -> REF_500M_CTRL0 {
        unsafe { <REF_500M_CTRL0>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - need_des"]
    #[inline(always)]
    pub const fn ref_240m_ctrl0(self) -> REF_240M_CTRL0 {
        unsafe { <REF_240M_CTRL0>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - need_des"]
    #[inline(always)]
    pub const fn ref_160m_ctrl0(self) -> REF_160M_CTRL0 {
        unsafe { <REF_160M_CTRL0>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - need_des"]
    #[inline(always)]
    pub const fn ref_120m_ctrl0(self) -> REF_120M_CTRL0 {
        unsafe { <REF_120M_CTRL0>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - need_des"]
    #[inline(always)]
    pub const fn ref_80m_ctrl0(self) -> REF_80M_CTRL0 {
        unsafe { <REF_80M_CTRL0>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - need_des"]
    #[inline(always)]
    pub const fn ref_60m_ctrl0(self) -> REF_60M_CTRL0 {
        unsafe { <REF_60M_CTRL0>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - need_des"]
    #[inline(always)]
    pub const fn ref_20m_ctrl0(self) -> REF_20M_CTRL0 {
        unsafe { <REF_20M_CTRL0>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - need_des"]
    #[inline(always)]
    pub const fn ref_50m_ctrl0(self) -> REF_50M_CTRL0 {
        unsafe { <REF_50M_CTRL0>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - need_des"]
    #[inline(always)]
    pub const fn ref_25m_ctrl0(self) -> REF_25M_CTRL0 {
        unsafe { <REF_25M_CTRL0>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - need_des"]
    #[inline(always)]
    pub const fn tm_clk_ctrl0(self) -> TM_CLK_CTRL0 {
        unsafe { <TM_CLK_CTRL0>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - need_des"]
    #[inline(always)]
    pub const fn dbg0_clk_ctrl0(self) -> DBG0_CLK_CTRL0 {
        unsafe { <DBG0_CLK_CTRL0>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a4 - need_des"]
    #[inline(always)]
    pub const fn dbg1_clk_ctrl0(self) -> DBG1_CLK_CTRL0 {
        unsafe { <DBG1_CLK_CTRL0>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1a8 - need_des"]
    #[inline(always)]
    pub const fn dbg2_clk_ctrl0(self) -> DBG2_CLK_CTRL0 {
        unsafe { <DBG2_CLK_CTRL0>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - need_des"]
    #[inline(always)]
    pub const fn lp_clk_ctrl0(self) -> LP_CLK_CTRL0 {
        unsafe { <LP_CLK_CTRL0>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x1b0 - need_des"]
    #[inline(always)]
    pub const fn ahb_asrc_ctrl0(self) -> AHB_ASRC_CTRL0 {
        unsafe { <AHB_ASRC_CTRL0>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x1b4 - need_des"]
    #[inline(always)]
    pub const fn cordic_ctrl0(self) -> CORDIC_CTRL0 {
        unsafe { <CORDIC_CTRL0>::from_ptr(self.ptr.wrapping_add(436).cast()) }
    }
    #[doc = "0x1b8 - need_des"]
    #[inline(always)]
    pub const fn zero_det_ctrl0(self) -> ZERO_DET_CTRL0 {
        unsafe { <ZERO_DET_CTRL0>::from_ptr(self.ptr.wrapping_add(440).cast()) }
    }
    #[doc = "0x1bc - need_des"]
    #[inline(always)]
    pub const fn cordic_ctrl1(self) -> CORDIC_CTRL1 {
        unsafe { <CORDIC_CTRL1>::from_ptr(self.ptr.wrapping_add(444).cast()) }
    }
    #[doc = "0x1c8 - need_des"]
    #[inline(always)]
    pub const fn clk_pwr_decrease(self) -> CLK_PWR_DECREASE {
        unsafe { <CLK_PWR_DECREASE>::from_ptr(self.ptr.wrapping_add(456).cast()) }
    }
    #[doc = "0x1cc - need_des"]
    #[inline(always)]
    pub const fn cnnt_iomux_ctrl0(self) -> CNNT_IOMUX_CTRL0 {
        unsafe { <CNNT_IOMUX_CTRL0>::from_ptr(self.ptr.wrapping_add(460).cast()) }
    }
    #[doc = "0x1d0 - need_des"]
    #[inline(always)]
    pub const fn hp_i2cmst_ctrl0(self) -> HP_I2CMST_CTRL0 {
        unsafe { <HP_I2CMST_CTRL0>::from_ptr(self.ptr.wrapping_add(464).cast()) }
    }
    #[doc = "0x1d4 - need_des"]
    #[inline(always)]
    pub const fn axi_perf_mon_ctrl0(self) -> AXI_PERF_MON_CTRL0 {
        unsafe { <AXI_PERF_MON_CTRL0>::from_ptr(self.ptr.wrapping_add(468).cast()) }
    }
    #[doc = "0x1d8 - need_des"]
    #[inline(always)]
    pub const fn cnnt_sysreg_ctrl0(self) -> CNNT_SYSREG_CTRL0 {
        unsafe { <CNNT_SYSREG_CTRL0>::from_ptr(self.ptr.wrapping_add(472).cast()) }
    }
    #[doc = "0x1dc - need_des"]
    #[inline(always)]
    pub const fn hp_alive_sysreg_ctrl0(self) -> HP_ALIVE_SYSREG_CTRL0 {
        unsafe { <HP_ALIVE_SYSREG_CTRL0>::from_ptr(self.ptr.wrapping_add(476).cast()) }
    }
    #[doc = "0x1e0 - MODEM_APB configuration register"]
    #[inline(always)]
    pub const fn modem_conf(self) -> MODEM_CONF {
        unsafe { <MODEM_CONF>::from_ptr(self.ptr.wrapping_add(480).cast()) }
    }
    #[doc = "0x1e4 - xxxx"]
    #[inline(always)]
    pub const fn adc_dac_inv_phase_conf(self) -> ADC_DAC_INV_PHASE_CONF {
        unsafe { <ADC_DAC_INV_PHASE_CONF>::from_ptr(self.ptr.wrapping_add(484).cast()) }
    }
    #[doc = "0x1e8 - xxxx"]
    #[inline(always)]
    pub const fn pwdet_sar_clk_conf(self) -> PWDET_SAR_CLK_CONF {
        unsafe { <PWDET_SAR_CLK_CONF>::from_ptr(self.ptr.wrapping_add(488).cast()) }
    }
    #[doc = "0x1ec - need_des"]
    #[inline(always)]
    pub const fn pad_bist_sdio(self) -> PAD_BIST_SDIO {
        unsafe { <PAD_BIST_SDIO>::from_ptr(self.ptr.wrapping_add(492).cast()) }
    }
    #[doc = "0x1f0 - need_des"]
    #[inline(always)]
    pub const fn pad_bist_gmac0(self) -> PAD_BIST_GMAC0 {
        unsafe { <PAD_BIST_GMAC0>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f4 - need_des"]
    #[inline(always)]
    pub const fn pad_bist_gmac1(self) -> PAD_BIST_GMAC1 {
        unsafe { <PAD_BIST_GMAC1>::from_ptr(self.ptr.wrapping_add(500).cast()) }
    }
    #[doc = "0x1f8 - need_des"]
    #[inline(always)]
    pub const fn clk_en0(self) -> CLK_EN0 {
        unsafe { <CLK_EN0>::from_ptr(self.ptr.wrapping_add(504).cast()) }
    }
    #[doc = "0x1fc - need_des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](soc_clk_sel::R), [`W`](soc_clk_sel::W)."]
pub type SOC_CLK_SEL = crate::Reg<soc_clk_sel::SOC_CLK_SEL_SPEC>;
#[doc = "need_des"]
pub mod soc_clk_sel;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](cpu_freq_ctrl0::R), [`W`](cpu_freq_ctrl0::W)."]
pub type CPU_FREQ_CTRL0 = crate::Reg<cpu_freq_ctrl0::CPU_FREQ_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod cpu_freq_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](mem_freq_ctrl0::R), [`W`](mem_freq_ctrl0::W)."]
pub type MEM_FREQ_CTRL0 = crate::Reg<mem_freq_ctrl0::MEM_FREQ_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod mem_freq_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x02`. Fields: [`R`](sys_freq_ctrl0::R), [`W`](sys_freq_ctrl0::W)."]
pub type SYS_FREQ_CTRL0 = crate::Reg<sys_freq_ctrl0::SYS_FREQ_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod sys_freq_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](apb_freq_ctrl0::R), [`W`](apb_freq_ctrl0::W)."]
pub type APB_FREQ_CTRL0 = crate::Reg<apb_freq_ctrl0::APB_FREQ_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod apb_freq_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](root_clk_ctrl0::R), [`W`](root_clk_ctrl0::W)."]
pub type ROOT_CLK_CTRL0 = crate::Reg<root_clk_ctrl0::ROOT_CLK_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod root_clk_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](cpu_wfi_delay_ctrl0::R), [`W`](cpu_wfi_delay_ctrl0::W)."]
pub type CPU_WFI_DELAY_CTRL0 = crate::Reg<cpu_wfi_delay_ctrl0::CPU_WFI_DELAY_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod cpu_wfi_delay_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x03`. Fields: [`R`](hpcore0_ctrl0::R), [`W`](hpcore0_ctrl0::W)."]
pub type HPCORE0_CTRL0 = crate::Reg<hpcore0_ctrl0::HPCORE0_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod hpcore0_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x04`. Fields: [`R`](hpcore1_ctrl0::R), [`W`](hpcore1_ctrl0::W)."]
pub type HPCORE1_CTRL0 = crate::Reg<hpcore1_ctrl0::HPCORE1_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod hpcore1_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x03`. Fields: [`R`](trace_ctrl0::R), [`W`](trace_ctrl0::W)."]
pub type TRACE_CTRL0 = crate::Reg<trace_ctrl0::TRACE_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod trace_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x03`. Fields: [`R`](tcm_ctrl0::R), [`W`](tcm_ctrl0::W)."]
pub type TCM_CTRL0 = crate::Reg<tcm_ctrl0::TCM_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod tcm_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](tcmmon_ctrl0::R), [`W`](tcmmon_ctrl0::W)."]
pub type TCMMON_CTRL0 = crate::Reg<tcmmon_ctrl0::TCMMON_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod tcmmon_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](psrammon_ctrl0::R), [`W`](psrammon_ctrl0::W)."]
pub type PSRAMMON_CTRL0 = crate::Reg<psrammon_ctrl0::PSRAMMON_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod psrammon_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](rom_ctrl0::R), [`W`](rom_ctrl0::W)."]
pub type ROM_CTRL0 = crate::Reg<rom_ctrl0::ROM_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod rom_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0001_5249`. Fields: [`R`](cache_ctrl0::R), [`W`](cache_ctrl0::W)."]
pub type CACHE_CTRL0 = crate::Reg<cache_ctrl0::CACHE_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod cache_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0f`. Fields: [`R`](icm_ctrl0::R), [`W`](icm_ctrl0::W)."]
pub type ICM_CTRL0 = crate::Reg<icm_ctrl0::ICM_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod icm_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](modem_ctrl0::R), [`W`](modem_ctrl0::W)."]
pub type MODEM_CTRL0 = crate::Reg<modem_ctrl0::MODEM_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod modem_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0f`. Fields: [`R`](misc_ctrl0::R), [`W`](misc_ctrl0::W)."]
pub type MISC_CTRL0 = crate::Reg<misc_ctrl0::MISC_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod misc_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](busmon_ctrl0::R), [`W`](busmon_ctrl0::W)."]
pub type BUSMON_CTRL0 = crate::Reg<busmon_ctrl0::BUSMON_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod busmon_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](remove_tmp0::R), [`W`](remove_tmp0::W)."]
pub type REMOVE_TMP0 = crate::Reg<remove_tmp0::REMOVE_TMP0_SPEC>;
#[doc = "need_des"]
pub mod remove_tmp0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pvt0_ctrl0::R), [`W`](pvt0_ctrl0::W)."]
pub type PVT0_CTRL0 = crate::Reg<pvt0_ctrl0::PVT0_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod pvt0_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pvt0_peri_ctrl0::R), [`W`](pvt0_peri_ctrl0::W)."]
pub type PVT0_PERI_CTRL0 = crate::Reg<pvt0_peri_ctrl0::PVT0_PERI_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod pvt0_peri_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0041_5555`. Fields: [`R`](crypto_ctrl0::R), [`W`](crypto_ctrl0::W)."]
pub type CRYPTO_CTRL0 = crate::Reg<crypto_ctrl0::CRYPTO_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod crypto_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x05`. Fields: [`R`](key_manager_ctrl0::R), [`W`](key_manager_ctrl0::W)."]
pub type KEY_MANAGER_CTRL0 = crate::Reg<key_manager_ctrl0::KEY_MANAGER_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod key_manager_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](dpa_ctrl0::R), [`W`](dpa_ctrl0::W)."]
pub type DPA_CTRL0 = crate::Reg<dpa_ctrl0::DPA_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod dpa_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0781`. Fields: [`R`](flash_ctrl0::R), [`W`](flash_ctrl0::W)."]
pub type FLASH_CTRL0 = crate::Reg<flash_ctrl0::FLASH_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod flash_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0181`. Fields: [`R`](psram_ctrl0::R), [`W`](psram_ctrl0::W)."]
pub type PSRAM_CTRL0 = crate::Reg<psram_ctrl0::PSRAM_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod psram_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0080_0043`. Fields: [`R`](gpspi2_ctrl0::R), [`W`](gpspi2_ctrl0::W)."]
pub type GPSPI2_CTRL0 = crate::Reg<gpspi2_ctrl0::GPSPI2_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod gpspi2_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0080_0043`. Fields: [`R`](gpspi3_ctrl0::R), [`W`](gpspi3_ctrl0::W)."]
pub type GPSPI3_CTRL0 = crate::Reg<gpspi3_ctrl0::GPSPI3_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod gpspi3_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](gdma_ctrl0::R), [`W`](gdma_ctrl0::W)."]
pub type GDMA_CTRL0 = crate::Reg<gdma_ctrl0::GDMA_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod gdma_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](axi_pdma_ctrl0::R), [`W`](axi_pdma_ctrl0::W)."]
pub type AXI_PDMA_CTRL0 = crate::Reg<axi_pdma_ctrl0::AXI_PDMA_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod axi_pdma_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](ahb_pdma_ctrl0::R), [`W`](ahb_pdma_ctrl0::W)."]
pub type AHB_PDMA_CTRL0 = crate::Reg<ahb_pdma_ctrl0::AHB_PDMA_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod ahb_pdma_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](regdma_ctrl0::R), [`W`](regdma_ctrl0::W)."]
pub type REGDMA_CTRL0 = crate::Reg<regdma_ctrl0::REGDMA_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod regdma_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](uhci_ctrl0::R), [`W`](uhci_ctrl0::W)."]
pub type UHCI_CTRL0 = crate::Reg<uhci_ctrl0::UHCI_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod uhci_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x83`. Fields: [`R`](uart_ctrl0::R), [`W`](uart_ctrl0::W)."]
pub type UART_CTRL0 = crate::Reg<uart_ctrl0::UART_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod uart_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](parlio_ctrl0::R), [`W`](parlio_ctrl0::W)."]
pub type PARLIO_CTRL0 = crate::Reg<parlio_ctrl0::PARLIO_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod parlio_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](parlio_rx_ctrl0::R), [`W`](parlio_rx_ctrl0::W)."]
pub type PARLIO_RX_CTRL0 = crate::Reg<parlio_rx_ctrl0::PARLIO_RX_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod parlio_rx_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](parlio_tx_ctrl0::R), [`W`](parlio_tx_ctrl0::W)."]
pub type PARLIO_TX_CTRL0 = crate::Reg<parlio_tx_ctrl0::PARLIO_TX_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod parlio_tx_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](bitscrambler_ctrl0::R), [`W`](bitscrambler_ctrl0::W)."]
pub type BITSCRAMBLER_CTRL0 = crate::Reg<bitscrambler_ctrl0::BITSCRAMBLER_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod bitscrambler_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x40`. Fields: [`R`](etm_ctrl0::R), [`W`](etm_ctrl0::W)."]
pub type ETM_CTRL0 = crate::Reg<etm_ctrl0::ETM_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod etm_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](usb_otghs_ctrl0::R), [`W`](usb_otghs_ctrl0::W)."]
pub type USB_OTGHS_CTRL0 = crate::Reg<usb_otghs_ctrl0::USB_OTGHS_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod usb_otghs_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](dma2d_ctrl0::R), [`W`](dma2d_ctrl0::W)."]
pub type DMA2D_CTRL0 = crate::Reg<dma2d_ctrl0::DMA2D_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod dma2d_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](ppa_ctrl0::R), [`W`](ppa_ctrl0::W)."]
pub type PPA_CTRL0 = crate::Reg<ppa_ctrl0::PPA_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod ppa_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](jpeg_ctrl0::R), [`W`](jpeg_ctrl0::W)."]
pub type JPEG_CTRL0 = crate::Reg<jpeg_ctrl0::JPEG_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod jpeg_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](rmt_ctrl0::R), [`W`](rmt_ctrl0::W)."]
pub type RMT_CTRL0 = crate::Reg<rmt_ctrl0::RMT_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod rmt_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](sdio_host_ctrl0::R), [`W`](sdio_host_ctrl0::W)."]
pub type SDIO_HOST_CTRL0 = crate::Reg<sdio_host_ctrl0::SDIO_HOST_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod sdio_host_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](sdio_host_func_ctrl0::R), [`W`](sdio_host_func_ctrl0::W)."]
pub type SDIO_HOST_FUNC_CTRL0 = crate::Reg<sdio_host_func_ctrl0::SDIO_HOST_FUNC_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod sdio_host_func_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](emac_ctrl0::R), [`W`](emac_ctrl0::W)."]
pub type EMAC_CTRL0 = crate::Reg<emac_ctrl0::EMAC_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod emac_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](dsi_ctrl0::R), [`W`](dsi_ctrl0::W)."]
pub type DSI_CTRL0 = crate::Reg<dsi_ctrl0::DSI_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod dsi_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](dsi_phy_ctrl0::R), [`W`](dsi_phy_ctrl0::W)."]
pub type DSI_PHY_CTRL0 = crate::Reg<dsi_phy_ctrl0::DSI_PHY_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod dsi_phy_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](dsi_dpi_ctrl0::R), [`W`](dsi_dpi_ctrl0::W)."]
pub type DSI_DPI_CTRL0 = crate::Reg<dsi_dpi_ctrl0::DSI_DPI_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod dsi_dpi_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](mspi_pad_ctrl0::R), [`W`](mspi_pad_ctrl0::W)."]
pub type MSPI_PAD_CTRL0 = crate::Reg<mspi_pad_ctrl0::MSPI_PAD_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod mspi_pad_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](i2c_ctrl0::R), [`W`](i2c_ctrl0::W)."]
pub type I2C_CTRL0 = crate::Reg<i2c_ctrl0::I2C_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod i2c_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](i2s0_ctrl0::R), [`W`](i2s0_ctrl0::W)."]
pub type I2S0_CTRL0 = crate::Reg<i2s0_ctrl0::I2S0_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod i2s0_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](i2s0_rx_ctrl0::R), [`W`](i2s0_rx_ctrl0::W)."]
pub type I2S0_RX_CTRL0 = crate::Reg<i2s0_rx_ctrl0::I2S0_RX_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod i2s0_rx_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](i2s0_rx_div_ctrl0::R), [`W`](i2s0_rx_div_ctrl0::W)."]
pub type I2S0_RX_DIV_CTRL0 = crate::Reg<i2s0_rx_div_ctrl0::I2S0_RX_DIV_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod i2s0_rx_div_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](i2s0_tx_ctrl0::R), [`W`](i2s0_tx_ctrl0::W)."]
pub type I2S0_TX_CTRL0 = crate::Reg<i2s0_tx_ctrl0::I2S0_TX_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod i2s0_tx_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](i2s0_tx_div_ctrl0::R), [`W`](i2s0_tx_div_ctrl0::W)."]
pub type I2S0_TX_DIV_CTRL0 = crate::Reg<i2s0_tx_div_ctrl0::I2S0_TX_DIV_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod i2s0_tx_div_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](i2s1_ctrl0::R), [`W`](i2s1_ctrl0::W)."]
pub type I2S1_CTRL0 = crate::Reg<i2s1_ctrl0::I2S1_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod i2s1_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](i2s1_rx_ctrl0::R), [`W`](i2s1_rx_ctrl0::W)."]
pub type I2S1_RX_CTRL0 = crate::Reg<i2s1_rx_ctrl0::I2S1_RX_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod i2s1_rx_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](i2s1_rx_div_ctrl0::R), [`W`](i2s1_rx_div_ctrl0::W)."]
pub type I2S1_RX_DIV_CTRL0 = crate::Reg<i2s1_rx_div_ctrl0::I2S1_RX_DIV_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod i2s1_rx_div_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](i2s1_tx_ctrl0::R), [`W`](i2s1_tx_ctrl0::W)."]
pub type I2S1_TX_CTRL0 = crate::Reg<i2s1_tx_ctrl0::I2S1_TX_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod i2s1_tx_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](i2s1_tx_div_ctrl0::R), [`W`](i2s1_tx_div_ctrl0::W)."]
pub type I2S1_TX_DIV_CTRL0 = crate::Reg<i2s1_tx_div_ctrl0::I2S1_TX_DIV_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod i2s1_tx_div_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](twai0_ctrl0::R), [`W`](twai0_ctrl0::W)."]
pub type TWAI0_CTRL0 = crate::Reg<twai0_ctrl0::TWAI0_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod twai0_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](twai1_ctrl0::R), [`W`](twai1_ctrl0::W)."]
pub type TWAI1_CTRL0 = crate::Reg<twai1_ctrl0::TWAI1_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod twai1_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0921`. Fields: [`R`](timergrp0_ctrl0::R), [`W`](timergrp0_ctrl0::W)."]
pub type TIMERGRP0_CTRL0 = crate::Reg<timergrp0_ctrl0::TIMERGRP0_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod timergrp0_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x11`. Fields: [`R`](timergrp0_tgrt_ctrl0::R), [`W`](timergrp0_tgrt_ctrl0::W)."]
pub type TIMERGRP0_TGRT_CTRL0 = crate::Reg<timergrp0_tgrt_ctrl0::TIMERGRP0_TGRT_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod timergrp0_tgrt_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0921`. Fields: [`R`](timergrp1_ctrl0::R), [`W`](timergrp1_ctrl0::W)."]
pub type TIMERGRP1_CTRL0 = crate::Reg<timergrp1_ctrl0::TIMERGRP1_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod timergrp1_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](systimer_ctrl0::R), [`W`](systimer_ctrl0::W)."]
pub type SYSTIMER_CTRL0 = crate::Reg<systimer_ctrl0::SYSTIMER_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod systimer_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](mcpwm0_ctrl0::R), [`W`](mcpwm0_ctrl0::W)."]
pub type MCPWM0_CTRL0 = crate::Reg<mcpwm0_ctrl0::MCPWM0_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod mcpwm0_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](mcpwm1_ctrl0::R), [`W`](mcpwm1_ctrl0::W)."]
pub type MCPWM1_CTRL0 = crate::Reg<mcpwm1_ctrl0::MCPWM1_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod mcpwm1_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](mcpwm2_ctrl0::R), [`W`](mcpwm2_ctrl0::W)."]
pub type MCPWM2_CTRL0 = crate::Reg<mcpwm2_ctrl0::MCPWM2_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod mcpwm2_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](mcpwm3_ctrl0::R), [`W`](mcpwm3_ctrl0::W)."]
pub type MCPWM3_CTRL0 = crate::Reg<mcpwm3_ctrl0::MCPWM3_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod mcpwm3_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](intrmtx_ctrl0::R), [`W`](intrmtx_ctrl0::W)."]
pub type INTRMTX_CTRL0 = crate::Reg<intrmtx_ctrl0::INTRMTX_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod intrmtx_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pcnt_ctrl0::R), [`W`](pcnt_ctrl0::W)."]
pub type PCNT_CTRL0 = crate::Reg<pcnt_ctrl0::PCNT_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod pcnt_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](usb_device_ctrl0::R), [`W`](usb_device_ctrl0::W)."]
pub type USB_DEVICE_CTRL0 = crate::Reg<usb_device_ctrl0::USB_DEVICE_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod usb_device_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](ledc_ctrl0::R), [`W`](ledc_ctrl0::W)."]
pub type LEDC_CTRL0 = crate::Reg<ledc_ctrl0::LEDC_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod ledc_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lcdcam_ctrl0::R), [`W`](lcdcam_ctrl0::W)."]
pub type LCDCAM_CTRL0 = crate::Reg<lcdcam_ctrl0::LCDCAM_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod lcdcam_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lcdcam_lcd_ctrl0::R), [`W`](lcdcam_lcd_ctrl0::W)."]
pub type LCDCAM_LCD_CTRL0 = crate::Reg<lcdcam_lcd_ctrl0::LCDCAM_LCD_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod lcdcam_lcd_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lcdcam_lcdcam_ctrl0::R), [`W`](lcdcam_lcdcam_ctrl0::W)."]
pub type LCDCAM_LCDCAM_CTRL0 = crate::Reg<lcdcam_lcdcam_ctrl0::LCDCAM_LCDCAM_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod lcdcam_lcdcam_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lcdcam_cam_ctrl0::R), [`W`](lcdcam_cam_ctrl0::W)."]
pub type LCDCAM_CAM_CTRL0 = crate::Reg<lcdcam_cam_ctrl0::LCDCAM_CAM_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod lcdcam_cam_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x11`. Fields: [`R`](iomux_ctrl0::R), [`W`](iomux_ctrl0::W)."]
pub type IOMUX_CTRL0 = crate::Reg<iomux_ctrl0::IOMUX_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod iomux_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x1011`. Fields: [`R`](hpwdt_core0_rst_ctrl0::R), [`W`](hpwdt_core0_rst_ctrl0::W)."]
pub type HPWDT_CORE0_RST_CTRL0 = crate::Reg<hpwdt_core0_rst_ctrl0::HPWDT_CORE0_RST_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod hpwdt_core0_rst_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x1011`. Fields: [`R`](hpwdt_core1_rst_ctrl0::R), [`W`](hpwdt_core1_rst_ctrl0::W)."]
pub type HPWDT_CORE1_RST_CTRL0 = crate::Reg<hpwdt_core1_rst_ctrl0::HPWDT_CORE1_RST_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod hpwdt_core1_rst_ctrl0;
#[doc = "CPU Source Frequency\n\nRead-only, reset value `0`. Fields: [`R`](cpu_src_freq0::R)."]
pub type CPU_SRC_FREQ0 = crate::Reg<cpu_src_freq0::CPU_SRC_FREQ0_SPEC>;
#[doc = "CPU Source Frequency"]
pub mod cpu_src_freq0;
#[doc = "CPU Clock Status\n\nRead-only, reset value `0`. Fields: [`R`](cpu_clk_status0::R)."]
pub type CPU_CLK_STATUS0 = crate::Reg<cpu_clk_status0::CPU_CLK_STATUS0_SPEC>;
#[doc = "CPU Clock Status"]
pub mod cpu_clk_status0;
#[doc = "need_des\n\nRead-write, reset value `0x02`. Fields: [`R`](hpcore_wdt_reset_source0::R), [`W`](hpcore_wdt_reset_source0::W)."]
pub type HPCORE_WDT_RESET_SOURCE0 =
    crate::Reg<hpcore_wdt_reset_source0::HPCORE_WDT_RESET_SOURCE0_SPEC>;
#[doc = "need_des"]
pub mod hpcore_wdt_reset_source0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](ana_pll_ctrl0::R), [`W`](ana_pll_ctrl0::W)."]
pub type ANA_PLL_CTRL0 = crate::Reg<ana_pll_ctrl0::ANA_PLL_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod ana_pll_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](ref_500m_ctrl0::R), [`W`](ref_500m_ctrl0::W)."]
pub type REF_500M_CTRL0 = crate::Reg<ref_500m_ctrl0::REF_500M_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod ref_500m_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0101`. Fields: [`R`](ref_240m_ctrl0::R), [`W`](ref_240m_ctrl0::W)."]
pub type REF_240M_CTRL0 = crate::Reg<ref_240m_ctrl0::REF_240M_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod ref_240m_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0102`. Fields: [`R`](ref_160m_ctrl0::R), [`W`](ref_160m_ctrl0::W)."]
pub type REF_160M_CTRL0 = crate::Reg<ref_160m_ctrl0::REF_160M_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod ref_160m_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0103`. Fields: [`R`](ref_120m_ctrl0::R), [`W`](ref_120m_ctrl0::W)."]
pub type REF_120M_CTRL0 = crate::Reg<ref_120m_ctrl0::REF_120M_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod ref_120m_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0505`. Fields: [`R`](ref_80m_ctrl0::R), [`W`](ref_80m_ctrl0::W)."]
pub type REF_80M_CTRL0 = crate::Reg<ref_80m_ctrl0::REF_80M_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod ref_80m_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0107`. Fields: [`R`](ref_60m_ctrl0::R), [`W`](ref_60m_ctrl0::W)."]
pub type REF_60M_CTRL0 = crate::Reg<ref_60m_ctrl0::REF_60M_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod ref_60m_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0117`. Fields: [`R`](ref_20m_ctrl0::R), [`W`](ref_20m_ctrl0::W)."]
pub type REF_20M_CTRL0 = crate::Reg<ref_20m_ctrl0::REF_20M_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod ref_20m_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x0105`. Fields: [`R`](ref_50m_ctrl0::R), [`W`](ref_50m_ctrl0::W)."]
pub type REF_50M_CTRL0 = crate::Reg<ref_50m_ctrl0::REF_50M_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod ref_50m_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x010b`. Fields: [`R`](ref_25m_ctrl0::R), [`W`](ref_25m_ctrl0::W)."]
pub type REF_25M_CTRL0 = crate::Reg<ref_25m_ctrl0::REF_25M_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod ref_25m_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](tm_clk_ctrl0::R), [`W`](tm_clk_ctrl0::W)."]
pub type TM_CLK_CTRL0 = crate::Reg<tm_clk_ctrl0::TM_CLK_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod tm_clk_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x03ff`. Fields: [`R`](dbg0_clk_ctrl0::R), [`W`](dbg0_clk_ctrl0::W)."]
pub type DBG0_CLK_CTRL0 = crate::Reg<dbg0_clk_ctrl0::DBG0_CLK_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod dbg0_clk_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x03ff`. Fields: [`R`](dbg1_clk_ctrl0::R), [`W`](dbg1_clk_ctrl0::W)."]
pub type DBG1_CLK_CTRL0 = crate::Reg<dbg1_clk_ctrl0::DBG1_CLK_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod dbg1_clk_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x03ff`. Fields: [`R`](dbg2_clk_ctrl0::R), [`W`](dbg2_clk_ctrl0::W)."]
pub type DBG2_CLK_CTRL0 = crate::Reg<dbg2_clk_ctrl0::DBG2_CLK_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod dbg2_clk_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_clk_ctrl0::R), [`W`](lp_clk_ctrl0::W)."]
pub type LP_CLK_CTRL0 = crate::Reg<lp_clk_ctrl0::LP_CLK_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod lp_clk_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](ahb_asrc_ctrl0::R), [`W`](ahb_asrc_ctrl0::W)."]
pub type AHB_ASRC_CTRL0 = crate::Reg<ahb_asrc_ctrl0::AHB_ASRC_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod ahb_asrc_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](cordic_ctrl0::R), [`W`](cordic_ctrl0::W)."]
pub type CORDIC_CTRL0 = crate::Reg<cordic_ctrl0::CORDIC_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod cordic_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](zero_det_ctrl0::R), [`W`](zero_det_ctrl0::W)."]
pub type ZERO_DET_CTRL0 = crate::Reg<zero_det_ctrl0::ZERO_DET_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod zero_det_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](cordic_ctrl1::R), [`W`](cordic_ctrl1::W)."]
pub type CORDIC_CTRL1 = crate::Reg<cordic_ctrl1::CORDIC_CTRL1_SPEC>;
#[doc = "need_des"]
pub mod cordic_ctrl1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](clk_pwr_decrease::R), [`W`](clk_pwr_decrease::W)."]
pub type CLK_PWR_DECREASE = crate::Reg<clk_pwr_decrease::CLK_PWR_DECREASE_SPEC>;
#[doc = "need_des"]
pub mod clk_pwr_decrease;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](cnnt_iomux_ctrl0::R), [`W`](cnnt_iomux_ctrl0::W)."]
pub type CNNT_IOMUX_CTRL0 = crate::Reg<cnnt_iomux_ctrl0::CNNT_IOMUX_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod cnnt_iomux_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](hp_i2cmst_ctrl0::R), [`W`](hp_i2cmst_ctrl0::W)."]
pub type HP_I2CMST_CTRL0 = crate::Reg<hp_i2cmst_ctrl0::HP_I2CMST_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod hp_i2cmst_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](axi_perf_mon_ctrl0::R), [`W`](axi_perf_mon_ctrl0::W)."]
pub type AXI_PERF_MON_CTRL0 = crate::Reg<axi_perf_mon_ctrl0::AXI_PERF_MON_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod axi_perf_mon_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](cnnt_sysreg_ctrl0::R), [`W`](cnnt_sysreg_ctrl0::W)."]
pub type CNNT_SYSREG_CTRL0 = crate::Reg<cnnt_sysreg_ctrl0::CNNT_SYSREG_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod cnnt_sysreg_ctrl0;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](hp_alive_sysreg_ctrl0::R), [`W`](hp_alive_sysreg_ctrl0::W)."]
pub type HP_ALIVE_SYSREG_CTRL0 = crate::Reg<hp_alive_sysreg_ctrl0::HP_ALIVE_SYSREG_CTRL0_SPEC>;
#[doc = "need_des"]
pub mod hp_alive_sysreg_ctrl0;
#[doc = "MODEM_APB configuration register\n\nRead-write, reset value `0x25`. Fields: [`R`](modem_conf::R), [`W`](modem_conf::W)."]
pub type MODEM_CONF = crate::Reg<modem_conf::MODEM_CONF_SPEC>;
#[doc = "MODEM_APB configuration register"]
pub mod modem_conf;
#[doc = "xxxx\n\nRead-write, reset value `0`. Fields: [`R`](adc_dac_inv_phase_conf::R), [`W`](adc_dac_inv_phase_conf::W)."]
pub type ADC_DAC_INV_PHASE_CONF = crate::Reg<adc_dac_inv_phase_conf::ADC_DAC_INV_PHASE_CONF_SPEC>;
#[doc = "xxxx"]
pub mod adc_dac_inv_phase_conf;
#[doc = "xxxx\n\nRead-write, reset value `0x0107`. Fields: [`R`](pwdet_sar_clk_conf::R), [`W`](pwdet_sar_clk_conf::W)."]
pub type PWDET_SAR_CLK_CONF = crate::Reg<pwdet_sar_clk_conf::PWDET_SAR_CLK_CONF_SPEC>;
#[doc = "xxxx"]
pub mod pwdet_sar_clk_conf;
#[doc = "need_des\n\nRead-write, reset value `0x0c`. Fields: [`R`](pad_bist_sdio::R), [`W`](pad_bist_sdio::W)."]
pub type PAD_BIST_SDIO = crate::Reg<pad_bist_sdio::PAD_BIST_SDIO_SPEC>;
#[doc = "need_des"]
pub mod pad_bist_sdio;
#[doc = "need_des\n\nRead-write, reset value `0x04`. Fields: [`R`](pad_bist_gmac0::R), [`W`](pad_bist_gmac0::W)."]
pub type PAD_BIST_GMAC0 = crate::Reg<pad_bist_gmac0::PAD_BIST_GMAC0_SPEC>;
#[doc = "need_des"]
pub mod pad_bist_gmac0;
#[doc = "need_des\n\nRead-write, reset value `0x04`. Fields: [`R`](pad_bist_gmac1::R), [`W`](pad_bist_gmac1::W)."]
pub type PAD_BIST_GMAC1 = crate::Reg<pad_bist_gmac1::PAD_BIST_GMAC1_SPEC>;
#[doc = "need_des"]
pub mod pad_bist_gmac1;
#[doc = "need_des\n\nRead-write, reset value `0x01`. Fields: [`R`](clk_en0::R), [`W`](clk_en0::W)."]
pub type CLK_EN0 = crate::Reg<clk_en0::CLK_EN0_SPEC>;
#[doc = "need_des"]
pub mod clk_en0;
#[doc = "need_des\n\nRead-write, reset value `0x0250_9110`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "need_des"]
pub mod date;
