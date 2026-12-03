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
    #[doc = "0x00..0x18 - Cluster UART%s, containing UART?_CONF, UART?_SCLK_CONF, UART?_MEM_LP_CTRL"]
    #[inline(always)]
    pub const fn uart(self, n: usize) -> UART {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <UART>::from_ptr(self.ptr.wrapping_add(0 + n * 12).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x18 - Cluster UART%s, containing UART?_CONF, UART?_SCLK_CONF, UART?_MEM_LP_CTRL"]
    #[inline(always)]
    pub fn uart_iter(self) -> crate::ArrayIter<UART> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 12, 2) }
    }
    #[doc = "0x18 - MSPI configuration register"]
    #[inline(always)]
    pub const fn mspi_conf(self) -> MSPI_CONF {
        unsafe { <MSPI_CONF>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - MSPI_CLK configuration register"]
    #[inline(always)]
    pub const fn mspi_clk_conf(self) -> MSPI_CLK_CONF {
        unsafe { <MSPI_CLK_CONF>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - MSPI memory power control register"]
    #[inline(always)]
    pub const fn mspi_mem_lp_ctrl(self) -> MSPI_MEM_LP_CTRL {
        unsafe { <MSPI_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - I2C configuration register"]
    #[inline(always)]
    pub const fn i2c0_conf(self) -> I2C0_CONF {
        unsafe { <I2C0_CONF>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28..0x30 - I2C_SCLK configuration register"]
    #[inline(always)]
    pub const fn i2c_sclk_conf(self, n: usize) -> I2C_SCLK_CONF {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <I2C_SCLK_CONF>::from_ptr(self.ptr.wrapping_add(40 + n * 360).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x28..0x30 - I2C_SCLK configuration register"]
    #[inline(always)]
    pub fn i2c_sclk_conf_iter(self) -> crate::ArrayIter<I2C_SCLK_CONF> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(40), 360, 2) }
    }
    #[doc = "0x2c - TWAI0 configuration register"]
    #[inline(always)]
    pub const fn twai0_conf(self) -> TWAI0_CONF {
        unsafe { <TWAI0_CONF>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - TWAI0_FUNC_CLK configuration register"]
    #[inline(always)]
    pub const fn twai0_func_clk_conf(self) -> TWAI0_FUNC_CLK_CONF {
        unsafe { <TWAI0_FUNC_CLK_CONF>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - UHCI configuration register"]
    #[inline(always)]
    pub const fn uhci_conf(self) -> UHCI_CONF {
        unsafe { <UHCI_CONF>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - RMT configuration register"]
    #[inline(always)]
    pub const fn rmt_conf(self) -> RMT_CONF {
        unsafe { <RMT_CONF>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - RMT_SCLK configuration register"]
    #[inline(always)]
    pub const fn rmt_sclk_conf(self) -> RMT_SCLK_CONF {
        unsafe { <RMT_SCLK_CONF>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - RMT memory power control register"]
    #[inline(always)]
    pub const fn rmt_mem_lp_ctrl(self) -> RMT_MEM_LP_CTRL {
        unsafe { <RMT_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - LEDC configuration register"]
    #[inline(always)]
    pub const fn ledc_conf(self) -> LEDC_CONF {
        unsafe { <LEDC_CONF>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - LEDC_SCLK configuration register"]
    #[inline(always)]
    pub const fn ledc_sclk_conf(self) -> LEDC_SCLK_CONF {
        unsafe { <LEDC_SCLK_CONF>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x50 - TIMERGROUP0 configuration register"]
    #[inline(always)]
    pub const fn timergroup0_conf(self) -> TIMERGROUP0_CONF {
        unsafe { <TIMERGROUP0_CONF>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - TIMERGROUP0_TIMER_CLK configuration register"]
    #[inline(always)]
    pub const fn timergroup0_timer_clk_conf(self) -> TIMERGROUP0_TIMER_CLK_CONF {
        unsafe { <TIMERGROUP0_TIMER_CLK_CONF>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - TIMERGROUP0_WDT_CLK configuration register"]
    #[inline(always)]
    pub const fn timergroup0_wdt_clk_conf(self) -> TIMERGROUP0_WDT_CLK_CONF {
        unsafe { <TIMERGROUP0_WDT_CLK_CONF>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - TIMERGROUP1 configuration register"]
    #[inline(always)]
    pub const fn timergroup1_conf(self) -> TIMERGROUP1_CONF {
        unsafe { <TIMERGROUP1_CONF>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - TIMERGROUP1_TIMER_CLK configuration register"]
    #[inline(always)]
    pub const fn timergroup1_timer_clk_conf(self) -> TIMERGROUP1_TIMER_CLK_CONF {
        unsafe { <TIMERGROUP1_TIMER_CLK_CONF>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - TIMERGROUP1_WDT_CLK configuration register"]
    #[inline(always)]
    pub const fn timergroup1_wdt_clk_conf(self) -> TIMERGROUP1_WDT_CLK_CONF {
        unsafe { <TIMERGROUP1_WDT_CLK_CONF>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - SYSTIMER configuration register"]
    #[inline(always)]
    pub const fn systimer_conf(self) -> SYSTIMER_CONF {
        unsafe { <SYSTIMER_CONF>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - SYSTIMER_FUNC_CLK configuration register"]
    #[inline(always)]
    pub const fn systimer_func_clk_conf(self) -> SYSTIMER_FUNC_CLK_CONF {
        unsafe { <SYSTIMER_FUNC_CLK_CONF>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - I2S configuration register"]
    #[inline(always)]
    pub const fn i2s_conf(self) -> I2S_CONF {
        unsafe { <I2S_CONF>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - I2S_TX_CLKM configuration register"]
    #[inline(always)]
    pub const fn i2s_tx_clkm_conf(self) -> I2S_TX_CLKM_CONF {
        unsafe { <I2S_TX_CLKM_CONF>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - I2S_TX_CLKM_DIV configuration register"]
    #[inline(always)]
    pub const fn i2s_tx_clkm_div_conf(self) -> I2S_TX_CLKM_DIV_CONF {
        unsafe { <I2S_TX_CLKM_DIV_CONF>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - I2S_RX_CLKM configuration register"]
    #[inline(always)]
    pub const fn i2s_rx_clkm_conf(self) -> I2S_RX_CLKM_CONF {
        unsafe { <I2S_RX_CLKM_CONF>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - I2S_RX_CLKM_DIV configuration register"]
    #[inline(always)]
    pub const fn i2s_rx_clkm_div_conf(self) -> I2S_RX_CLKM_DIV_CONF {
        unsafe { <I2S_RX_CLKM_DIV_CONF>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - SARADC configuration register"]
    #[inline(always)]
    pub const fn saradc_conf(self) -> SARADC_CONF {
        unsafe { <SARADC_CONF>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - SARADC_CLKM configuration register"]
    #[inline(always)]
    pub const fn saradc_clkm_conf(self) -> SARADC_CLKM_CONF {
        unsafe { <SARADC_CLKM_CONF>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - TSENS_CLK configuration register"]
    #[inline(always)]
    pub const fn tsens_clk_conf(self) -> TSENS_CLK_CONF {
        unsafe { <TSENS_CLK_CONF>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - USB_DEVICE configuration register"]
    #[inline(always)]
    pub const fn usb_device_conf(self) -> USB_DEVICE_CONF {
        unsafe { <USB_DEVICE_CONF>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - USB_DEVICE memory power control register"]
    #[inline(always)]
    pub const fn usb_device_mem_lp_ctrl(self) -> USB_DEVICE_MEM_LP_CTRL {
        unsafe { <USB_DEVICE_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - INTMTX configuration register"]
    #[inline(always)]
    pub const fn intmtx_conf(self) -> INTMTX_CONF {
        unsafe { <INTMTX_CONF>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - PCNT configuration register"]
    #[inline(always)]
    pub const fn pcnt_conf(self) -> PCNT_CONF {
        unsafe { <PCNT_CONF>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - ETM configuration register"]
    #[inline(always)]
    pub const fn etm_conf(self) -> ETM_CONF {
        unsafe { <ETM_CONF>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - PWM0 configuration register"]
    #[inline(always)]
    pub const fn pwm0_conf(self) -> PWM0_CONF {
        unsafe { <PWM0_CONF>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - PWM0_CLK configuration register"]
    #[inline(always)]
    pub const fn pwm0_clk_conf(self) -> PWM0_CLK_CONF {
        unsafe { <PWM0_CLK_CONF>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - PARL_IO configuration register"]
    #[inline(always)]
    pub const fn parl_io_conf(self) -> PARL_IO_CONF {
        unsafe { <PARL_IO_CONF>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - PARL_CLK_RX configuration register"]
    #[inline(always)]
    pub const fn parl_clk_rx_conf(self) -> PARL_CLK_RX_CONF {
        unsafe { <PARL_CLK_RX_CONF>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - PARL_CLK_TX configuration register"]
    #[inline(always)]
    pub const fn parl_clk_tx_conf(self) -> PARL_CLK_TX_CONF {
        unsafe { <PARL_CLK_TX_CONF>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - PVT_MONITOR configuration register"]
    #[inline(always)]
    pub const fn pvt_monitor_conf(self) -> PVT_MONITOR_CONF {
        unsafe { <PVT_MONITOR_CONF>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - PVT_MONITOR function clock configuration register"]
    #[inline(always)]
    pub const fn pvt_monitor_func_clk_conf(self) -> PVT_MONITOR_FUNC_CLK_CONF {
        unsafe { <PVT_MONITOR_FUNC_CLK_CONF>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - GDMA configuration register"]
    #[inline(always)]
    pub const fn gdma_conf(self) -> GDMA_CONF {
        unsafe { <GDMA_CONF>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - SPI2 configuration register"]
    #[inline(always)]
    pub const fn spi2_conf(self) -> SPI2_CONF {
        unsafe { <SPI2_CONF>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - SPI2_CLKM configuration register"]
    #[inline(always)]
    pub const fn spi2_clkm_conf(self) -> SPI2_CLKM_CONF {
        unsafe { <SPI2_CLKM_CONF>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - AES configuration register"]
    #[inline(always)]
    pub const fn aes_conf(self) -> AES_CONF {
        unsafe { <AES_CONF>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - SHA configuration register"]
    #[inline(always)]
    pub const fn sha_conf(self) -> SHA_CONF {
        unsafe { <SHA_CONF>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - RSA configuration register"]
    #[inline(always)]
    pub const fn rsa_conf(self) -> RSA_CONF {
        unsafe { <RSA_CONF>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xdc - ECC configuration register"]
    #[inline(always)]
    pub const fn ecc_conf(self) -> ECC_CONF {
        unsafe { <ECC_CONF>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - HP CORE0 & HP CORE1 memory power control register"]
    #[inline(always)]
    pub const fn ecc_mem_lp_ctrl(self) -> ECC_MEM_LP_CTRL {
        unsafe { <ECC_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - DS configuration register"]
    #[inline(always)]
    pub const fn ds_conf(self) -> DS_CONF {
        unsafe { <DS_CONF>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - HMAC configuration register"]
    #[inline(always)]
    pub const fn hmac_conf(self) -> HMAC_CONF {
        unsafe { <HMAC_CONF>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - ECDSA configuration register"]
    #[inline(always)]
    pub const fn ecdsa_conf(self) -> ECDSA_CONF {
        unsafe { <ECDSA_CONF>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - IOMUX configuration register"]
    #[inline(always)]
    pub const fn iomux_conf(self) -> IOMUX_CONF {
        unsafe { <IOMUX_CONF>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - IOMUX_CLK configuration register"]
    #[inline(always)]
    pub const fn iomux_clk_conf(self) -> IOMUX_CLK_CONF {
        unsafe { <IOMUX_CLK_CONF>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - REGDMA configuration register"]
    #[inline(always)]
    pub const fn regdma_conf(self) -> REGDMA_CONF {
        unsafe { <REGDMA_CONF>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - TRACE configuration register"]
    #[inline(always)]
    pub const fn trace_conf(self) -> TRACE_CONF {
        unsafe { <TRACE_CONF>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - ASSIST configuration register"]
    #[inline(always)]
    pub const fn assist_conf(self) -> ASSIST_CONF {
        unsafe { <ASSIST_CONF>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - CACHE configuration register"]
    #[inline(always)]
    pub const fn cache_conf(self) -> CACHE_CONF {
        unsafe { <CACHE_CONF>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - HP CORE0 & HP CORE1 memory power control register"]
    #[inline(always)]
    pub const fn cache_mem_lp_ctrl(self) -> CACHE_MEM_LP_CTRL {
        unsafe { <CACHE_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - MODEM_APB configuration register"]
    #[inline(always)]
    pub const fn modem_conf(self) -> MODEM_CONF {
        unsafe { <MODEM_CONF>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - TIMEOUT configuration register"]
    #[inline(always)]
    pub const fn timeout_conf(self) -> TIMEOUT_CONF {
        unsafe { <TIMEOUT_CONF>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - SYSCLK configuration register"]
    #[inline(always)]
    pub const fn sysclk_conf(self) -> SYSCLK_CONF {
        unsafe { <SYSCLK_CONF>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - CPU_WAITI configuration register"]
    #[inline(always)]
    pub const fn cpu_waiti_conf(self) -> CPU_WAITI_CONF {
        unsafe { <CPU_WAITI_CONF>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - CPU_FREQ configuration register"]
    #[inline(always)]
    pub const fn cpu_freq_conf(self) -> CPU_FREQ_CONF {
        unsafe { <CPU_FREQ_CONF>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - AHB_FREQ configuration register"]
    #[inline(always)]
    pub const fn ahb_freq_conf(self) -> AHB_FREQ_CONF {
        unsafe { <AHB_FREQ_CONF>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - APB_FREQ configuration register"]
    #[inline(always)]
    pub const fn apb_freq_conf(self) -> APB_FREQ_CONF {
        unsafe { <APB_FREQ_CONF>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - SYSCLK frequency query 0 register"]
    #[inline(always)]
    pub const fn sysclk_freq_query_0(self) -> SYSCLK_FREQ_QUERY_0 {
        unsafe { <SYSCLK_FREQ_QUERY_0>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - SPLL DIV clock-gating configuration register"]
    #[inline(always)]
    pub const fn pll_div_clk_en(self) -> PLL_DIV_CLK_EN {
        unsafe { <PLL_DIV_CLK_EN>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - CLK_OUT_EN configuration register"]
    #[inline(always)]
    pub const fn ctrl_clk_out_en(self) -> CTRL_CLK_OUT_EN {
        unsafe { <CTRL_CLK_OUT_EN>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - timergrout calibrate clock configuration register"]
    #[inline(always)]
    pub const fn timg_cali_clk_conf(self) -> TIMG_CALI_CLK_CONF {
        unsafe { <TIMG_CALI_CLK_CONF>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - rom power control register"]
    #[inline(always)]
    pub const fn rom_mem_lp_ctrl(self) -> ROM_MEM_LP_CTRL {
        unsafe { <ROM_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - HP SRAM/ROM configuration register"]
    #[inline(always)]
    pub const fn sram_power_conf_1(self) -> SRAM_POWER_CONF_1 {
        unsafe { <SRAM_POWER_CONF_1>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - Clock source configuration register for External Memory Encryption and Decryption"]
    #[inline(always)]
    pub const fn sec_conf(self) -> SEC_CONF {
        unsafe { <SEC_CONF>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - xxxx"]
    #[inline(always)]
    pub const fn adc_inv_phase_conf(self) -> ADC_INV_PHASE_CONF {
        unsafe { <ADC_INV_PHASE_CONF>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - Configuration register for applying updated high-performance system clock sources"]
    #[inline(always)]
    pub const fn bus_clk_update(self) -> BUS_CLK_UPDATE {
        unsafe { <BUS_CLK_UPDATE>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - SAR ADC clock divisor configuration register"]
    #[inline(always)]
    pub const fn sar_clk_div(self) -> SAR_CLK_DIV {
        unsafe { <SAR_CLK_DIV>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - xxxx"]
    #[inline(always)]
    pub const fn pwdet_sar_clk_conf(self) -> PWDET_SAR_CLK_CONF {
        unsafe { <PWDET_SAR_CLK_CONF>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - TIMERGROUP_WDT configuration register"]
    #[inline(always)]
    pub const fn timergroup_wdt_conf(self) -> TIMERGROUP_WDT_CONF {
        unsafe { <TIMERGROUP_WDT_CONF>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x160 - TIMERGROUP1 configuration register"]
    #[inline(always)]
    pub const fn timergroup_xtal_conf(self) -> TIMERGROUP_XTAL_CONF {
        unsafe { <TIMERGROUP_XTAL_CONF>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - Key Manager configuration register"]
    #[inline(always)]
    pub const fn km_conf(self) -> KM_CONF {
        unsafe { <KM_CONF>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - KM memory power control register"]
    #[inline(always)]
    pub const fn km_mem_lp_ctrl(self) -> KM_MEM_LP_CTRL {
        unsafe { <KM_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - TCM_MEM_MONITOR configuration register"]
    #[inline(always)]
    pub const fn tcm_mem_monitor_conf(self) -> TCM_MEM_MONITOR_CONF {
        unsafe { <TCM_MEM_MONITOR_CONF>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - PSRAM_MEM_MONITOR configuration register"]
    #[inline(always)]
    pub const fn psram_mem_monitor_conf(self) -> PSRAM_MEM_MONITOR_CONF {
        unsafe { <PSRAM_MEM_MONITOR_CONF>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - reset event bypass backdoor configuration register"]
    #[inline(always)]
    pub const fn reset_event_bypass(self) -> RESET_EVENT_BYPASS {
        unsafe { <RESET_EVENT_BYPASS>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - HP CORE0 & HP CORE1 memory power control register"]
    #[inline(always)]
    pub const fn hpcore_mem_lp_ctrl(self) -> HPCORE_MEM_LP_CTRL {
        unsafe { <HPCORE_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - USB_OTG configuration register"]
    #[inline(always)]
    pub const fn usb_otg11_conf(self) -> USB_OTG11_CONF {
        unsafe { <USB_OTG11_CONF>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - USB_OTG11 memory power control register"]
    #[inline(always)]
    pub const fn usb_otg11_mem_lp_ctrl(self) -> USB_OTG11_MEM_LP_CTRL {
        unsafe { <USB_OTG11_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - xxxx"]
    #[inline(always)]
    pub const fn sdm_inv_phase_conf(self) -> SDM_INV_PHASE_CONF {
        unsafe { <SDM_INV_PHASE_CONF>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - USB_OTG configuration register"]
    #[inline(always)]
    pub const fn core1_conf(self) -> CORE1_CONF {
        unsafe { <CORE1_CONF>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - I2C configuration register"]
    #[inline(always)]
    pub const fn i2c1_conf(self) -> I2C1_CONF {
        unsafe { <I2C1_CONF>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x194 - PWM1 configuration register"]
    #[inline(always)]
    pub const fn pwm1_conf(self) -> PWM1_CONF {
        unsafe { <PWM1_CONF>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - PWM1_CLK configuration register"]
    #[inline(always)]
    pub const fn pwm1_clk_conf(self) -> PWM1_CLK_CONF {
        unsafe { <PWM1_CLK_CONF>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - SPI3 configuration register"]
    #[inline(always)]
    pub const fn spi3_conf(self) -> SPI3_CONF {
        unsafe { <SPI3_CONF>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - SPI3_CLKM configuration register"]
    #[inline(always)]
    pub const fn spi3_clkm_conf(self) -> SPI3_CLKM_CONF {
        unsafe { <SPI3_CLKM_CONF>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a8 - AUDIO_SAMPLE_RATE_FUNC_CLK configuration register"]
    #[inline(always)]
    pub const fn asrc_func_clk_conf(self) -> ASRC_FUNC_CLK_CONF {
        unsafe { <ASRC_FUNC_CLK_CONF>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - bus clock gating bypass configuration register"]
    #[inline(always)]
    pub const fn bus_clock_gate_bypass(self) -> BUS_CLOCK_GATE_BYPASS {
        unsafe { <BUS_CLOCK_GATE_BYPASS>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x1b0 - ZERO_DET configuration register"]
    #[inline(always)]
    pub const fn zero_det_conf(self) -> ZERO_DET_CONF {
        unsafe { <ZERO_DET_CONF>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x1b4 - ZERO_DET_CLK configuration register"]
    #[inline(always)]
    pub const fn zero_det_clk_conf(self) -> ZERO_DET_CLK_CONF {
        unsafe { <ZERO_DET_CLK_CONF>::from_ptr(self.ptr.wrapping_add(436).cast()) }
    }
    #[doc = "0x1b8 - PCR clock gating configure register"]
    #[inline(always)]
    pub const fn rst_en(self) -> RST_EN {
        unsafe { <RST_EN>::from_ptr(self.ptr.wrapping_add(440).cast()) }
    }
    #[doc = "0x1bc - fpga debug register"]
    #[inline(always)]
    pub const fn fpga_debug(self) -> FPGA_DEBUG {
        unsafe { <FPGA_DEBUG>::from_ptr(self.ptr.wrapping_add(444).cast()) }
    }
    #[doc = "0xff8 - PCR clock gating configure register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(4088).cast()) }
    }
    #[doc = "0xffc - Date register."]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(4092).cast()) }
    }
}
#[doc = "Cluster UART%s, containing UART?_CONF, UART?_SCLK_CONF, UART?_MEM_LP_CTRL"]
pub use self::uart::UART;
#[doc = r"Cluster"]
#[doc = "Cluster UART%s, containing UART?_CONF, UART?_SCLK_CONF, UART?_MEM_LP_CTRL"]
pub mod uart;
#[doc = "MSPI configuration register\n\nRead-write, reset value `0x0d`. Fields: [`R`](mspi_conf::R), [`W`](mspi_conf::W)."]
pub type MSPI_CONF = crate::Reg<mspi_conf::MSPI_CONF_SPEC>;
#[doc = "MSPI configuration register"]
pub mod mspi_conf;
#[doc = "MSPI_CLK configuration register\n\nRead-write, reset value `0x0400`. Fields: [`R`](mspi_clk_conf::R), [`W`](mspi_clk_conf::W)."]
pub type MSPI_CLK_CONF = crate::Reg<mspi_clk_conf::MSPI_CLK_CONF_SPEC>;
#[doc = "MSPI_CLK configuration register"]
pub mod mspi_clk_conf;
#[doc = "MSPI memory power control register\n\nRead-write, reset value `0`. Fields: [`R`](mspi_mem_lp_ctrl::R), [`W`](mspi_mem_lp_ctrl::W)."]
pub type MSPI_MEM_LP_CTRL = crate::Reg<mspi_mem_lp_ctrl::MSPI_MEM_LP_CTRL_SPEC>;
#[doc = "MSPI memory power control register"]
pub mod mspi_mem_lp_ctrl;
#[doc = "I2C configuration register\n\nRead-write, reset value `0`. Fields: [`R`](i2c0_conf::R), [`W`](i2c0_conf::W)."]
pub type I2C0_CONF = crate::Reg<i2c0_conf::I2C0_CONF_SPEC>;
#[doc = "I2C configuration register"]
pub mod i2c0_conf;
#[doc = "I2C_SCLK configuration register\n\nRead-write, reset value `0`. Fields: [`R`](i2c_sclk_conf::R), [`W`](i2c_sclk_conf::W)."]
pub type I2C_SCLK_CONF = crate::Reg<i2c_sclk_conf::I2C_SCLK_CONF_SPEC>;
#[doc = "I2C_SCLK configuration register"]
pub mod i2c_sclk_conf;
#[doc = "TWAI0 configuration register\n\nRead-write, reset value `0x04`. Fields: [`R`](twai0_conf::R), [`W`](twai0_conf::W)."]
pub type TWAI0_CONF = crate::Reg<twai0_conf::TWAI0_CONF_SPEC>;
#[doc = "TWAI0 configuration register"]
pub mod twai0_conf;
#[doc = "TWAI0_FUNC_CLK configuration register\n\nRead-write, reset value `0`. Fields: [`R`](twai0_func_clk_conf::R), [`W`](twai0_func_clk_conf::W)."]
pub type TWAI0_FUNC_CLK_CONF = crate::Reg<twai0_func_clk_conf::TWAI0_FUNC_CLK_CONF_SPEC>;
#[doc = "TWAI0_FUNC_CLK configuration register"]
pub mod twai0_func_clk_conf;
#[doc = "UHCI configuration register\n\nRead-write, reset value `0x05`. Fields: [`R`](uhci_conf::R), [`W`](uhci_conf::W)."]
pub type UHCI_CONF = crate::Reg<uhci_conf::UHCI_CONF_SPEC>;
#[doc = "UHCI configuration register"]
pub mod uhci_conf;
#[doc = "RMT configuration register\n\nRead-write, reset value `0`. Fields: [`R`](rmt_conf::R), [`W`](rmt_conf::W)."]
pub type RMT_CONF = crate::Reg<rmt_conf::RMT_CONF_SPEC>;
#[doc = "RMT configuration register"]
pub mod rmt_conf;
#[doc = "RMT_SCLK configuration register\n\nRead-write, reset value `0x0010_1000`. Fields: [`R`](rmt_sclk_conf::R), [`W`](rmt_sclk_conf::W)."]
pub type RMT_SCLK_CONF = crate::Reg<rmt_sclk_conf::RMT_SCLK_CONF_SPEC>;
#[doc = "RMT_SCLK configuration register"]
pub mod rmt_sclk_conf;
#[doc = "RMT memory power control register\n\nRead-write, reset value `0x04`. Fields: [`R`](rmt_mem_lp_ctrl::R), [`W`](rmt_mem_lp_ctrl::W)."]
pub type RMT_MEM_LP_CTRL = crate::Reg<rmt_mem_lp_ctrl::RMT_MEM_LP_CTRL_SPEC>;
#[doc = "RMT memory power control register"]
pub mod rmt_mem_lp_ctrl;
#[doc = "LEDC configuration register\n\nRead-write, reset value `0x04`. Fields: [`R`](ledc_conf::R), [`W`](ledc_conf::W)."]
pub type LEDC_CONF = crate::Reg<ledc_conf::LEDC_CONF_SPEC>;
#[doc = "LEDC configuration register"]
pub mod ledc_conf;
#[doc = "LEDC_SCLK configuration register\n\nRead-write, reset value `0`. Fields: [`R`](ledc_sclk_conf::R), [`W`](ledc_sclk_conf::W)."]
pub type LEDC_SCLK_CONF = crate::Reg<ledc_sclk_conf::LEDC_SCLK_CONF_SPEC>;
#[doc = "LEDC_SCLK configuration register"]
pub mod ledc_sclk_conf;
#[doc = "TIMERGROUP0 configuration register\n\nRead-write, reset value `0x1d`. Fields: [`R`](timergroup0_conf::R), [`W`](timergroup0_conf::W)."]
pub type TIMERGROUP0_CONF = crate::Reg<timergroup0_conf::TIMERGROUP0_CONF_SPEC>;
#[doc = "TIMERGROUP0 configuration register"]
pub mod timergroup0_conf;
#[doc = "TIMERGROUP0_TIMER_CLK configuration register\n\nRead-write, reset value `0x0040_0000`. Fields: [`R`](timergroup0_timer_clk_conf::R), [`W`](timergroup0_timer_clk_conf::W)."]
pub type TIMERGROUP0_TIMER_CLK_CONF =
    crate::Reg<timergroup0_timer_clk_conf::TIMERGROUP0_TIMER_CLK_CONF_SPEC>;
#[doc = "TIMERGROUP0_TIMER_CLK configuration register"]
pub mod timergroup0_timer_clk_conf;
#[doc = "TIMERGROUP0_WDT_CLK configuration register\n\nRead-write, reset value `0x0040_0000`. Fields: [`R`](timergroup0_wdt_clk_conf::R), [`W`](timergroup0_wdt_clk_conf::W)."]
pub type TIMERGROUP0_WDT_CLK_CONF =
    crate::Reg<timergroup0_wdt_clk_conf::TIMERGROUP0_WDT_CLK_CONF_SPEC>;
#[doc = "TIMERGROUP0_WDT_CLK configuration register"]
pub mod timergroup0_wdt_clk_conf;
#[doc = "TIMERGROUP1 configuration register\n\nRead-write, reset value `0x1d`. Fields: [`R`](timergroup1_conf::R), [`W`](timergroup1_conf::W)."]
pub type TIMERGROUP1_CONF = crate::Reg<timergroup1_conf::TIMERGROUP1_CONF_SPEC>;
#[doc = "TIMERGROUP1 configuration register"]
pub mod timergroup1_conf;
#[doc = "TIMERGROUP1_TIMER_CLK configuration register\n\nRead-write, reset value `0x0040_0000`. Fields: [`R`](timergroup1_timer_clk_conf::R), [`W`](timergroup1_timer_clk_conf::W)."]
pub type TIMERGROUP1_TIMER_CLK_CONF =
    crate::Reg<timergroup1_timer_clk_conf::TIMERGROUP1_TIMER_CLK_CONF_SPEC>;
#[doc = "TIMERGROUP1_TIMER_CLK configuration register"]
pub mod timergroup1_timer_clk_conf;
#[doc = "TIMERGROUP1_WDT_CLK configuration register\n\nRead-write, reset value `0x0040_0000`. Fields: [`R`](timergroup1_wdt_clk_conf::R), [`W`](timergroup1_wdt_clk_conf::W)."]
pub type TIMERGROUP1_WDT_CLK_CONF =
    crate::Reg<timergroup1_wdt_clk_conf::TIMERGROUP1_WDT_CLK_CONF_SPEC>;
#[doc = "TIMERGROUP1_WDT_CLK configuration register"]
pub mod timergroup1_wdt_clk_conf;
#[doc = "SYSTIMER configuration register\n\nRead-write, reset value `0x05`. Fields: [`R`](systimer_conf::R), [`W`](systimer_conf::W)."]
pub type SYSTIMER_CONF = crate::Reg<systimer_conf::SYSTIMER_CONF_SPEC>;
#[doc = "SYSTIMER configuration register"]
pub mod systimer_conf;
#[doc = "SYSTIMER_FUNC_CLK configuration register\n\nRead-write, reset value `0x0040_0000`. Fields: [`R`](systimer_func_clk_conf::R), [`W`](systimer_func_clk_conf::W)."]
pub type SYSTIMER_FUNC_CLK_CONF = crate::Reg<systimer_func_clk_conf::SYSTIMER_FUNC_CLK_CONF_SPEC>;
#[doc = "SYSTIMER_FUNC_CLK configuration register"]
pub mod systimer_func_clk_conf;
#[doc = "I2S configuration register\n\nRead-write, reset value `0x0c`. Fields: [`R`](i2s_conf::R), [`W`](i2s_conf::W)."]
pub type I2S_CONF = crate::Reg<i2s_conf::I2S_CONF_SPEC>;
#[doc = "I2S configuration register"]
pub mod i2s_conf;
#[doc = "I2S_TX_CLKM configuration register\n\nRead-write, reset value `0x2000`. Fields: [`R`](i2s_tx_clkm_conf::R), [`W`](i2s_tx_clkm_conf::W)."]
pub type I2S_TX_CLKM_CONF = crate::Reg<i2s_tx_clkm_conf::I2S_TX_CLKM_CONF_SPEC>;
#[doc = "I2S_TX_CLKM configuration register"]
pub mod i2s_tx_clkm_conf;
#[doc = "I2S_TX_CLKM_DIV configuration register\n\nRead-write, reset value `0x0200`. Fields: [`R`](i2s_tx_clkm_div_conf::R), [`W`](i2s_tx_clkm_div_conf::W)."]
pub type I2S_TX_CLKM_DIV_CONF = crate::Reg<i2s_tx_clkm_div_conf::I2S_TX_CLKM_DIV_CONF_SPEC>;
#[doc = "I2S_TX_CLKM_DIV configuration register"]
pub mod i2s_tx_clkm_div_conf;
#[doc = "I2S_RX_CLKM configuration register\n\nRead-write, reset value `0x2000`. Fields: [`R`](i2s_rx_clkm_conf::R), [`W`](i2s_rx_clkm_conf::W)."]
pub type I2S_RX_CLKM_CONF = crate::Reg<i2s_rx_clkm_conf::I2S_RX_CLKM_CONF_SPEC>;
#[doc = "I2S_RX_CLKM configuration register"]
pub mod i2s_rx_clkm_conf;
#[doc = "I2S_RX_CLKM_DIV configuration register\n\nRead-write, reset value `0x0200`. Fields: [`R`](i2s_rx_clkm_div_conf::R), [`W`](i2s_rx_clkm_div_conf::W)."]
pub type I2S_RX_CLKM_DIV_CONF = crate::Reg<i2s_rx_clkm_div_conf::I2S_RX_CLKM_DIV_CONF_SPEC>;
#[doc = "I2S_RX_CLKM_DIV configuration register"]
pub mod i2s_rx_clkm_div_conf;
#[doc = "SARADC configuration register\n\nRead-write, reset value `0x01`. Fields: [`R`](saradc_conf::R), [`W`](saradc_conf::W)."]
pub type SARADC_CONF = crate::Reg<saradc_conf::SARADC_CONF_SPEC>;
#[doc = "SARADC configuration register"]
pub mod saradc_conf;
#[doc = "SARADC_CLKM configuration register\n\nRead-write, reset value `0`. Fields: [`R`](saradc_clkm_conf::R), [`W`](saradc_clkm_conf::W)."]
pub type SARADC_CLKM_CONF = crate::Reg<saradc_clkm_conf::SARADC_CLKM_CONF_SPEC>;
#[doc = "SARADC_CLKM configuration register"]
pub mod saradc_clkm_conf;
#[doc = "TSENS_CLK configuration register\n\nRead-write, reset value `0`. Fields: [`R`](tsens_clk_conf::R), [`W`](tsens_clk_conf::W)."]
pub type TSENS_CLK_CONF = crate::Reg<tsens_clk_conf::TSENS_CLK_CONF_SPEC>;
#[doc = "TSENS_CLK configuration register"]
pub mod tsens_clk_conf;
#[doc = "USB_DEVICE configuration register\n\nRead-write, reset value `0x05`. Fields: [`R`](usb_device_conf::R), [`W`](usb_device_conf::W)."]
pub type USB_DEVICE_CONF = crate::Reg<usb_device_conf::USB_DEVICE_CONF_SPEC>;
#[doc = "USB_DEVICE configuration register"]
pub mod usb_device_conf;
#[doc = "USB_DEVICE memory power control register\n\nRead-write, reset value `0`. Fields: [`R`](usb_device_mem_lp_ctrl::R), [`W`](usb_device_mem_lp_ctrl::W)."]
pub type USB_DEVICE_MEM_LP_CTRL = crate::Reg<usb_device_mem_lp_ctrl::USB_DEVICE_MEM_LP_CTRL_SPEC>;
#[doc = "USB_DEVICE memory power control register"]
pub mod usb_device_mem_lp_ctrl;
#[doc = "INTMTX configuration register\n\nRead-write, reset value `0x39`. Fields: [`R`](intmtx_conf::R), [`W`](intmtx_conf::W)."]
pub type INTMTX_CONF = crate::Reg<intmtx_conf::INTMTX_CONF_SPEC>;
#[doc = "INTMTX configuration register"]
pub mod intmtx_conf;
#[doc = "PCNT configuration register\n\nRead-write, reset value `0x10`. Fields: [`R`](pcnt_conf::R), [`W`](pcnt_conf::W)."]
pub type PCNT_CONF = crate::Reg<pcnt_conf::PCNT_CONF_SPEC>;
#[doc = "PCNT configuration register"]
pub mod pcnt_conf;
#[doc = "ETM configuration register\n\nRead-write, reset value `0x04`. Fields: [`R`](etm_conf::R), [`W`](etm_conf::W)."]
pub type ETM_CONF = crate::Reg<etm_conf::ETM_CONF_SPEC>;
#[doc = "ETM configuration register"]
pub mod etm_conf;
#[doc = "PWM0 configuration register\n\nRead-write, reset value `0x04`. Fields: [`R`](pwm0_conf::R), [`W`](pwm0_conf::W)."]
pub type PWM0_CONF = crate::Reg<pwm0_conf::PWM0_CONF_SPEC>;
#[doc = "PWM0 configuration register"]
pub mod pwm0_conf;
#[doc = "PWM0_CLK configuration register\n\nRead-write, reset value `0x4000`. Fields: [`R`](pwm0_clk_conf::R), [`W`](pwm0_clk_conf::W)."]
pub type PWM0_CLK_CONF = crate::Reg<pwm0_clk_conf::PWM0_CLK_CONF_SPEC>;
#[doc = "PWM0_CLK configuration register"]
pub mod pwm0_clk_conf;
#[doc = "PARL_IO configuration register\n\nRead-write, reset value `0x04`. Fields: [`R`](parl_io_conf::R), [`W`](parl_io_conf::W)."]
pub type PARL_IO_CONF = crate::Reg<parl_io_conf::PARL_IO_CONF_SPEC>;
#[doc = "PARL_IO configuration register"]
pub mod parl_io_conf;
#[doc = "PARL_CLK_RX configuration register\n\nRead-write, reset value `0`. Fields: [`R`](parl_clk_rx_conf::R), [`W`](parl_clk_rx_conf::W)."]
pub type PARL_CLK_RX_CONF = crate::Reg<parl_clk_rx_conf::PARL_CLK_RX_CONF_SPEC>;
#[doc = "PARL_CLK_RX configuration register"]
pub mod parl_clk_rx_conf;
#[doc = "PARL_CLK_TX configuration register\n\nRead-write, reset value `0`. Fields: [`R`](parl_clk_tx_conf::R), [`W`](parl_clk_tx_conf::W)."]
pub type PARL_CLK_TX_CONF = crate::Reg<parl_clk_tx_conf::PARL_CLK_TX_CONF_SPEC>;
#[doc = "PARL_CLK_TX configuration register"]
pub mod parl_clk_tx_conf;
#[doc = "PVT_MONITOR configuration register\n\nRead-write, reset value `0x1c`. Fields: [`R`](pvt_monitor_conf::R), [`W`](pvt_monitor_conf::W)."]
pub type PVT_MONITOR_CONF = crate::Reg<pvt_monitor_conf::PVT_MONITOR_CONF_SPEC>;
#[doc = "PVT_MONITOR configuration register"]
pub mod pvt_monitor_conf;
#[doc = "PVT_MONITOR function clock configuration register\n\nRead-write, reset value `0x0010_0000`. Fields: [`R`](pvt_monitor_func_clk_conf::R), [`W`](pvt_monitor_func_clk_conf::W)."]
pub type PVT_MONITOR_FUNC_CLK_CONF =
    crate::Reg<pvt_monitor_func_clk_conf::PVT_MONITOR_FUNC_CLK_CONF_SPEC>;
#[doc = "PVT_MONITOR function clock configuration register"]
pub mod pvt_monitor_func_clk_conf;
#[doc = "GDMA configuration register\n\nRead-write, reset value `0x01`. Fields: [`R`](gdma_conf::R), [`W`](gdma_conf::W)."]
pub type GDMA_CONF = crate::Reg<gdma_conf::GDMA_CONF_SPEC>;
#[doc = "GDMA configuration register"]
pub mod gdma_conf;
#[doc = "SPI2 configuration register\n\nRead-write, reset value `0x05`. Fields: [`R`](spi2_conf::R), [`W`](spi2_conf::W)."]
pub type SPI2_CONF = crate::Reg<spi2_conf::SPI2_CONF_SPEC>;
#[doc = "SPI2 configuration register"]
pub mod spi2_conf;
#[doc = "SPI2_CLKM configuration register\n\nRead-write, reset value `0x0040_0000`. Fields: [`R`](spi2_clkm_conf::R), [`W`](spi2_clkm_conf::W)."]
pub type SPI2_CLKM_CONF = crate::Reg<spi2_clkm_conf::SPI2_CLKM_CONF_SPEC>;
#[doc = "SPI2_CLKM configuration register"]
pub mod spi2_clkm_conf;
#[doc = "AES configuration register\n\nRead-write, reset value `0x04`. Fields: [`R`](aes_conf::R), [`W`](aes_conf::W)."]
pub type AES_CONF = crate::Reg<aes_conf::AES_CONF_SPEC>;
#[doc = "AES configuration register"]
pub mod aes_conf;
#[doc = "SHA configuration register\n\nRead-write, reset value `0x04`. Fields: [`R`](sha_conf::R), [`W`](sha_conf::W)."]
pub type SHA_CONF = crate::Reg<sha_conf::SHA_CONF_SPEC>;
#[doc = "SHA configuration register"]
pub mod sha_conf;
#[doc = "RSA configuration register\n\nRead-only, reset value `0x04`. Fields: [`R`](rsa_conf::R)."]
pub type RSA_CONF = crate::Reg<rsa_conf::RSA_CONF_SPEC>;
#[doc = "RSA configuration register"]
pub mod rsa_conf;
#[doc = "ECC configuration register\n\nRead-write, reset value `0x04`. Fields: [`R`](ecc_conf::R), [`W`](ecc_conf::W)."]
pub type ECC_CONF = crate::Reg<ecc_conf::ECC_CONF_SPEC>;
#[doc = "ECC configuration register"]
pub mod ecc_conf;
#[doc = "HP CORE0 & HP CORE1 memory power control register\n\nRead-write, reset value `0x02`. Fields: [`R`](ecc_mem_lp_ctrl::R), [`W`](ecc_mem_lp_ctrl::W)."]
pub type ECC_MEM_LP_CTRL = crate::Reg<ecc_mem_lp_ctrl::ECC_MEM_LP_CTRL_SPEC>;
#[doc = "HP CORE0 & HP CORE1 memory power control register"]
pub mod ecc_mem_lp_ctrl;
#[doc = "DS configuration register\n\nRead-only, reset value `0x04`. Fields: [`R`](ds_conf::R)."]
pub type DS_CONF = crate::Reg<ds_conf::DS_CONF_SPEC>;
#[doc = "DS configuration register"]
pub mod ds_conf;
#[doc = "HMAC configuration register\n\nRead-write, reset value `0x04`. Fields: [`R`](hmac_conf::R), [`W`](hmac_conf::W)."]
pub type HMAC_CONF = crate::Reg<hmac_conf::HMAC_CONF_SPEC>;
#[doc = "HMAC configuration register"]
pub mod hmac_conf;
#[doc = "ECDSA configuration register\n\nRead-write, reset value `0x04`. Fields: [`R`](ecdsa_conf::R), [`W`](ecdsa_conf::W)."]
pub type ECDSA_CONF = crate::Reg<ecdsa_conf::ECDSA_CONF_SPEC>;
#[doc = "ECDSA configuration register"]
pub mod ecdsa_conf;
#[doc = "IOMUX configuration register\n\nRead-write, reset value `0x01`. Fields: [`R`](iomux_conf::R), [`W`](iomux_conf::W)."]
pub type IOMUX_CONF = crate::Reg<iomux_conf::IOMUX_CONF_SPEC>;
#[doc = "IOMUX configuration register"]
pub mod iomux_conf;
#[doc = "IOMUX_CLK configuration register\n\nRead-write, reset value `0x0040_0000`. Fields: [`R`](iomux_clk_conf::R), [`W`](iomux_clk_conf::W)."]
pub type IOMUX_CLK_CONF = crate::Reg<iomux_clk_conf::IOMUX_CLK_CONF_SPEC>;
#[doc = "IOMUX_CLK configuration register"]
pub mod iomux_clk_conf;
#[doc = "REGDMA configuration register\n\nRead-write, reset value `0x04`. Fields: [`R`](regdma_conf::R), [`W`](regdma_conf::W)."]
pub type REGDMA_CONF = crate::Reg<regdma_conf::REGDMA_CONF_SPEC>;
#[doc = "REGDMA configuration register"]
pub mod regdma_conf;
#[doc = "TRACE configuration register\n\nRead-write, reset value `0x0a`. Fields: [`R`](trace_conf::R), [`W`](trace_conf::W)."]
pub type TRACE_CONF = crate::Reg<trace_conf::TRACE_CONF_SPEC>;
#[doc = "TRACE configuration register"]
pub mod trace_conf;
#[doc = "ASSIST configuration register\n\nRead-write, reset value `0x09`. Fields: [`R`](assist_conf::R), [`W`](assist_conf::W)."]
pub type ASSIST_CONF = crate::Reg<assist_conf::ASSIST_CONF_SPEC>;
#[doc = "ASSIST configuration register"]
pub mod assist_conf;
#[doc = "CACHE configuration register\n\nRead-write, reset value `0x07`. Fields: [`R`](cache_conf::R), [`W`](cache_conf::W)."]
pub type CACHE_CONF = crate::Reg<cache_conf::CACHE_CONF_SPEC>;
#[doc = "CACHE configuration register"]
pub mod cache_conf;
#[doc = "HP CORE0 & HP CORE1 memory power control register\n\nRead-write, reset value `0`. Fields: [`R`](cache_mem_lp_ctrl::R), [`W`](cache_mem_lp_ctrl::W)."]
pub type CACHE_MEM_LP_CTRL = crate::Reg<cache_mem_lp_ctrl::CACHE_MEM_LP_CTRL_SPEC>;
#[doc = "HP CORE0 & HP CORE1 memory power control register"]
pub mod cache_mem_lp_ctrl;
#[doc = "MODEM_APB configuration register\n\nRead-write, reset value `0x02`. Fields: [`R`](modem_conf::R), [`W`](modem_conf::W)."]
pub type MODEM_CONF = crate::Reg<modem_conf::MODEM_CONF_SPEC>;
#[doc = "MODEM_APB configuration register"]
pub mod modem_conf;
#[doc = "TIMEOUT configuration register\n\nRead-write, reset value `0`. Fields: [`R`](timeout_conf::R), [`W`](timeout_conf::W)."]
pub type TIMEOUT_CONF = crate::Reg<timeout_conf::TIMEOUT_CONF_SPEC>;
#[doc = "TIMEOUT configuration register"]
pub mod timeout_conf;
#[doc = "SYSCLK configuration register\n\nRead-write, reset value `0xa000_0200`. Fields: [`R`](sysclk_conf::R), [`W`](sysclk_conf::W)."]
pub type SYSCLK_CONF = crate::Reg<sysclk_conf::SYSCLK_CONF_SPEC>;
#[doc = "SYSCLK configuration register"]
pub mod sysclk_conf;
#[doc = "CPU_WAITI configuration register\n\nRead-write, reset value `0x1d`. Fields: [`R`](cpu_waiti_conf::R), [`W`](cpu_waiti_conf::W)."]
pub type CPU_WAITI_CONF = crate::Reg<cpu_waiti_conf::CPU_WAITI_CONF_SPEC>;
#[doc = "CPU_WAITI configuration register"]
pub mod cpu_waiti_conf;
#[doc = "CPU_FREQ configuration register\n\nRead-write, reset value `0`. Fields: [`R`](cpu_freq_conf::R), [`W`](cpu_freq_conf::W)."]
pub type CPU_FREQ_CONF = crate::Reg<cpu_freq_conf::CPU_FREQ_CONF_SPEC>;
#[doc = "CPU_FREQ configuration register"]
pub mod cpu_freq_conf;
#[doc = "AHB_FREQ configuration register\n\nRead-write, reset value `0`. Fields: [`R`](ahb_freq_conf::R), [`W`](ahb_freq_conf::W)."]
pub type AHB_FREQ_CONF = crate::Reg<ahb_freq_conf::AHB_FREQ_CONF_SPEC>;
#[doc = "AHB_FREQ configuration register"]
pub mod ahb_freq_conf;
#[doc = "APB_FREQ configuration register\n\nRead-write, reset value `0`. Fields: [`R`](apb_freq_conf::R), [`W`](apb_freq_conf::W)."]
pub type APB_FREQ_CONF = crate::Reg<apb_freq_conf::APB_FREQ_CONF_SPEC>;
#[doc = "APB_FREQ configuration register"]
pub mod apb_freq_conf;
#[doc = "SYSCLK frequency query 0 register\n\nRead-only, reset value `0x6008`. Fields: [`R`](sysclk_freq_query_0::R)."]
pub type SYSCLK_FREQ_QUERY_0 = crate::Reg<sysclk_freq_query_0::SYSCLK_FREQ_QUERY_0_SPEC>;
#[doc = "SYSCLK frequency query 0 register"]
pub mod sysclk_freq_query_0;
#[doc = "SPLL DIV clock-gating configuration register\n\nRead-write, reset value `0x3f`. Fields: [`R`](pll_div_clk_en::R), [`W`](pll_div_clk_en::W)."]
pub type PLL_DIV_CLK_EN = crate::Reg<pll_div_clk_en::PLL_DIV_CLK_EN_SPEC>;
#[doc = "SPLL DIV clock-gating configuration register"]
pub mod pll_div_clk_en;
#[doc = "CLK_OUT_EN configuration register\n\nRead-write, reset value `0x7f`. Fields: [`R`](ctrl_clk_out_en::R), [`W`](ctrl_clk_out_en::W)."]
pub type CTRL_CLK_OUT_EN = crate::Reg<ctrl_clk_out_en::CTRL_CLK_OUT_EN_SPEC>;
#[doc = "CLK_OUT_EN configuration register"]
pub mod ctrl_clk_out_en;
#[doc = "timergrout calibrate clock configuration register\n\nRead-write, reset value `0x0770`. Fields: [`R`](timg_cali_clk_conf::R), [`W`](timg_cali_clk_conf::W)."]
pub type TIMG_CALI_CLK_CONF = crate::Reg<timg_cali_clk_conf::TIMG_CALI_CLK_CONF_SPEC>;
#[doc = "timergrout calibrate clock configuration register"]
pub mod timg_cali_clk_conf;
#[doc = "rom power control register\n\nRead-write, reset value `0`. Fields: [`R`](rom_mem_lp_ctrl::R), [`W`](rom_mem_lp_ctrl::W)."]
pub type ROM_MEM_LP_CTRL = crate::Reg<rom_mem_lp_ctrl::ROM_MEM_LP_CTRL_SPEC>;
#[doc = "rom power control register"]
pub mod rom_mem_lp_ctrl;
#[doc = "HP SRAM/ROM configuration register\n\nRead-write, reset value `0`. Fields: [`R`](sram_power_conf_1::R), [`W`](sram_power_conf_1::W)."]
pub type SRAM_POWER_CONF_1 = crate::Reg<sram_power_conf_1::SRAM_POWER_CONF_1_SPEC>;
#[doc = "HP SRAM/ROM configuration register"]
pub mod sram_power_conf_1;
#[doc = "Clock source configuration register for External Memory Encryption and Decryption\n\nRead-write, reset value `0`. Fields: [`R`](sec_conf::R), [`W`](sec_conf::W)."]
pub type SEC_CONF = crate::Reg<sec_conf::SEC_CONF_SPEC>;
#[doc = "Clock source configuration register for External Memory Encryption and Decryption"]
pub mod sec_conf;
#[doc = "xxxx\n\nRead-write, reset value `0`. Fields: [`R`](adc_inv_phase_conf::R), [`W`](adc_inv_phase_conf::W)."]
pub type ADC_INV_PHASE_CONF = crate::Reg<adc_inv_phase_conf::ADC_INV_PHASE_CONF_SPEC>;
#[doc = "xxxx"]
pub mod adc_inv_phase_conf;
#[doc = "Configuration register for applying updated high-performance system clock sources\n\nRead-write, reset value `0`. Fields: [`R`](bus_clk_update::R), [`W`](bus_clk_update::W)."]
pub type BUS_CLK_UPDATE = crate::Reg<bus_clk_update::BUS_CLK_UPDATE_SPEC>;
#[doc = "Configuration register for applying updated high-performance system clock sources"]
pub mod bus_clk_update;
#[doc = "SAR ADC clock divisor configuration register\n\nRead-write, reset value `0x0f0f`. Fields: [`R`](sar_clk_div::R), [`W`](sar_clk_div::W)."]
pub type SAR_CLK_DIV = crate::Reg<sar_clk_div::SAR_CLK_DIV_SPEC>;
#[doc = "SAR ADC clock divisor configuration register"]
pub mod sar_clk_div;
#[doc = "xxxx\n\nRead-write, reset value `0x0107`. Fields: [`R`](pwdet_sar_clk_conf::R), [`W`](pwdet_sar_clk_conf::W)."]
pub type PWDET_SAR_CLK_CONF = crate::Reg<pwdet_sar_clk_conf::PWDET_SAR_CLK_CONF_SPEC>;
#[doc = "xxxx"]
pub mod pwdet_sar_clk_conf;
#[doc = "TIMERGROUP_WDT configuration register\n\nRead-write, reset value `0`. Fields: [`R`](timergroup_wdt_conf::R), [`W`](timergroup_wdt_conf::W)."]
pub type TIMERGROUP_WDT_CONF = crate::Reg<timergroup_wdt_conf::TIMERGROUP_WDT_CONF_SPEC>;
#[doc = "TIMERGROUP_WDT configuration register"]
pub mod timergroup_wdt_conf;
#[doc = "TIMERGROUP1 configuration register\n\nRead-write, reset value `0x04`. Fields: [`R`](timergroup_xtal_conf::R), [`W`](timergroup_xtal_conf::W)."]
pub type TIMERGROUP_XTAL_CONF = crate::Reg<timergroup_xtal_conf::TIMERGROUP_XTAL_CONF_SPEC>;
#[doc = "TIMERGROUP1 configuration register"]
pub mod timergroup_xtal_conf;
#[doc = "Key Manager configuration register\n\nRead-write, reset value `0x04`. Fields: [`R`](km_conf::R), [`W`](km_conf::W)."]
pub type KM_CONF = crate::Reg<km_conf::KM_CONF_SPEC>;
#[doc = "Key Manager configuration register"]
pub mod km_conf;
#[doc = "KM memory power control register\n\nRead-write, reset value `0x06`. Fields: [`R`](km_mem_lp_ctrl::R), [`W`](km_mem_lp_ctrl::W)."]
pub type KM_MEM_LP_CTRL = crate::Reg<km_mem_lp_ctrl::KM_MEM_LP_CTRL_SPEC>;
#[doc = "KM memory power control register"]
pub mod km_mem_lp_ctrl;
#[doc = "TCM_MEM_MONITOR configuration register\n\nRead-write, reset value `0x06`. Fields: [`R`](tcm_mem_monitor_conf::R), [`W`](tcm_mem_monitor_conf::W)."]
pub type TCM_MEM_MONITOR_CONF = crate::Reg<tcm_mem_monitor_conf::TCM_MEM_MONITOR_CONF_SPEC>;
#[doc = "TCM_MEM_MONITOR configuration register"]
pub mod tcm_mem_monitor_conf;
#[doc = "PSRAM_MEM_MONITOR configuration register\n\nRead-write, reset value `0x06`. Fields: [`R`](psram_mem_monitor_conf::R), [`W`](psram_mem_monitor_conf::W)."]
pub type PSRAM_MEM_MONITOR_CONF = crate::Reg<psram_mem_monitor_conf::PSRAM_MEM_MONITOR_CONF_SPEC>;
#[doc = "PSRAM_MEM_MONITOR configuration register"]
pub mod psram_mem_monitor_conf;
#[doc = "reset event bypass backdoor configuration register\n\nRead-write, reset value `0`. Fields: [`R`](reset_event_bypass::R), [`W`](reset_event_bypass::W)."]
pub type RESET_EVENT_BYPASS = crate::Reg<reset_event_bypass::RESET_EVENT_BYPASS_SPEC>;
#[doc = "reset event bypass backdoor configuration register"]
pub mod reset_event_bypass;
#[doc = "HP CORE0 & HP CORE1 memory power control register\n\nRead-write, reset value `0`. Fields: [`R`](hpcore_mem_lp_ctrl::R), [`W`](hpcore_mem_lp_ctrl::W)."]
pub type HPCORE_MEM_LP_CTRL = crate::Reg<hpcore_mem_lp_ctrl::HPCORE_MEM_LP_CTRL_SPEC>;
#[doc = "HP CORE0 & HP CORE1 memory power control register"]
pub mod hpcore_mem_lp_ctrl;
#[doc = "USB_OTG configuration register\n\nRead-write, reset value `0x05`. Fields: [`R`](usb_otg11_conf::R), [`W`](usb_otg11_conf::W)."]
pub type USB_OTG11_CONF = crate::Reg<usb_otg11_conf::USB_OTG11_CONF_SPEC>;
#[doc = "USB_OTG configuration register"]
pub mod usb_otg11_conf;
#[doc = "USB_OTG11 memory power control register\n\nRead-write, reset value `0`. Fields: [`R`](usb_otg11_mem_lp_ctrl::R), [`W`](usb_otg11_mem_lp_ctrl::W)."]
pub type USB_OTG11_MEM_LP_CTRL = crate::Reg<usb_otg11_mem_lp_ctrl::USB_OTG11_MEM_LP_CTRL_SPEC>;
#[doc = "USB_OTG11 memory power control register"]
pub mod usb_otg11_mem_lp_ctrl;
#[doc = "xxxx\n\nRead-write, reset value `0x0400`. Fields: [`R`](sdm_inv_phase_conf::R), [`W`](sdm_inv_phase_conf::W)."]
pub type SDM_INV_PHASE_CONF = crate::Reg<sdm_inv_phase_conf::SDM_INV_PHASE_CONF_SPEC>;
#[doc = "xxxx"]
pub mod sdm_inv_phase_conf;
#[doc = "USB_OTG configuration register\n\nRead-write, reset value `0x02`. Fields: [`R`](core1_conf::R), [`W`](core1_conf::W)."]
pub type CORE1_CONF = crate::Reg<core1_conf::CORE1_CONF_SPEC>;
#[doc = "USB_OTG configuration register"]
pub mod core1_conf;
#[doc = "I2C configuration register\n\nRead-write, reset value `0`. Fields: [`R`](i2c1_conf::R), [`W`](i2c1_conf::W)."]
pub type I2C1_CONF = crate::Reg<i2c1_conf::I2C1_CONF_SPEC>;
#[doc = "I2C configuration register"]
pub mod i2c1_conf;
#[doc = "PWM1 configuration register\n\nRead-write, reset value `0x04`. Fields: [`R`](pwm1_conf::R), [`W`](pwm1_conf::W)."]
pub type PWM1_CONF = crate::Reg<pwm1_conf::PWM1_CONF_SPEC>;
#[doc = "PWM1 configuration register"]
pub mod pwm1_conf;
#[doc = "PWM1_CLK configuration register\n\nRead-write, reset value `0x4000`. Fields: [`R`](pwm1_clk_conf::R), [`W`](pwm1_clk_conf::W)."]
pub type PWM1_CLK_CONF = crate::Reg<pwm1_clk_conf::PWM1_CLK_CONF_SPEC>;
#[doc = "PWM1_CLK configuration register"]
pub mod pwm1_clk_conf;
#[doc = "SPI3 configuration register\n\nRead-write, reset value `0x06`. Fields: [`R`](spi3_conf::R), [`W`](spi3_conf::W)."]
pub type SPI3_CONF = crate::Reg<spi3_conf::SPI3_CONF_SPEC>;
#[doc = "SPI3 configuration register"]
pub mod spi3_conf;
#[doc = "SPI3_CLKM configuration register\n\nRead-write, reset value `0`. Fields: [`R`](spi3_clkm_conf::R), [`W`](spi3_clkm_conf::W)."]
pub type SPI3_CLKM_CONF = crate::Reg<spi3_clkm_conf::SPI3_CLKM_CONF_SPEC>;
#[doc = "SPI3_CLKM configuration register"]
pub mod spi3_clkm_conf;
#[doc = "AUDIO_SAMPLE_RATE_FUNC_CLK configuration register\n\nRead-write, reset value `0x00c0_0000`. Fields: [`R`](asrc_func_clk_conf::R), [`W`](asrc_func_clk_conf::W)."]
pub type ASRC_FUNC_CLK_CONF = crate::Reg<asrc_func_clk_conf::ASRC_FUNC_CLK_CONF_SPEC>;
#[doc = "AUDIO_SAMPLE_RATE_FUNC_CLK configuration register"]
pub mod asrc_func_clk_conf;
#[doc = "bus clock gating bypass configuration register\n\nRead-write, reset value `0x0f`. Fields: [`R`](bus_clock_gate_bypass::R), [`W`](bus_clock_gate_bypass::W)."]
pub type BUS_CLOCK_GATE_BYPASS = crate::Reg<bus_clock_gate_bypass::BUS_CLOCK_GATE_BYPASS_SPEC>;
#[doc = "bus clock gating bypass configuration register"]
pub mod bus_clock_gate_bypass;
#[doc = "ZERO_DET configuration register\n\nRead-write, reset value `0x02`. Fields: [`R`](zero_det_conf::R), [`W`](zero_det_conf::W)."]
pub type ZERO_DET_CONF = crate::Reg<zero_det_conf::ZERO_DET_CONF_SPEC>;
#[doc = "ZERO_DET configuration register"]
pub mod zero_det_conf;
#[doc = "ZERO_DET_CLK configuration register\n\nRead-write, reset value `0`. Fields: [`R`](zero_det_clk_conf::R), [`W`](zero_det_clk_conf::W)."]
pub type ZERO_DET_CLK_CONF = crate::Reg<zero_det_clk_conf::ZERO_DET_CLK_CONF_SPEC>;
#[doc = "ZERO_DET_CLK configuration register"]
pub mod zero_det_clk_conf;
#[doc = "PCR clock gating configure register\n\nRead-write, reset value `0`. Fields: [`R`](rst_en::R), [`W`](rst_en::W)."]
pub type RST_EN = crate::Reg<rst_en::RST_EN_SPEC>;
#[doc = "PCR clock gating configure register"]
pub mod rst_en;
#[doc = "fpga debug register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](fpga_debug::R), [`W`](fpga_debug::W)."]
pub type FPGA_DEBUG = crate::Reg<fpga_debug::FPGA_DEBUG_SPEC>;
#[doc = "fpga debug register"]
pub mod fpga_debug;
#[doc = "PCR clock gating configure register\n\nRead-write, reset value `0`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "PCR clock gating configure register"]
pub mod clock_gate;
pub use crate::dma::{date, DATE};
