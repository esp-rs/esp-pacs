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
    pub const fn pro_boot_remap_ctrl(self) -> PRO_BOOT_REMAP_CTRL {
        unsafe { <PRO_BOOT_REMAP_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn app_boot_remap_ctrl(self) -> APP_BOOT_REMAP_CTRL {
        unsafe { <APP_BOOT_REMAP_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn access_check(self) -> ACCESS_CHECK {
        unsafe { <ACCESS_CHECK>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn pro_dport_apb_mask0(self) -> PRO_DPORT_APB_MASK0 {
        unsafe { <PRO_DPORT_APB_MASK0>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn pro_dport_apb_mask1(self) -> PRO_DPORT_APB_MASK1 {
        unsafe { <PRO_DPORT_APB_MASK1>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn app_dport_apb_mask0(self) -> APP_DPORT_APB_MASK0 {
        unsafe { <APP_DPORT_APB_MASK0>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn app_dport_apb_mask1(self) -> APP_DPORT_APB_MASK1 {
        unsafe { <APP_DPORT_APB_MASK1>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn peri_clk_en(self) -> PERI_CLK_EN {
        unsafe { <PERI_CLK_EN>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn peri_rst_en(self) -> PERI_RST_EN {
        unsafe { <PERI_RST_EN>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn wifi_bb_cfg(self) -> WIFI_BB_CFG {
        unsafe { <WIFI_BB_CFG>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn wifi_bb_cfg_2(self) -> WIFI_BB_CFG_2 {
        unsafe { <WIFI_BB_CFG_2>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn appcpu_ctrl_a(self) -> APPCPU_CTRL_A {
        unsafe { <APPCPU_CTRL_A>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - "]
    #[inline(always)]
    pub const fn appcpu_ctrl_b(self) -> APPCPU_CTRL_B {
        unsafe { <APPCPU_CTRL_B>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn appcpu_ctrl_c(self) -> APPCPU_CTRL_C {
        unsafe { <APPCPU_CTRL_C>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn appcpu_ctrl_d(self) -> APPCPU_CTRL_D {
        unsafe { <APPCPU_CTRL_D>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn cpu_per_conf(self) -> CPU_PER_CONF {
        unsafe { <CPU_PER_CONF>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn pro_cache_ctrl(self) -> PRO_CACHE_CTRL {
        unsafe { <PRO_CACHE_CTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn pro_cache_ctrl1(self) -> PRO_CACHE_CTRL1 {
        unsafe { <PRO_CACHE_CTRL1>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48..0x58 - "]
    #[inline(always)]
    pub const fn pro_cache_lock_addr(self, n: usize) -> PRO_CACHE_LOCK_ADDR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <PRO_CACHE_LOCK_ADDR>::from_ptr(self.ptr.wrapping_add(72 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x48..0x58 - "]
    #[inline(always)]
    pub fn pro_cache_lock_addr_iter(self) -> crate::ArrayIter<PRO_CACHE_LOCK_ADDR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(72), 4, 4) }
    }
    #[doc = "0x58 - "]
    #[inline(always)]
    pub const fn app_cache_ctrl(self) -> APP_CACHE_CTRL {
        unsafe { <APP_CACHE_CTRL>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - "]
    #[inline(always)]
    pub const fn app_cache_ctrl1(self) -> APP_CACHE_CTRL1 {
        unsafe { <APP_CACHE_CTRL1>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60..0x70 - "]
    #[inline(always)]
    pub const fn app_cache_lock_addr(self, n: usize) -> APP_CACHE_LOCK_ADDR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <APP_CACHE_LOCK_ADDR>::from_ptr(self.ptr.wrapping_add(96 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x60..0x70 - "]
    #[inline(always)]
    pub fn app_cache_lock_addr_iter(self) -> crate::ArrayIter<APP_CACHE_LOCK_ADDR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(96), 4, 4) }
    }
    #[doc = "0x70 - "]
    #[inline(always)]
    pub const fn tracemem_mux_mode(self) -> TRACEMEM_MUX_MODE {
        unsafe { <TRACEMEM_MUX_MODE>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - "]
    #[inline(always)]
    pub const fn pro_tracemem_ena(self) -> PRO_TRACEMEM_ENA {
        unsafe { <PRO_TRACEMEM_ENA>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - "]
    #[inline(always)]
    pub const fn app_tracemem_ena(self) -> APP_TRACEMEM_ENA {
        unsafe { <APP_TRACEMEM_ENA>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - "]
    #[inline(always)]
    pub const fn cache_mux_mode(self) -> CACHE_MUX_MODE {
        unsafe { <CACHE_MUX_MODE>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - "]
    #[inline(always)]
    pub const fn immu_page_mode(self) -> IMMU_PAGE_MODE {
        unsafe { <IMMU_PAGE_MODE>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - "]
    #[inline(always)]
    pub const fn dmmu_page_mode(self) -> DMMU_PAGE_MODE {
        unsafe { <DMMU_PAGE_MODE>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - "]
    #[inline(always)]
    pub const fn rom_mpu_ena(self) -> ROM_MPU_ENA {
        unsafe { <ROM_MPU_ENA>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - "]
    #[inline(always)]
    pub const fn mem_pd_mask(self) -> MEM_PD_MASK {
        unsafe { <MEM_PD_MASK>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - "]
    #[inline(always)]
    pub const fn rom_pd_ctrl(self) -> ROM_PD_CTRL {
        unsafe { <ROM_PD_CTRL>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - "]
    #[inline(always)]
    pub const fn rom_fo_ctrl(self) -> ROM_FO_CTRL {
        unsafe { <ROM_FO_CTRL>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - "]
    #[inline(always)]
    pub const fn sram_pd_ctrl_0(self) -> SRAM_PD_CTRL_0 {
        unsafe { <SRAM_PD_CTRL_0>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - "]
    #[inline(always)]
    pub const fn sram_pd_ctrl_1(self) -> SRAM_PD_CTRL_1 {
        unsafe { <SRAM_PD_CTRL_1>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - "]
    #[inline(always)]
    pub const fn sram_fo_ctrl_0(self) -> SRAM_FO_CTRL_0 {
        unsafe { <SRAM_FO_CTRL_0>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - "]
    #[inline(always)]
    pub const fn sram_fo_ctrl_1(self) -> SRAM_FO_CTRL_1 {
        unsafe { <SRAM_FO_CTRL_1>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - "]
    #[inline(always)]
    pub const fn iram_dram_ahb_sel(self) -> IRAM_DRAM_AHB_SEL {
        unsafe { <IRAM_DRAM_AHB_SEL>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - "]
    #[inline(always)]
    pub const fn tag_fo_ctrl(self) -> TAG_FO_CTRL {
        unsafe { <TAG_FO_CTRL>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - "]
    #[inline(always)]
    pub const fn ahb_lite_mask(self) -> AHB_LITE_MASK {
        unsafe { <AHB_LITE_MASK>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - "]
    #[inline(always)]
    pub const fn ahb_mpu_table_0(self) -> AHB_MPU_TABLE_0 {
        unsafe { <AHB_MPU_TABLE_0>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - "]
    #[inline(always)]
    pub const fn ahb_mpu_table_1(self) -> AHB_MPU_TABLE_1 {
        unsafe { <AHB_MPU_TABLE_1>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - "]
    #[inline(always)]
    pub const fn host_inf_sel(self) -> HOST_INF_SEL {
        unsafe { <HOST_INF_SEL>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - "]
    #[inline(always)]
    pub const fn perip_clk_en(self) -> PERIP_CLK_EN {
        unsafe { <PERIP_CLK_EN>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - "]
    #[inline(always)]
    pub const fn perip_rst_en(self) -> PERIP_RST_EN {
        unsafe { <PERIP_RST_EN>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - "]
    #[inline(always)]
    pub const fn slave_spi_config(self) -> SLAVE_SPI_CONFIG {
        unsafe { <SLAVE_SPI_CONFIG>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - "]
    #[inline(always)]
    pub const fn wifi_clk_en(self) -> WIFI_CLK_EN {
        unsafe { <WIFI_CLK_EN>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - Wifi peripheral reset control"]
    #[inline(always)]
    pub const fn wifi_rst_en(self) -> WIFI_RST_EN {
        unsafe { <WIFI_RST_EN>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - "]
    #[inline(always)]
    pub const fn bt_lpck_div_int(self) -> BT_LPCK_DIV_INT {
        unsafe { <BT_LPCK_DIV_INT>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - "]
    #[inline(always)]
    pub const fn bt_lpck_div_frac(self) -> BT_LPCK_DIV_FRAC {
        unsafe { <BT_LPCK_DIV_FRAC>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc..0xec - "]
    #[inline(always)]
    pub const fn cpu_intr_from_cpu(self, n: usize) -> CPU_INTR_FROM_CPU {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CPU_INTR_FROM_CPU>::from_ptr(self.ptr.wrapping_add(220 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xdc..0xec - "]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_iter(self) -> crate::ArrayIter<CPU_INTR_FROM_CPU> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(220), 4, 4) }
    }
    #[doc = "0xec..0xf8 - "]
    #[inline(always)]
    pub const fn core_0_intr_status(self, n: usize) -> CORE_0_INTR_STATUS {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <CORE_0_INTR_STATUS>::from_ptr(self.ptr.wrapping_add(236 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xec..0xf8 - "]
    #[inline(always)]
    pub fn core_0_intr_status_iter(self) -> crate::ArrayIter<CORE_0_INTR_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(236), 4, 3) }
    }
    #[doc = "0xf8..0x104 - "]
    #[inline(always)]
    pub const fn core_1_intr_status(self, n: usize) -> CORE_1_INTR_STATUS {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <CORE_1_INTR_STATUS>::from_ptr(self.ptr.wrapping_add(248 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xf8..0x104 - "]
    #[inline(always)]
    pub fn core_1_intr_status_iter(self) -> crate::ArrayIter<CORE_1_INTR_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(248), 4, 3) }
    }
    #[doc = "0x104..0x218 - "]
    #[inline(always)]
    pub const fn core_0_intr_map(self, n: usize) -> CORE_0_INTR_MAP {
        #[allow(clippy::no_effect)]
        [(); 69][n];
        unsafe { <CORE_0_INTR_MAP>::from_ptr(self.ptr.wrapping_add(260 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x104..0x218 - "]
    #[inline(always)]
    pub fn core_0_intr_map_iter(self) -> crate::ArrayIter<CORE_0_INTR_MAP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(260), 4, 69) }
    }
    #[doc = "0x218..0x32c - "]
    #[inline(always)]
    pub const fn core_1_intr_map(self, n: usize) -> CORE_1_INTR_MAP {
        #[allow(clippy::no_effect)]
        [(); 69][n];
        unsafe { <CORE_1_INTR_MAP>::from_ptr(self.ptr.wrapping_add(536 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x218..0x32c - "]
    #[inline(always)]
    pub fn core_1_intr_map_iter(self) -> crate::ArrayIter<CORE_1_INTR_MAP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(536), 4, 69) }
    }
    #[doc = "0x32c - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_uart(self) -> AHBLITE_MPU_TABLE_UART {
        unsafe { <AHBLITE_MPU_TABLE_UART>::from_ptr(self.ptr.wrapping_add(812).cast()) }
    }
    #[doc = "0x330 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_spi1(self) -> AHBLITE_MPU_TABLE_SPI1 {
        unsafe { <AHBLITE_MPU_TABLE_SPI1>::from_ptr(self.ptr.wrapping_add(816).cast()) }
    }
    #[doc = "0x334 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_spi0(self) -> AHBLITE_MPU_TABLE_SPI0 {
        unsafe { <AHBLITE_MPU_TABLE_SPI0>::from_ptr(self.ptr.wrapping_add(820).cast()) }
    }
    #[doc = "0x338 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_gpio(self) -> AHBLITE_MPU_TABLE_GPIO {
        unsafe { <AHBLITE_MPU_TABLE_GPIO>::from_ptr(self.ptr.wrapping_add(824).cast()) }
    }
    #[doc = "0x33c - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_fe2(self) -> AHBLITE_MPU_TABLE_FE2 {
        unsafe { <AHBLITE_MPU_TABLE_FE2>::from_ptr(self.ptr.wrapping_add(828).cast()) }
    }
    #[doc = "0x340 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_fe(self) -> AHBLITE_MPU_TABLE_FE {
        unsafe { <AHBLITE_MPU_TABLE_FE>::from_ptr(self.ptr.wrapping_add(832).cast()) }
    }
    #[doc = "0x344 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_timer(self) -> AHBLITE_MPU_TABLE_TIMER {
        unsafe { <AHBLITE_MPU_TABLE_TIMER>::from_ptr(self.ptr.wrapping_add(836).cast()) }
    }
    #[doc = "0x348 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_rtc(self) -> AHBLITE_MPU_TABLE_RTC {
        unsafe { <AHBLITE_MPU_TABLE_RTC>::from_ptr(self.ptr.wrapping_add(840).cast()) }
    }
    #[doc = "0x34c - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_io_mux(self) -> AHBLITE_MPU_TABLE_IO_MUX {
        unsafe { <AHBLITE_MPU_TABLE_IO_MUX>::from_ptr(self.ptr.wrapping_add(844).cast()) }
    }
    #[doc = "0x350 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_wdg(self) -> AHBLITE_MPU_TABLE_WDG {
        unsafe { <AHBLITE_MPU_TABLE_WDG>::from_ptr(self.ptr.wrapping_add(848).cast()) }
    }
    #[doc = "0x354 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_hinf(self) -> AHBLITE_MPU_TABLE_HINF {
        unsafe { <AHBLITE_MPU_TABLE_HINF>::from_ptr(self.ptr.wrapping_add(852).cast()) }
    }
    #[doc = "0x358 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_uhci1(self) -> AHBLITE_MPU_TABLE_UHCI1 {
        unsafe { <AHBLITE_MPU_TABLE_UHCI1>::from_ptr(self.ptr.wrapping_add(856).cast()) }
    }
    #[doc = "0x35c - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_misc(self) -> AHBLITE_MPU_TABLE_MISC {
        unsafe { <AHBLITE_MPU_TABLE_MISC>::from_ptr(self.ptr.wrapping_add(860).cast()) }
    }
    #[doc = "0x360 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_i2c(self) -> AHBLITE_MPU_TABLE_I2C {
        unsafe { <AHBLITE_MPU_TABLE_I2C>::from_ptr(self.ptr.wrapping_add(864).cast()) }
    }
    #[doc = "0x364 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_i2s0(self) -> AHBLITE_MPU_TABLE_I2S0 {
        unsafe { <AHBLITE_MPU_TABLE_I2S0>::from_ptr(self.ptr.wrapping_add(868).cast()) }
    }
    #[doc = "0x368 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_uart1(self) -> AHBLITE_MPU_TABLE_UART1 {
        unsafe { <AHBLITE_MPU_TABLE_UART1>::from_ptr(self.ptr.wrapping_add(872).cast()) }
    }
    #[doc = "0x36c - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_bt(self) -> AHBLITE_MPU_TABLE_BT {
        unsafe { <AHBLITE_MPU_TABLE_BT>::from_ptr(self.ptr.wrapping_add(876).cast()) }
    }
    #[doc = "0x370 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_bt_buffer(self) -> AHBLITE_MPU_TABLE_BT_BUFFER {
        unsafe { <AHBLITE_MPU_TABLE_BT_BUFFER>::from_ptr(self.ptr.wrapping_add(880).cast()) }
    }
    #[doc = "0x374 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_i2c_ext0(self) -> AHBLITE_MPU_TABLE_I2C_EXT0 {
        unsafe { <AHBLITE_MPU_TABLE_I2C_EXT0>::from_ptr(self.ptr.wrapping_add(884).cast()) }
    }
    #[doc = "0x378 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_uhci0(self) -> AHBLITE_MPU_TABLE_UHCI0 {
        unsafe { <AHBLITE_MPU_TABLE_UHCI0>::from_ptr(self.ptr.wrapping_add(888).cast()) }
    }
    #[doc = "0x37c - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_slchost(self) -> AHBLITE_MPU_TABLE_SLCHOST {
        unsafe { <AHBLITE_MPU_TABLE_SLCHOST>::from_ptr(self.ptr.wrapping_add(892).cast()) }
    }
    #[doc = "0x380 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_rmt(self) -> AHBLITE_MPU_TABLE_RMT {
        unsafe { <AHBLITE_MPU_TABLE_RMT>::from_ptr(self.ptr.wrapping_add(896).cast()) }
    }
    #[doc = "0x384 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_pcnt(self) -> AHBLITE_MPU_TABLE_PCNT {
        unsafe { <AHBLITE_MPU_TABLE_PCNT>::from_ptr(self.ptr.wrapping_add(900).cast()) }
    }
    #[doc = "0x388 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_slc(self) -> AHBLITE_MPU_TABLE_SLC {
        unsafe { <AHBLITE_MPU_TABLE_SLC>::from_ptr(self.ptr.wrapping_add(904).cast()) }
    }
    #[doc = "0x38c - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_ledc(self) -> AHBLITE_MPU_TABLE_LEDC {
        unsafe { <AHBLITE_MPU_TABLE_LEDC>::from_ptr(self.ptr.wrapping_add(908).cast()) }
    }
    #[doc = "0x390 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_efuse(self) -> AHBLITE_MPU_TABLE_EFUSE {
        unsafe { <AHBLITE_MPU_TABLE_EFUSE>::from_ptr(self.ptr.wrapping_add(912).cast()) }
    }
    #[doc = "0x394 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_spi_encrypt(self) -> AHBLITE_MPU_TABLE_SPI_ENCRYPT {
        unsafe { <AHBLITE_MPU_TABLE_SPI_ENCRYPT>::from_ptr(self.ptr.wrapping_add(916).cast()) }
    }
    #[doc = "0x398 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_bb(self) -> AHBLITE_MPU_TABLE_BB {
        unsafe { <AHBLITE_MPU_TABLE_BB>::from_ptr(self.ptr.wrapping_add(920).cast()) }
    }
    #[doc = "0x39c - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_pwm0(self) -> AHBLITE_MPU_TABLE_PWM0 {
        unsafe { <AHBLITE_MPU_TABLE_PWM0>::from_ptr(self.ptr.wrapping_add(924).cast()) }
    }
    #[doc = "0x3a0 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_timergroup(self) -> AHBLITE_MPU_TABLE_TIMERGROUP {
        unsafe { <AHBLITE_MPU_TABLE_TIMERGROUP>::from_ptr(self.ptr.wrapping_add(928).cast()) }
    }
    #[doc = "0x3a4 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_timergroup1(self) -> AHBLITE_MPU_TABLE_TIMERGROUP1 {
        unsafe { <AHBLITE_MPU_TABLE_TIMERGROUP1>::from_ptr(self.ptr.wrapping_add(932).cast()) }
    }
    #[doc = "0x3a8 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_spi2(self) -> AHBLITE_MPU_TABLE_SPI2 {
        unsafe { <AHBLITE_MPU_TABLE_SPI2>::from_ptr(self.ptr.wrapping_add(936).cast()) }
    }
    #[doc = "0x3ac - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_spi3(self) -> AHBLITE_MPU_TABLE_SPI3 {
        unsafe { <AHBLITE_MPU_TABLE_SPI3>::from_ptr(self.ptr.wrapping_add(940).cast()) }
    }
    #[doc = "0x3b0 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_apb_ctrl(self) -> AHBLITE_MPU_TABLE_APB_CTRL {
        unsafe { <AHBLITE_MPU_TABLE_APB_CTRL>::from_ptr(self.ptr.wrapping_add(944).cast()) }
    }
    #[doc = "0x3b4 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_i2c_ext1(self) -> AHBLITE_MPU_TABLE_I2C_EXT1 {
        unsafe { <AHBLITE_MPU_TABLE_I2C_EXT1>::from_ptr(self.ptr.wrapping_add(948).cast()) }
    }
    #[doc = "0x3b8 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_sdio_host(self) -> AHBLITE_MPU_TABLE_SDIO_HOST {
        unsafe { <AHBLITE_MPU_TABLE_SDIO_HOST>::from_ptr(self.ptr.wrapping_add(952).cast()) }
    }
    #[doc = "0x3bc - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_emac(self) -> AHBLITE_MPU_TABLE_EMAC {
        unsafe { <AHBLITE_MPU_TABLE_EMAC>::from_ptr(self.ptr.wrapping_add(956).cast()) }
    }
    #[doc = "0x3c0 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_can(self) -> AHBLITE_MPU_TABLE_CAN {
        unsafe { <AHBLITE_MPU_TABLE_CAN>::from_ptr(self.ptr.wrapping_add(960).cast()) }
    }
    #[doc = "0x3c4 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_pwm1(self) -> AHBLITE_MPU_TABLE_PWM1 {
        unsafe { <AHBLITE_MPU_TABLE_PWM1>::from_ptr(self.ptr.wrapping_add(964).cast()) }
    }
    #[doc = "0x3c8 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_i2s1(self) -> AHBLITE_MPU_TABLE_I2S1 {
        unsafe { <AHBLITE_MPU_TABLE_I2S1>::from_ptr(self.ptr.wrapping_add(968).cast()) }
    }
    #[doc = "0x3cc - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_uart2(self) -> AHBLITE_MPU_TABLE_UART2 {
        unsafe { <AHBLITE_MPU_TABLE_UART2>::from_ptr(self.ptr.wrapping_add(972).cast()) }
    }
    #[doc = "0x3d0 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_pwm2(self) -> AHBLITE_MPU_TABLE_PWM2 {
        unsafe { <AHBLITE_MPU_TABLE_PWM2>::from_ptr(self.ptr.wrapping_add(976).cast()) }
    }
    #[doc = "0x3d4 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_pwm3(self) -> AHBLITE_MPU_TABLE_PWM3 {
        unsafe { <AHBLITE_MPU_TABLE_PWM3>::from_ptr(self.ptr.wrapping_add(980).cast()) }
    }
    #[doc = "0x3d8 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_rwbt(self) -> AHBLITE_MPU_TABLE_RWBT {
        unsafe { <AHBLITE_MPU_TABLE_RWBT>::from_ptr(self.ptr.wrapping_add(984).cast()) }
    }
    #[doc = "0x3dc - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_btmac(self) -> AHBLITE_MPU_TABLE_BTMAC {
        unsafe { <AHBLITE_MPU_TABLE_BTMAC>::from_ptr(self.ptr.wrapping_add(988).cast()) }
    }
    #[doc = "0x3e0 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_wifimac(self) -> AHBLITE_MPU_TABLE_WIFIMAC {
        unsafe { <AHBLITE_MPU_TABLE_WIFIMAC>::from_ptr(self.ptr.wrapping_add(992).cast()) }
    }
    #[doc = "0x3e4 - "]
    #[inline(always)]
    pub const fn ahblite_mpu_table_pwr(self) -> AHBLITE_MPU_TABLE_PWR {
        unsafe { <AHBLITE_MPU_TABLE_PWR>::from_ptr(self.ptr.wrapping_add(996).cast()) }
    }
    #[doc = "0x3e8 - "]
    #[inline(always)]
    pub const fn mem_access_dbug0(self) -> MEM_ACCESS_DBUG0 {
        unsafe { <MEM_ACCESS_DBUG0>::from_ptr(self.ptr.wrapping_add(1000).cast()) }
    }
    #[doc = "0x3ec - "]
    #[inline(always)]
    pub const fn mem_access_dbug1(self) -> MEM_ACCESS_DBUG1 {
        unsafe { <MEM_ACCESS_DBUG1>::from_ptr(self.ptr.wrapping_add(1004).cast()) }
    }
    #[doc = "0x3f0 - "]
    #[inline(always)]
    pub const fn pro_dcache_dbug0(self) -> PRO_DCACHE_DBUG0 {
        unsafe { <PRO_DCACHE_DBUG0>::from_ptr(self.ptr.wrapping_add(1008).cast()) }
    }
    #[doc = "0x3f4 - "]
    #[inline(always)]
    pub const fn pro_dcache_dbug1(self) -> PRO_DCACHE_DBUG1 {
        unsafe { <PRO_DCACHE_DBUG1>::from_ptr(self.ptr.wrapping_add(1012).cast()) }
    }
    #[doc = "0x3f8 - "]
    #[inline(always)]
    pub const fn pro_dcache_dbug2(self) -> PRO_DCACHE_DBUG2 {
        unsafe { <PRO_DCACHE_DBUG2>::from_ptr(self.ptr.wrapping_add(1016).cast()) }
    }
    #[doc = "0x3fc - "]
    #[inline(always)]
    pub const fn pro_dcache_dbug3(self) -> PRO_DCACHE_DBUG3 {
        unsafe { <PRO_DCACHE_DBUG3>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
    #[doc = "0x400 - "]
    #[inline(always)]
    pub const fn pro_dcache_dbug4(self) -> PRO_DCACHE_DBUG4 {
        unsafe { <PRO_DCACHE_DBUG4>::from_ptr(self.ptr.wrapping_add(1024).cast()) }
    }
    #[doc = "0x404 - "]
    #[inline(always)]
    pub const fn pro_dcache_dbug5(self) -> PRO_DCACHE_DBUG5 {
        unsafe { <PRO_DCACHE_DBUG5>::from_ptr(self.ptr.wrapping_add(1028).cast()) }
    }
    #[doc = "0x408 - "]
    #[inline(always)]
    pub const fn pro_dcache_dbug6(self) -> PRO_DCACHE_DBUG6 {
        unsafe { <PRO_DCACHE_DBUG6>::from_ptr(self.ptr.wrapping_add(1032).cast()) }
    }
    #[doc = "0x40c - "]
    #[inline(always)]
    pub const fn pro_dcache_dbug7(self) -> PRO_DCACHE_DBUG7 {
        unsafe { <PRO_DCACHE_DBUG7>::from_ptr(self.ptr.wrapping_add(1036).cast()) }
    }
    #[doc = "0x410 - "]
    #[inline(always)]
    pub const fn pro_dcache_dbug8(self) -> PRO_DCACHE_DBUG8 {
        unsafe { <PRO_DCACHE_DBUG8>::from_ptr(self.ptr.wrapping_add(1040).cast()) }
    }
    #[doc = "0x414 - "]
    #[inline(always)]
    pub const fn pro_dcache_dbug9(self) -> PRO_DCACHE_DBUG9 {
        unsafe { <PRO_DCACHE_DBUG9>::from_ptr(self.ptr.wrapping_add(1044).cast()) }
    }
    #[doc = "0x418 - "]
    #[inline(always)]
    pub const fn app_dcache_dbug0(self) -> APP_DCACHE_DBUG0 {
        unsafe { <APP_DCACHE_DBUG0>::from_ptr(self.ptr.wrapping_add(1048).cast()) }
    }
    #[doc = "0x41c - "]
    #[inline(always)]
    pub const fn app_dcache_dbug1(self) -> APP_DCACHE_DBUG1 {
        unsafe { <APP_DCACHE_DBUG1>::from_ptr(self.ptr.wrapping_add(1052).cast()) }
    }
    #[doc = "0x420 - "]
    #[inline(always)]
    pub const fn app_dcache_dbug2(self) -> APP_DCACHE_DBUG2 {
        unsafe { <APP_DCACHE_DBUG2>::from_ptr(self.ptr.wrapping_add(1056).cast()) }
    }
    #[doc = "0x424 - "]
    #[inline(always)]
    pub const fn app_dcache_dbug3(self) -> APP_DCACHE_DBUG3 {
        unsafe { <APP_DCACHE_DBUG3>::from_ptr(self.ptr.wrapping_add(1060).cast()) }
    }
    #[doc = "0x428 - "]
    #[inline(always)]
    pub const fn app_dcache_dbug4(self) -> APP_DCACHE_DBUG4 {
        unsafe { <APP_DCACHE_DBUG4>::from_ptr(self.ptr.wrapping_add(1064).cast()) }
    }
    #[doc = "0x42c - "]
    #[inline(always)]
    pub const fn app_dcache_dbug5(self) -> APP_DCACHE_DBUG5 {
        unsafe { <APP_DCACHE_DBUG5>::from_ptr(self.ptr.wrapping_add(1068).cast()) }
    }
    #[doc = "0x430 - "]
    #[inline(always)]
    pub const fn app_dcache_dbug6(self) -> APP_DCACHE_DBUG6 {
        unsafe { <APP_DCACHE_DBUG6>::from_ptr(self.ptr.wrapping_add(1072).cast()) }
    }
    #[doc = "0x434 - "]
    #[inline(always)]
    pub const fn app_dcache_dbug7(self) -> APP_DCACHE_DBUG7 {
        unsafe { <APP_DCACHE_DBUG7>::from_ptr(self.ptr.wrapping_add(1076).cast()) }
    }
    #[doc = "0x438 - "]
    #[inline(always)]
    pub const fn app_dcache_dbug8(self) -> APP_DCACHE_DBUG8 {
        unsafe { <APP_DCACHE_DBUG8>::from_ptr(self.ptr.wrapping_add(1080).cast()) }
    }
    #[doc = "0x43c - "]
    #[inline(always)]
    pub const fn app_dcache_dbug9(self) -> APP_DCACHE_DBUG9 {
        unsafe { <APP_DCACHE_DBUG9>::from_ptr(self.ptr.wrapping_add(1084).cast()) }
    }
    #[doc = "0x440 - "]
    #[inline(always)]
    pub const fn pro_cpu_record_ctrl(self) -> PRO_CPU_RECORD_CTRL {
        unsafe { <PRO_CPU_RECORD_CTRL>::from_ptr(self.ptr.wrapping_add(1088).cast()) }
    }
    #[doc = "0x444 - "]
    #[inline(always)]
    pub const fn pro_cpu_record_status(self) -> PRO_CPU_RECORD_STATUS {
        unsafe { <PRO_CPU_RECORD_STATUS>::from_ptr(self.ptr.wrapping_add(1092).cast()) }
    }
    #[doc = "0x448 - "]
    #[inline(always)]
    pub const fn pro_cpu_record_pid(self) -> PRO_CPU_RECORD_PID {
        unsafe { <PRO_CPU_RECORD_PID>::from_ptr(self.ptr.wrapping_add(1096).cast()) }
    }
    #[doc = "0x44c - "]
    #[inline(always)]
    pub const fn pro_cpu_record_pdebuginst(self) -> PRO_CPU_RECORD_PDEBUGINST {
        unsafe { <PRO_CPU_RECORD_PDEBUGINST>::from_ptr(self.ptr.wrapping_add(1100).cast()) }
    }
    #[doc = "0x450 - "]
    #[inline(always)]
    pub const fn pro_cpu_record_pdebugstatus(self) -> PRO_CPU_RECORD_PDEBUGSTATUS {
        unsafe { <PRO_CPU_RECORD_PDEBUGSTATUS>::from_ptr(self.ptr.wrapping_add(1104).cast()) }
    }
    #[doc = "0x454 - "]
    #[inline(always)]
    pub const fn pro_cpu_record_pdebugdata(self) -> PRO_CPU_RECORD_PDEBUGDATA {
        unsafe { <PRO_CPU_RECORD_PDEBUGDATA>::from_ptr(self.ptr.wrapping_add(1108).cast()) }
    }
    #[doc = "0x458 - "]
    #[inline(always)]
    pub const fn pro_cpu_record_pdebugpc(self) -> PRO_CPU_RECORD_PDEBUGPC {
        unsafe { <PRO_CPU_RECORD_PDEBUGPC>::from_ptr(self.ptr.wrapping_add(1112).cast()) }
    }
    #[doc = "0x45c - "]
    #[inline(always)]
    pub const fn pro_cpu_record_pdebugls0stat(self) -> PRO_CPU_RECORD_PDEBUGLS0STAT {
        unsafe { <PRO_CPU_RECORD_PDEBUGLS0STAT>::from_ptr(self.ptr.wrapping_add(1116).cast()) }
    }
    #[doc = "0x460 - "]
    #[inline(always)]
    pub const fn pro_cpu_record_pdebugls0addr(self) -> PRO_CPU_RECORD_PDEBUGLS0ADDR {
        unsafe { <PRO_CPU_RECORD_PDEBUGLS0ADDR>::from_ptr(self.ptr.wrapping_add(1120).cast()) }
    }
    #[doc = "0x464 - "]
    #[inline(always)]
    pub const fn pro_cpu_record_pdebugls0data(self) -> PRO_CPU_RECORD_PDEBUGLS0DATA {
        unsafe { <PRO_CPU_RECORD_PDEBUGLS0DATA>::from_ptr(self.ptr.wrapping_add(1124).cast()) }
    }
    #[doc = "0x468 - "]
    #[inline(always)]
    pub const fn app_cpu_record_ctrl(self) -> APP_CPU_RECORD_CTRL {
        unsafe { <APP_CPU_RECORD_CTRL>::from_ptr(self.ptr.wrapping_add(1128).cast()) }
    }
    #[doc = "0x46c - "]
    #[inline(always)]
    pub const fn app_cpu_record_status(self) -> APP_CPU_RECORD_STATUS {
        unsafe { <APP_CPU_RECORD_STATUS>::from_ptr(self.ptr.wrapping_add(1132).cast()) }
    }
    #[doc = "0x470 - "]
    #[inline(always)]
    pub const fn app_cpu_record_pid(self) -> APP_CPU_RECORD_PID {
        unsafe { <APP_CPU_RECORD_PID>::from_ptr(self.ptr.wrapping_add(1136).cast()) }
    }
    #[doc = "0x474 - "]
    #[inline(always)]
    pub const fn app_cpu_record_pdebuginst(self) -> APP_CPU_RECORD_PDEBUGINST {
        unsafe { <APP_CPU_RECORD_PDEBUGINST>::from_ptr(self.ptr.wrapping_add(1140).cast()) }
    }
    #[doc = "0x478 - "]
    #[inline(always)]
    pub const fn app_cpu_record_pdebugstatus(self) -> APP_CPU_RECORD_PDEBUGSTATUS {
        unsafe { <APP_CPU_RECORD_PDEBUGSTATUS>::from_ptr(self.ptr.wrapping_add(1144).cast()) }
    }
    #[doc = "0x47c - "]
    #[inline(always)]
    pub const fn app_cpu_record_pdebugdata(self) -> APP_CPU_RECORD_PDEBUGDATA {
        unsafe { <APP_CPU_RECORD_PDEBUGDATA>::from_ptr(self.ptr.wrapping_add(1148).cast()) }
    }
    #[doc = "0x480 - "]
    #[inline(always)]
    pub const fn app_cpu_record_pdebugpc(self) -> APP_CPU_RECORD_PDEBUGPC {
        unsafe { <APP_CPU_RECORD_PDEBUGPC>::from_ptr(self.ptr.wrapping_add(1152).cast()) }
    }
    #[doc = "0x484 - "]
    #[inline(always)]
    pub const fn app_cpu_record_pdebugls0stat(self) -> APP_CPU_RECORD_PDEBUGLS0STAT {
        unsafe { <APP_CPU_RECORD_PDEBUGLS0STAT>::from_ptr(self.ptr.wrapping_add(1156).cast()) }
    }
    #[doc = "0x488 - "]
    #[inline(always)]
    pub const fn app_cpu_record_pdebugls0addr(self) -> APP_CPU_RECORD_PDEBUGLS0ADDR {
        unsafe { <APP_CPU_RECORD_PDEBUGLS0ADDR>::from_ptr(self.ptr.wrapping_add(1160).cast()) }
    }
    #[doc = "0x48c - "]
    #[inline(always)]
    pub const fn app_cpu_record_pdebugls0data(self) -> APP_CPU_RECORD_PDEBUGLS0DATA {
        unsafe { <APP_CPU_RECORD_PDEBUGLS0DATA>::from_ptr(self.ptr.wrapping_add(1164).cast()) }
    }
    #[doc = "0x490 - "]
    #[inline(always)]
    pub const fn rsa_pd_ctrl(self) -> RSA_PD_CTRL {
        unsafe { <RSA_PD_CTRL>::from_ptr(self.ptr.wrapping_add(1168).cast()) }
    }
    #[doc = "0x494 - "]
    #[inline(always)]
    pub const fn rom_mpu_table0(self) -> ROM_MPU_TABLE0 {
        unsafe { <ROM_MPU_TABLE0>::from_ptr(self.ptr.wrapping_add(1172).cast()) }
    }
    #[doc = "0x498 - "]
    #[inline(always)]
    pub const fn rom_mpu_table1(self) -> ROM_MPU_TABLE1 {
        unsafe { <ROM_MPU_TABLE1>::from_ptr(self.ptr.wrapping_add(1176).cast()) }
    }
    #[doc = "0x49c - "]
    #[inline(always)]
    pub const fn rom_mpu_table2(self) -> ROM_MPU_TABLE2 {
        unsafe { <ROM_MPU_TABLE2>::from_ptr(self.ptr.wrapping_add(1180).cast()) }
    }
    #[doc = "0x4a0 - "]
    #[inline(always)]
    pub const fn rom_mpu_table3(self) -> ROM_MPU_TABLE3 {
        unsafe { <ROM_MPU_TABLE3>::from_ptr(self.ptr.wrapping_add(1184).cast()) }
    }
    #[doc = "0x4a4..0x504 - "]
    #[inline(always)]
    pub const fn shrom_mpu_table(self, n: usize) -> SHROM_MPU_TABLE {
        #[allow(clippy::no_effect)]
        [(); 24][n];
        unsafe { <SHROM_MPU_TABLE>::from_ptr(self.ptr.wrapping_add(1188 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x4a4..0x504 - "]
    #[inline(always)]
    pub fn shrom_mpu_table_iter(self) -> crate::ArrayIter<SHROM_MPU_TABLE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1188), 4, 24) }
    }
    #[doc = "0x504..0x544 - "]
    #[inline(always)]
    pub const fn immu_table(self, n: usize) -> IMMU_TABLE {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <IMMU_TABLE>::from_ptr(self.ptr.wrapping_add(1284 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x504..0x544 - "]
    #[inline(always)]
    pub fn immu_table_iter(self) -> crate::ArrayIter<IMMU_TABLE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1284), 4, 16) }
    }
    #[doc = "0x544..0x584 - "]
    #[inline(always)]
    pub const fn dmmu_table(self, n: usize) -> DMMU_TABLE {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <DMMU_TABLE>::from_ptr(self.ptr.wrapping_add(1348 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x544..0x584 - "]
    #[inline(always)]
    pub fn dmmu_table_iter(self) -> crate::ArrayIter<DMMU_TABLE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1348), 4, 16) }
    }
    #[doc = "0x584 - "]
    #[inline(always)]
    pub const fn pro_intrusion_ctrl(self) -> PRO_INTRUSION_CTRL {
        unsafe { <PRO_INTRUSION_CTRL>::from_ptr(self.ptr.wrapping_add(1412).cast()) }
    }
    #[doc = "0x588 - "]
    #[inline(always)]
    pub const fn pro_intrusion_status(self) -> PRO_INTRUSION_STATUS {
        unsafe { <PRO_INTRUSION_STATUS>::from_ptr(self.ptr.wrapping_add(1416).cast()) }
    }
    #[doc = "0x58c - "]
    #[inline(always)]
    pub const fn app_intrusion_ctrl(self) -> APP_INTRUSION_CTRL {
        unsafe { <APP_INTRUSION_CTRL>::from_ptr(self.ptr.wrapping_add(1420).cast()) }
    }
    #[doc = "0x590 - "]
    #[inline(always)]
    pub const fn app_intrusion_status(self) -> APP_INTRUSION_STATUS {
        unsafe { <APP_INTRUSION_STATUS>::from_ptr(self.ptr.wrapping_add(1424).cast()) }
    }
    #[doc = "0x594 - "]
    #[inline(always)]
    pub const fn front_end_mem_pd(self) -> FRONT_END_MEM_PD {
        unsafe { <FRONT_END_MEM_PD>::from_ptr(self.ptr.wrapping_add(1428).cast()) }
    }
    #[doc = "0x598 - "]
    #[inline(always)]
    pub const fn mmu_ia_int_en(self) -> MMU_IA_INT_EN {
        unsafe { <MMU_IA_INT_EN>::from_ptr(self.ptr.wrapping_add(1432).cast()) }
    }
    #[doc = "0x59c - "]
    #[inline(always)]
    pub const fn mpu_ia_int_en(self) -> MPU_IA_INT_EN {
        unsafe { <MPU_IA_INT_EN>::from_ptr(self.ptr.wrapping_add(1436).cast()) }
    }
    #[doc = "0x5a0 - "]
    #[inline(always)]
    pub const fn cache_ia_int_en(self) -> CACHE_IA_INT_EN {
        unsafe { <CACHE_IA_INT_EN>::from_ptr(self.ptr.wrapping_add(1440).cast()) }
    }
    #[doc = "0x5a4 - "]
    #[inline(always)]
    pub const fn secure_boot_ctrl(self) -> SECURE_BOOT_CTRL {
        unsafe { <SECURE_BOOT_CTRL>::from_ptr(self.ptr.wrapping_add(1444).cast()) }
    }
    #[doc = "0x5a8 - "]
    #[inline(always)]
    pub const fn spi_dma_chan_sel(self) -> SPI_DMA_CHAN_SEL {
        unsafe { <SPI_DMA_CHAN_SEL>::from_ptr(self.ptr.wrapping_add(1448).cast()) }
    }
    #[doc = "0x5ac - "]
    #[inline(always)]
    pub const fn pro_vecbase_ctrl(self) -> PRO_VECBASE_CTRL {
        unsafe { <PRO_VECBASE_CTRL>::from_ptr(self.ptr.wrapping_add(1452).cast()) }
    }
    #[doc = "0x5b0 - "]
    #[inline(always)]
    pub const fn pro_vecbase_set(self) -> PRO_VECBASE_SET {
        unsafe { <PRO_VECBASE_SET>::from_ptr(self.ptr.wrapping_add(1456).cast()) }
    }
    #[doc = "0x5b4 - "]
    #[inline(always)]
    pub const fn app_vecbase_ctrl(self) -> APP_VECBASE_CTRL {
        unsafe { <APP_VECBASE_CTRL>::from_ptr(self.ptr.wrapping_add(1460).cast()) }
    }
    #[doc = "0x5b8 - "]
    #[inline(always)]
    pub const fn app_vecbase_set(self) -> APP_VECBASE_SET {
        unsafe { <APP_VECBASE_SET>::from_ptr(self.ptr.wrapping_add(1464).cast()) }
    }
    #[doc = "0xffc - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(4092).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](pro_boot_remap_ctrl::R), [`W`](pro_boot_remap_ctrl::W)."]
pub type PRO_BOOT_REMAP_CTRL = crate::Reg<pro_boot_remap_ctrl::PRO_BOOT_REMAP_CTRL_SPEC>;
#[doc = ""]
pub mod pro_boot_remap_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](app_boot_remap_ctrl::R), [`W`](app_boot_remap_ctrl::W)."]
pub type APP_BOOT_REMAP_CTRL = crate::Reg<app_boot_remap_ctrl::APP_BOOT_REMAP_CTRL_SPEC>;
#[doc = ""]
pub mod app_boot_remap_ctrl;
#[doc = "Read-only, reset value `0`. Fields: [`R`](access_check::R)."]
pub type ACCESS_CHECK = crate::Reg<access_check::ACCESS_CHECK_SPEC>;
#[doc = ""]
pub mod access_check;
#[doc = "Read-write, reset value `0`. Fields: [`R`](pro_dport_apb_mask0::R), [`W`](pro_dport_apb_mask0::W)."]
pub type PRO_DPORT_APB_MASK0 = crate::Reg<pro_dport_apb_mask0::PRO_DPORT_APB_MASK0_SPEC>;
#[doc = ""]
pub mod pro_dport_apb_mask0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](pro_dport_apb_mask1::R), [`W`](pro_dport_apb_mask1::W)."]
pub type PRO_DPORT_APB_MASK1 = crate::Reg<pro_dport_apb_mask1::PRO_DPORT_APB_MASK1_SPEC>;
#[doc = ""]
pub mod pro_dport_apb_mask1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](app_dport_apb_mask0::R), [`W`](app_dport_apb_mask0::W)."]
pub type APP_DPORT_APB_MASK0 = crate::Reg<app_dport_apb_mask0::APP_DPORT_APB_MASK0_SPEC>;
#[doc = ""]
pub mod app_dport_apb_mask0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](app_dport_apb_mask1::R), [`W`](app_dport_apb_mask1::W)."]
pub type APP_DPORT_APB_MASK1 = crate::Reg<app_dport_apb_mask1::APP_DPORT_APB_MASK1_SPEC>;
#[doc = ""]
pub mod app_dport_apb_mask1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](peri_clk_en::R), [`W`](peri_clk_en::W)."]
pub type PERI_CLK_EN = crate::Reg<peri_clk_en::PERI_CLK_EN_SPEC>;
#[doc = ""]
pub mod peri_clk_en;
#[doc = "Read-write, reset value `0`. Fields: [`R`](peri_rst_en::R), [`W`](peri_rst_en::W)."]
pub type PERI_RST_EN = crate::Reg<peri_rst_en::PERI_RST_EN_SPEC>;
#[doc = ""]
pub mod peri_rst_en;
#[doc = "Read-write, reset value `0`. Fields: [`R`](wifi_bb_cfg::R), [`W`](wifi_bb_cfg::W)."]
pub type WIFI_BB_CFG = crate::Reg<wifi_bb_cfg::WIFI_BB_CFG_SPEC>;
#[doc = ""]
pub mod wifi_bb_cfg;
#[doc = "Read-write, reset value `0`. Fields: [`R`](wifi_bb_cfg_2::R), [`W`](wifi_bb_cfg_2::W)."]
pub type WIFI_BB_CFG_2 = crate::Reg<wifi_bb_cfg_2::WIFI_BB_CFG_2_SPEC>;
#[doc = ""]
pub mod wifi_bb_cfg_2;
#[doc = "Read-write, reset value `0x01`. Fields: [`R`](appcpu_ctrl_a::R), [`W`](appcpu_ctrl_a::W)."]
pub type APPCPU_CTRL_A = crate::Reg<appcpu_ctrl_a::APPCPU_CTRL_A_SPEC>;
#[doc = ""]
pub mod appcpu_ctrl_a;
#[doc = "Read-write, reset value `0`. Fields: [`R`](appcpu_ctrl_b::R), [`W`](appcpu_ctrl_b::W)."]
pub type APPCPU_CTRL_B = crate::Reg<appcpu_ctrl_b::APPCPU_CTRL_B_SPEC>;
#[doc = ""]
pub mod appcpu_ctrl_b;
#[doc = "Read-write, reset value `0`. Fields: [`R`](appcpu_ctrl_c::R), [`W`](appcpu_ctrl_c::W)."]
pub type APPCPU_CTRL_C = crate::Reg<appcpu_ctrl_c::APPCPU_CTRL_C_SPEC>;
#[doc = ""]
pub mod appcpu_ctrl_c;
#[doc = "Read-write, reset value `0`. Fields: [`R`](appcpu_ctrl_d::R), [`W`](appcpu_ctrl_d::W)."]
pub type APPCPU_CTRL_D = crate::Reg<appcpu_ctrl_d::APPCPU_CTRL_D_SPEC>;
#[doc = ""]
pub mod appcpu_ctrl_d;
#[doc = "Read-write, reset value `0`. Fields: [`R`](cpu_per_conf::R), [`W`](cpu_per_conf::W)."]
pub type CPU_PER_CONF = crate::Reg<cpu_per_conf::CPU_PER_CONF_SPEC>;
#[doc = ""]
pub mod cpu_per_conf;
#[doc = "Read-write, reset value `0x10`. Fields: [`R`](pro_cache_ctrl::R), [`W`](pro_cache_ctrl::W)."]
pub type PRO_CACHE_CTRL = crate::Reg<pro_cache_ctrl::PRO_CACHE_CTRL_SPEC>;
#[doc = ""]
pub mod pro_cache_ctrl;
#[doc = "Read-write, reset value `0x08ff`. Fields: [`R`](pro_cache_ctrl1::R), [`W`](pro_cache_ctrl1::W)."]
pub type PRO_CACHE_CTRL1 = crate::Reg<pro_cache_ctrl1::PRO_CACHE_CTRL1_SPEC>;
#[doc = ""]
pub mod pro_cache_ctrl1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](pro_cache_lock_addr::R), [`W`](pro_cache_lock_addr::W)."]
pub type PRO_CACHE_LOCK_ADDR = crate::Reg<pro_cache_lock_addr::PRO_CACHE_LOCK_ADDR_SPEC>;
#[doc = ""]
pub mod pro_cache_lock_addr;
#[doc = "Read-write, reset value `0x10`. Fields: [`R`](app_cache_ctrl::R), [`W`](app_cache_ctrl::W)."]
pub type APP_CACHE_CTRL = crate::Reg<app_cache_ctrl::APP_CACHE_CTRL_SPEC>;
#[doc = ""]
pub mod app_cache_ctrl;
#[doc = "Read-write, reset value `0x08ff`. Fields: [`R`](app_cache_ctrl1::R), [`W`](app_cache_ctrl1::W)."]
pub type APP_CACHE_CTRL1 = crate::Reg<app_cache_ctrl1::APP_CACHE_CTRL1_SPEC>;
#[doc = ""]
pub mod app_cache_ctrl1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](app_cache_lock_addr::R), [`W`](app_cache_lock_addr::W)."]
pub type APP_CACHE_LOCK_ADDR = crate::Reg<app_cache_lock_addr::APP_CACHE_LOCK_ADDR_SPEC>;
#[doc = ""]
pub mod app_cache_lock_addr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](tracemem_mux_mode::R), [`W`](tracemem_mux_mode::W)."]
pub type TRACEMEM_MUX_MODE = crate::Reg<tracemem_mux_mode::TRACEMEM_MUX_MODE_SPEC>;
#[doc = ""]
pub mod tracemem_mux_mode;
#[doc = "Read-write, reset value `0`. Fields: [`R`](pro_tracemem_ena::R), [`W`](pro_tracemem_ena::W)."]
pub type PRO_TRACEMEM_ENA = crate::Reg<pro_tracemem_ena::PRO_TRACEMEM_ENA_SPEC>;
#[doc = ""]
pub mod pro_tracemem_ena;
#[doc = "Read-write, reset value `0`. Fields: [`R`](app_tracemem_ena::R), [`W`](app_tracemem_ena::W)."]
pub type APP_TRACEMEM_ENA = crate::Reg<app_tracemem_ena::APP_TRACEMEM_ENA_SPEC>;
#[doc = ""]
pub mod app_tracemem_ena;
#[doc = "Read-write, reset value `0`. Fields: [`R`](cache_mux_mode::R), [`W`](cache_mux_mode::W)."]
pub type CACHE_MUX_MODE = crate::Reg<cache_mux_mode::CACHE_MUX_MODE_SPEC>;
#[doc = ""]
pub mod cache_mux_mode;
#[doc = "Read-write, reset value `0`. Fields: [`R`](immu_page_mode::R), [`W`](immu_page_mode::W)."]
pub type IMMU_PAGE_MODE = crate::Reg<immu_page_mode::IMMU_PAGE_MODE_SPEC>;
#[doc = ""]
pub mod immu_page_mode;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dmmu_page_mode::R), [`W`](dmmu_page_mode::W)."]
pub type DMMU_PAGE_MODE = crate::Reg<dmmu_page_mode::DMMU_PAGE_MODE_SPEC>;
#[doc = ""]
pub mod dmmu_page_mode;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rom_mpu_ena::R), [`W`](rom_mpu_ena::W)."]
pub type ROM_MPU_ENA = crate::Reg<rom_mpu_ena::ROM_MPU_ENA_SPEC>;
#[doc = ""]
pub mod rom_mpu_ena;
#[doc = "Read-write, reset value `0x01`. Fields: [`R`](mem_pd_mask::R), [`W`](mem_pd_mask::W)."]
pub type MEM_PD_MASK = crate::Reg<mem_pd_mask::MEM_PD_MASK_SPEC>;
#[doc = ""]
pub mod mem_pd_mask;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rom_pd_ctrl::R), [`W`](rom_pd_ctrl::W)."]
pub type ROM_PD_CTRL = crate::Reg<rom_pd_ctrl::ROM_PD_CTRL_SPEC>;
#[doc = ""]
pub mod rom_pd_ctrl;
#[doc = "Read-write, reset value `0x03`. Fields: [`R`](rom_fo_ctrl::R), [`W`](rom_fo_ctrl::W)."]
pub type ROM_FO_CTRL = crate::Reg<rom_fo_ctrl::ROM_FO_CTRL_SPEC>;
#[doc = ""]
pub mod rom_fo_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sram_pd_ctrl_0::R), [`W`](sram_pd_ctrl_0::W)."]
pub type SRAM_PD_CTRL_0 = crate::Reg<sram_pd_ctrl_0::SRAM_PD_CTRL_0_SPEC>;
#[doc = ""]
pub mod sram_pd_ctrl_0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sram_pd_ctrl_1::R), [`W`](sram_pd_ctrl_1::W)."]
pub type SRAM_PD_CTRL_1 = crate::Reg<sram_pd_ctrl_1::SRAM_PD_CTRL_1_SPEC>;
#[doc = ""]
pub mod sram_pd_ctrl_1;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](sram_fo_ctrl_0::R), [`W`](sram_fo_ctrl_0::W)."]
pub type SRAM_FO_CTRL_0 = crate::Reg<sram_fo_ctrl_0::SRAM_FO_CTRL_0_SPEC>;
#[doc = ""]
pub mod sram_fo_ctrl_0;
#[doc = "Read-write, reset value `0x01`. Fields: [`R`](sram_fo_ctrl_1::R), [`W`](sram_fo_ctrl_1::W)."]
pub type SRAM_FO_CTRL_1 = crate::Reg<sram_fo_ctrl_1::SRAM_FO_CTRL_1_SPEC>;
#[doc = ""]
pub mod sram_fo_ctrl_1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](iram_dram_ahb_sel::R), [`W`](iram_dram_ahb_sel::W)."]
pub type IRAM_DRAM_AHB_SEL = crate::Reg<iram_dram_ahb_sel::IRAM_DRAM_AHB_SEL_SPEC>;
#[doc = ""]
pub mod iram_dram_ahb_sel;
#[doc = "Read-write, reset value `0x0101`. Fields: [`R`](tag_fo_ctrl::R), [`W`](tag_fo_ctrl::W)."]
pub type TAG_FO_CTRL = crate::Reg<tag_fo_ctrl::TAG_FO_CTRL_SPEC>;
#[doc = ""]
pub mod tag_fo_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ahb_lite_mask::R), [`W`](ahb_lite_mask::W)."]
pub type AHB_LITE_MASK = crate::Reg<ahb_lite_mask::AHB_LITE_MASK_SPEC>;
#[doc = ""]
pub mod ahb_lite_mask;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](ahb_mpu_table_0::R), [`W`](ahb_mpu_table_0::W)."]
pub type AHB_MPU_TABLE_0 = crate::Reg<ahb_mpu_table_0::AHB_MPU_TABLE_0_SPEC>;
#[doc = ""]
pub mod ahb_mpu_table_0;
#[doc = "Read-write, reset value `0x01ff`. Fields: [`R`](ahb_mpu_table_1::R), [`W`](ahb_mpu_table_1::W)."]
pub type AHB_MPU_TABLE_1 = crate::Reg<ahb_mpu_table_1::AHB_MPU_TABLE_1_SPEC>;
#[doc = ""]
pub mod ahb_mpu_table_1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_inf_sel::R), [`W`](host_inf_sel::W)."]
pub type HOST_INF_SEL = crate::Reg<host_inf_sel::HOST_INF_SEL_SPEC>;
#[doc = ""]
pub mod host_inf_sel;
#[doc = "Read-write, reset value `0xf9c1_e06f`. Fields: [`R`](perip_clk_en::R), [`W`](perip_clk_en::W)."]
pub type PERIP_CLK_EN = crate::Reg<perip_clk_en::PERIP_CLK_EN_SPEC>;
#[doc = ""]
pub mod perip_clk_en;
#[doc = "Read-write, reset value `0`. Fields: [`R`](perip_rst_en::R), [`W`](perip_rst_en::W)."]
pub type PERIP_RST_EN = crate::Reg<perip_rst_en::PERIP_RST_EN_SPEC>;
#[doc = ""]
pub mod perip_rst_en;
#[doc = "Read-write, reset value `0`. Fields: [`R`](slave_spi_config::R), [`W`](slave_spi_config::W)."]
pub type SLAVE_SPI_CONFIG = crate::Reg<slave_spi_config::SLAVE_SPI_CONFIG_SPEC>;
#[doc = ""]
pub mod slave_spi_config;
#[doc = "Read-write, reset value `0xfffc_e030`. Fields: [`R`](wifi_clk_en::R), [`W`](wifi_clk_en::W)."]
pub type WIFI_CLK_EN = crate::Reg<wifi_clk_en::WIFI_CLK_EN_SPEC>;
#[doc = ""]
pub mod wifi_clk_en;
#[doc = "Wifi peripheral reset control\n\nRead-write, reset value `0`. Fields: [`R`](wifi_rst_en::R), [`W`](wifi_rst_en::W)."]
pub type WIFI_RST_EN = crate::Reg<wifi_rst_en::WIFI_RST_EN_SPEC>;
#[doc = "Wifi peripheral reset control"]
pub mod wifi_rst_en;
#[doc = "Read-write, reset value `0xff`. Fields: [`R`](bt_lpck_div_int::R), [`W`](bt_lpck_div_int::W)."]
pub type BT_LPCK_DIV_INT = crate::Reg<bt_lpck_div_int::BT_LPCK_DIV_INT_SPEC>;
#[doc = ""]
pub mod bt_lpck_div_int;
#[doc = "Read-write, reset value `0x0200_1001`. Fields: [`R`](bt_lpck_div_frac::R), [`W`](bt_lpck_div_frac::W)."]
pub type BT_LPCK_DIV_FRAC = crate::Reg<bt_lpck_div_frac::BT_LPCK_DIV_FRAC_SPEC>;
#[doc = ""]
pub mod bt_lpck_div_frac;
#[doc = "Read-write, reset value `0`. Fields: [`R`](cpu_intr_from_cpu::R), [`W`](cpu_intr_from_cpu::W)."]
pub type CPU_INTR_FROM_CPU = crate::Reg<cpu_intr_from_cpu::CPU_INTR_FROM_CPU_SPEC>;
#[doc = ""]
pub mod cpu_intr_from_cpu;
#[doc = "Read-only, reset value `0`. Fields: [`R`](core_0_intr_status::R)."]
pub type CORE_0_INTR_STATUS = crate::Reg<core_0_intr_status::CORE_0_INTR_STATUS_SPEC>;
#[doc = ""]
pub mod core_0_intr_status;
#[doc = "Read-only, reset value `0`. Fields: [`R`](core_1_intr_status::R)."]
pub type CORE_1_INTR_STATUS = crate::Reg<core_1_intr_status::CORE_1_INTR_STATUS_SPEC>;
#[doc = ""]
pub mod core_1_intr_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](core_0_intr_map::R), [`W`](core_0_intr_map::W)."]
pub type CORE_0_INTR_MAP = crate::Reg<core_0_intr_map::CORE_0_INTR_MAP_SPEC>;
#[doc = ""]
pub mod core_0_intr_map;
#[doc = "Read-write, reset value `0`. Fields: [`R`](core_1_intr_map::R), [`W`](core_1_intr_map::W)."]
pub type CORE_1_INTR_MAP = crate::Reg<core_1_intr_map::CORE_1_INTR_MAP_SPEC>;
#[doc = ""]
pub mod core_1_intr_map;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_uart;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_spi1;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_spi0;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_gpio;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_fe2;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_fe;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_timer;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_rtc;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_io_mux;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_wdg;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_hinf;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_uhci1;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_misc;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_i2c;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_i2s0;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_uart1;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_bt;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_UART;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_SPI1;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_SPI0;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_GPIO;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_FE2;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_FE;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_TIMER;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_RTC;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_IO_MUX;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_WDG;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_HINF;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_UHCI1;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_MISC;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_I2C;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_I2S0;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_UART1;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_BT;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ahblite_mpu_table_bt_buffer::R), [`W`](ahblite_mpu_table_bt_buffer::W)."]
pub type AHBLITE_MPU_TABLE_BT_BUFFER =
    crate::Reg<ahblite_mpu_table_bt_buffer::AHBLITE_MPU_TABLE_BT_BUFFER_SPEC>;
#[doc = ""]
pub mod ahblite_mpu_table_bt_buffer;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_i2c_ext0;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_uhci0;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_slchost;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_rmt;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_pcnt;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_slc;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_ledc;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_efuse;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_spi_encrypt;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_I2C_EXT0;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_UHCI0;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_SLCHOST;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_RMT;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_PCNT;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_SLC;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_LEDC;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_EFUSE;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_SPI_ENCRYPT;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ahblite_mpu_table_bb::R), [`W`](ahblite_mpu_table_bb::W)."]
pub type AHBLITE_MPU_TABLE_BB = crate::Reg<ahblite_mpu_table_bb::AHBLITE_MPU_TABLE_BB_SPEC>;
#[doc = ""]
pub mod ahblite_mpu_table_bb;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_pwm0;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_timergroup;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_timergroup1;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_spi2;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_spi3;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_apb_ctrl;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_i2c_ext1;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_sdio_host;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_emac;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_can;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_pwm1;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_i2s1;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_uart2;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_pwm2;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_pwm3;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_rwbt;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_PWM0;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_TIMERGROUP;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_TIMERGROUP1;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_SPI2;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_SPI3;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_APB_CTRL;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_I2C_EXT1;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_SDIO_HOST;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_EMAC;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_CAN;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_PWM1;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_I2S1;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_UART2;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_PWM2;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_PWM3;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_RWBT;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ahblite_mpu_table_btmac::R), [`W`](ahblite_mpu_table_btmac::W)."]
pub type AHBLITE_MPU_TABLE_BTMAC =
    crate::Reg<ahblite_mpu_table_btmac::AHBLITE_MPU_TABLE_BTMAC_SPEC>;
#[doc = ""]
pub mod ahblite_mpu_table_btmac;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_wifimac;
pub use ahblite_mpu_table_bb as ahblite_mpu_table_pwr;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_WIFIMAC;
pub use AHBLITE_MPU_TABLE_BB as AHBLITE_MPU_TABLE_PWR;
#[doc = "Read-only, reset value `0`. Fields: [`R`](mem_access_dbug0::R)."]
pub type MEM_ACCESS_DBUG0 = crate::Reg<mem_access_dbug0::MEM_ACCESS_DBUG0_SPEC>;
#[doc = ""]
pub mod mem_access_dbug0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](mem_access_dbug1::R)."]
pub type MEM_ACCESS_DBUG1 = crate::Reg<mem_access_dbug1::MEM_ACCESS_DBUG1_SPEC>;
#[doc = ""]
pub mod mem_access_dbug1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](pro_dcache_dbug0::R), [`W`](pro_dcache_dbug0::W)."]
pub type PRO_DCACHE_DBUG0 = crate::Reg<pro_dcache_dbug0::PRO_DCACHE_DBUG0_SPEC>;
#[doc = ""]
pub mod pro_dcache_dbug0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](pro_dcache_dbug1::R)."]
pub type PRO_DCACHE_DBUG1 = crate::Reg<pro_dcache_dbug1::PRO_DCACHE_DBUG1_SPEC>;
#[doc = ""]
pub mod pro_dcache_dbug1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](pro_dcache_dbug2::R)."]
pub type PRO_DCACHE_DBUG2 = crate::Reg<pro_dcache_dbug2::PRO_DCACHE_DBUG2_SPEC>;
#[doc = ""]
pub mod pro_dcache_dbug2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](pro_dcache_dbug3::R), [`W`](pro_dcache_dbug3::W)."]
pub type PRO_DCACHE_DBUG3 = crate::Reg<pro_dcache_dbug3::PRO_DCACHE_DBUG3_SPEC>;
#[doc = ""]
pub mod pro_dcache_dbug3;
#[doc = "Read-only, reset value `0`. Fields: [`R`](pro_dcache_dbug4::R)."]
pub type PRO_DCACHE_DBUG4 = crate::Reg<pro_dcache_dbug4::PRO_DCACHE_DBUG4_SPEC>;
#[doc = ""]
pub mod pro_dcache_dbug4;
#[doc = "Read-only, reset value `0`. Fields: [`R`](pro_dcache_dbug5::R)."]
pub type PRO_DCACHE_DBUG5 = crate::Reg<pro_dcache_dbug5::PRO_DCACHE_DBUG5_SPEC>;
#[doc = ""]
pub mod pro_dcache_dbug5;
#[doc = "Read-only, reset value `0`. Fields: [`R`](pro_dcache_dbug6::R)."]
pub type PRO_DCACHE_DBUG6 = crate::Reg<pro_dcache_dbug6::PRO_DCACHE_DBUG6_SPEC>;
#[doc = ""]
pub mod pro_dcache_dbug6;
#[doc = "Read-only, reset value `0`. Fields: [`R`](pro_dcache_dbug7::R)."]
pub type PRO_DCACHE_DBUG7 = crate::Reg<pro_dcache_dbug7::PRO_DCACHE_DBUG7_SPEC>;
#[doc = ""]
pub mod pro_dcache_dbug7;
#[doc = "Read-only, reset value `0`. Fields: [`R`](pro_dcache_dbug8::R)."]
pub type PRO_DCACHE_DBUG8 = crate::Reg<pro_dcache_dbug8::PRO_DCACHE_DBUG8_SPEC>;
#[doc = ""]
pub mod pro_dcache_dbug8;
#[doc = "Read-only, reset value `0`. Fields: [`R`](pro_dcache_dbug9::R)."]
pub type PRO_DCACHE_DBUG9 = crate::Reg<pro_dcache_dbug9::PRO_DCACHE_DBUG9_SPEC>;
#[doc = ""]
pub mod pro_dcache_dbug9;
#[doc = "Read-write, reset value `0`. Fields: [`R`](app_dcache_dbug0::R), [`W`](app_dcache_dbug0::W)."]
pub type APP_DCACHE_DBUG0 = crate::Reg<app_dcache_dbug0::APP_DCACHE_DBUG0_SPEC>;
#[doc = ""]
pub mod app_dcache_dbug0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_dcache_dbug1::R)."]
pub type APP_DCACHE_DBUG1 = crate::Reg<app_dcache_dbug1::APP_DCACHE_DBUG1_SPEC>;
#[doc = ""]
pub mod app_dcache_dbug1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_dcache_dbug2::R)."]
pub type APP_DCACHE_DBUG2 = crate::Reg<app_dcache_dbug2::APP_DCACHE_DBUG2_SPEC>;
#[doc = ""]
pub mod app_dcache_dbug2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](app_dcache_dbug3::R), [`W`](app_dcache_dbug3::W)."]
pub type APP_DCACHE_DBUG3 = crate::Reg<app_dcache_dbug3::APP_DCACHE_DBUG3_SPEC>;
#[doc = ""]
pub mod app_dcache_dbug3;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_dcache_dbug4::R)."]
pub type APP_DCACHE_DBUG4 = crate::Reg<app_dcache_dbug4::APP_DCACHE_DBUG4_SPEC>;
#[doc = ""]
pub mod app_dcache_dbug4;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_dcache_dbug5::R)."]
pub type APP_DCACHE_DBUG5 = crate::Reg<app_dcache_dbug5::APP_DCACHE_DBUG5_SPEC>;
#[doc = ""]
pub mod app_dcache_dbug5;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_dcache_dbug6::R)."]
pub type APP_DCACHE_DBUG6 = crate::Reg<app_dcache_dbug6::APP_DCACHE_DBUG6_SPEC>;
#[doc = ""]
pub mod app_dcache_dbug6;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_dcache_dbug7::R)."]
pub type APP_DCACHE_DBUG7 = crate::Reg<app_dcache_dbug7::APP_DCACHE_DBUG7_SPEC>;
#[doc = ""]
pub mod app_dcache_dbug7;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_dcache_dbug8::R)."]
pub type APP_DCACHE_DBUG8 = crate::Reg<app_dcache_dbug8::APP_DCACHE_DBUG8_SPEC>;
#[doc = ""]
pub mod app_dcache_dbug8;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_dcache_dbug9::R)."]
pub type APP_DCACHE_DBUG9 = crate::Reg<app_dcache_dbug9::APP_DCACHE_DBUG9_SPEC>;
#[doc = ""]
pub mod app_dcache_dbug9;
#[doc = "Read-write, reset value `0x0100`. Fields: [`R`](pro_cpu_record_ctrl::R), [`W`](pro_cpu_record_ctrl::W)."]
pub type PRO_CPU_RECORD_CTRL = crate::Reg<pro_cpu_record_ctrl::PRO_CPU_RECORD_CTRL_SPEC>;
#[doc = ""]
pub mod pro_cpu_record_ctrl;
#[doc = "Read-only, reset value `0`. Fields: [`R`](pro_cpu_record_status::R)."]
pub type PRO_CPU_RECORD_STATUS = crate::Reg<pro_cpu_record_status::PRO_CPU_RECORD_STATUS_SPEC>;
#[doc = ""]
pub mod pro_cpu_record_status;
#[doc = "Read-only, reset value `0`. Fields: [`R`](pro_cpu_record_pid::R)."]
pub type PRO_CPU_RECORD_PID = crate::Reg<pro_cpu_record_pid::PRO_CPU_RECORD_PID_SPEC>;
#[doc = ""]
pub mod pro_cpu_record_pid;
#[doc = "Read-write, reset value `0`. Fields: [`R`](pro_cpu_record_pdebuginst::R), [`W`](pro_cpu_record_pdebuginst::W)."]
pub type PRO_CPU_RECORD_PDEBUGINST =
    crate::Reg<pro_cpu_record_pdebuginst::PRO_CPU_RECORD_PDEBUGINST_SPEC>;
#[doc = ""]
pub mod pro_cpu_record_pdebuginst;
#[doc = "Read-write, reset value `0`. Fields: [`R`](pro_cpu_record_pdebugstatus::R), [`W`](pro_cpu_record_pdebugstatus::W)."]
pub type PRO_CPU_RECORD_PDEBUGSTATUS =
    crate::Reg<pro_cpu_record_pdebugstatus::PRO_CPU_RECORD_PDEBUGSTATUS_SPEC>;
#[doc = ""]
pub mod pro_cpu_record_pdebugstatus;
#[doc = "Read-write, reset value `0`. Fields: [`R`](pro_cpu_record_pdebugdata::R), [`W`](pro_cpu_record_pdebugdata::W)."]
pub type PRO_CPU_RECORD_PDEBUGDATA =
    crate::Reg<pro_cpu_record_pdebugdata::PRO_CPU_RECORD_PDEBUGDATA_SPEC>;
#[doc = ""]
pub mod pro_cpu_record_pdebugdata;
#[doc = "Read-only, reset value `0`. Fields: [`R`](pro_cpu_record_pdebugpc::R)."]
pub type PRO_CPU_RECORD_PDEBUGPC =
    crate::Reg<pro_cpu_record_pdebugpc::PRO_CPU_RECORD_PDEBUGPC_SPEC>;
#[doc = ""]
pub mod pro_cpu_record_pdebugpc;
#[doc = "Read-write, reset value `0`. Fields: [`R`](pro_cpu_record_pdebugls0stat::R), [`W`](pro_cpu_record_pdebugls0stat::W)."]
pub type PRO_CPU_RECORD_PDEBUGLS0STAT =
    crate::Reg<pro_cpu_record_pdebugls0stat::PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC>;
#[doc = ""]
pub mod pro_cpu_record_pdebugls0stat;
#[doc = "Read-only, reset value `0`. Fields: [`R`](pro_cpu_record_pdebugls0addr::R)."]
pub type PRO_CPU_RECORD_PDEBUGLS0ADDR =
    crate::Reg<pro_cpu_record_pdebugls0addr::PRO_CPU_RECORD_PDEBUGLS0ADDR_SPEC>;
#[doc = ""]
pub mod pro_cpu_record_pdebugls0addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](pro_cpu_record_pdebugls0data::R)."]
pub type PRO_CPU_RECORD_PDEBUGLS0DATA =
    crate::Reg<pro_cpu_record_pdebugls0data::PRO_CPU_RECORD_PDEBUGLS0DATA_SPEC>;
#[doc = ""]
pub mod pro_cpu_record_pdebugls0data;
#[doc = "Read-write, reset value `0x0100`. Fields: [`R`](app_cpu_record_ctrl::R), [`W`](app_cpu_record_ctrl::W)."]
pub type APP_CPU_RECORD_CTRL = crate::Reg<app_cpu_record_ctrl::APP_CPU_RECORD_CTRL_SPEC>;
#[doc = ""]
pub mod app_cpu_record_ctrl;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_cpu_record_status::R)."]
pub type APP_CPU_RECORD_STATUS = crate::Reg<app_cpu_record_status::APP_CPU_RECORD_STATUS_SPEC>;
#[doc = ""]
pub mod app_cpu_record_status;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_cpu_record_pid::R)."]
pub type APP_CPU_RECORD_PID = crate::Reg<app_cpu_record_pid::APP_CPU_RECORD_PID_SPEC>;
#[doc = ""]
pub mod app_cpu_record_pid;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_cpu_record_pdebuginst::R)."]
pub type APP_CPU_RECORD_PDEBUGINST =
    crate::Reg<app_cpu_record_pdebuginst::APP_CPU_RECORD_PDEBUGINST_SPEC>;
#[doc = ""]
pub mod app_cpu_record_pdebuginst;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_cpu_record_pdebugstatus::R)."]
pub type APP_CPU_RECORD_PDEBUGSTATUS =
    crate::Reg<app_cpu_record_pdebugstatus::APP_CPU_RECORD_PDEBUGSTATUS_SPEC>;
#[doc = ""]
pub mod app_cpu_record_pdebugstatus;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_cpu_record_pdebugdata::R)."]
pub type APP_CPU_RECORD_PDEBUGDATA =
    crate::Reg<app_cpu_record_pdebugdata::APP_CPU_RECORD_PDEBUGDATA_SPEC>;
#[doc = ""]
pub mod app_cpu_record_pdebugdata;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_cpu_record_pdebugpc::R)."]
pub type APP_CPU_RECORD_PDEBUGPC =
    crate::Reg<app_cpu_record_pdebugpc::APP_CPU_RECORD_PDEBUGPC_SPEC>;
#[doc = ""]
pub mod app_cpu_record_pdebugpc;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_cpu_record_pdebugls0stat::R)."]
pub type APP_CPU_RECORD_PDEBUGLS0STAT =
    crate::Reg<app_cpu_record_pdebugls0stat::APP_CPU_RECORD_PDEBUGLS0STAT_SPEC>;
#[doc = ""]
pub mod app_cpu_record_pdebugls0stat;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_cpu_record_pdebugls0addr::R)."]
pub type APP_CPU_RECORD_PDEBUGLS0ADDR =
    crate::Reg<app_cpu_record_pdebugls0addr::APP_CPU_RECORD_PDEBUGLS0ADDR_SPEC>;
#[doc = ""]
pub mod app_cpu_record_pdebugls0addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_cpu_record_pdebugls0data::R)."]
pub type APP_CPU_RECORD_PDEBUGLS0DATA =
    crate::Reg<app_cpu_record_pdebugls0data::APP_CPU_RECORD_PDEBUGLS0DATA_SPEC>;
#[doc = ""]
pub mod app_cpu_record_pdebugls0data;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rsa_pd_ctrl::R), [`W`](rsa_pd_ctrl::W)."]
pub type RSA_PD_CTRL = crate::Reg<rsa_pd_ctrl::RSA_PD_CTRL_SPEC>;
#[doc = ""]
pub mod rsa_pd_ctrl;
#[doc = "Read-write, reset value `0x01`. Fields: [`R`](rom_mpu_table0::R), [`W`](rom_mpu_table0::W)."]
pub type ROM_MPU_TABLE0 = crate::Reg<rom_mpu_table0::ROM_MPU_TABLE0_SPEC>;
#[doc = ""]
pub mod rom_mpu_table0;
#[doc = "Read-write, reset value `0x01`. Fields: [`R`](rom_mpu_table1::R), [`W`](rom_mpu_table1::W)."]
pub type ROM_MPU_TABLE1 = crate::Reg<rom_mpu_table1::ROM_MPU_TABLE1_SPEC>;
#[doc = ""]
pub mod rom_mpu_table1;
#[doc = "Read-write, reset value `0x01`. Fields: [`R`](rom_mpu_table2::R), [`W`](rom_mpu_table2::W)."]
pub type ROM_MPU_TABLE2 = crate::Reg<rom_mpu_table2::ROM_MPU_TABLE2_SPEC>;
#[doc = ""]
pub mod rom_mpu_table2;
#[doc = "Read-write, reset value `0x01`. Fields: [`R`](rom_mpu_table3::R), [`W`](rom_mpu_table3::W)."]
pub type ROM_MPU_TABLE3 = crate::Reg<rom_mpu_table3::ROM_MPU_TABLE3_SPEC>;
#[doc = ""]
pub mod rom_mpu_table3;
#[doc = "Read-write, reset value `0x01`. Fields: [`R`](shrom_mpu_table::R), [`W`](shrom_mpu_table::W)."]
pub type SHROM_MPU_TABLE = crate::Reg<shrom_mpu_table::SHROM_MPU_TABLE_SPEC>;
#[doc = ""]
pub mod shrom_mpu_table;
#[doc = "Read-write, reset value `0`. Fields: [`R`](immu_table::R), [`W`](immu_table::W)."]
pub type IMMU_TABLE = crate::Reg<immu_table::IMMU_TABLE_SPEC>;
#[doc = ""]
pub mod immu_table;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dmmu_table::R), [`W`](dmmu_table::W)."]
pub type DMMU_TABLE = crate::Reg<dmmu_table::DMMU_TABLE_SPEC>;
#[doc = ""]
pub mod dmmu_table;
#[doc = "Read-write, reset value `0x01`. Fields: [`R`](pro_intrusion_ctrl::R), [`W`](pro_intrusion_ctrl::W)."]
pub type PRO_INTRUSION_CTRL = crate::Reg<pro_intrusion_ctrl::PRO_INTRUSION_CTRL_SPEC>;
#[doc = ""]
pub mod pro_intrusion_ctrl;
#[doc = "Read-only, reset value `0`. Fields: [`R`](pro_intrusion_status::R)."]
pub type PRO_INTRUSION_STATUS = crate::Reg<pro_intrusion_status::PRO_INTRUSION_STATUS_SPEC>;
#[doc = ""]
pub mod pro_intrusion_status;
#[doc = "Read-write, reset value `0x01`. Fields: [`R`](app_intrusion_ctrl::R), [`W`](app_intrusion_ctrl::W)."]
pub type APP_INTRUSION_CTRL = crate::Reg<app_intrusion_ctrl::APP_INTRUSION_CTRL_SPEC>;
#[doc = ""]
pub mod app_intrusion_ctrl;
#[doc = "Read-only, reset value `0`. Fields: [`R`](app_intrusion_status::R)."]
pub type APP_INTRUSION_STATUS = crate::Reg<app_intrusion_status::APP_INTRUSION_STATUS_SPEC>;
#[doc = ""]
pub mod app_intrusion_status;
#[doc = "Read-write, reset value `0x05`. Fields: [`R`](front_end_mem_pd::R), [`W`](front_end_mem_pd::W)."]
pub type FRONT_END_MEM_PD = crate::Reg<front_end_mem_pd::FRONT_END_MEM_PD_SPEC>;
#[doc = ""]
pub mod front_end_mem_pd;
#[doc = "Read-write, reset value `0`. Fields: [`R`](mmu_ia_int_en::R), [`W`](mmu_ia_int_en::W)."]
pub type MMU_IA_INT_EN = crate::Reg<mmu_ia_int_en::MMU_IA_INT_EN_SPEC>;
#[doc = ""]
pub mod mmu_ia_int_en;
#[doc = "Read-write, reset value `0`. Fields: [`R`](mpu_ia_int_en::R), [`W`](mpu_ia_int_en::W)."]
pub type MPU_IA_INT_EN = crate::Reg<mpu_ia_int_en::MPU_IA_INT_EN_SPEC>;
#[doc = ""]
pub mod mpu_ia_int_en;
#[doc = "Read-write, reset value `0`. Fields: [`R`](cache_ia_int_en::R), [`W`](cache_ia_int_en::W)."]
pub type CACHE_IA_INT_EN = crate::Reg<cache_ia_int_en::CACHE_IA_INT_EN_SPEC>;
#[doc = ""]
pub mod cache_ia_int_en;
#[doc = "Read-write, reset value `0`. Fields: [`R`](secure_boot_ctrl::R), [`W`](secure_boot_ctrl::W)."]
pub type SECURE_BOOT_CTRL = crate::Reg<secure_boot_ctrl::SECURE_BOOT_CTRL_SPEC>;
#[doc = ""]
pub mod secure_boot_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](spi_dma_chan_sel::R), [`W`](spi_dma_chan_sel::W)."]
pub type SPI_DMA_CHAN_SEL = crate::Reg<spi_dma_chan_sel::SPI_DMA_CHAN_SEL_SPEC>;
#[doc = ""]
pub mod spi_dma_chan_sel;
#[doc = "Read-write, reset value `0`. Fields: [`R`](pro_vecbase_ctrl::R), [`W`](pro_vecbase_ctrl::W)."]
pub type PRO_VECBASE_CTRL = crate::Reg<pro_vecbase_ctrl::PRO_VECBASE_CTRL_SPEC>;
#[doc = ""]
pub mod pro_vecbase_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](pro_vecbase_set::R), [`W`](pro_vecbase_set::W)."]
pub type PRO_VECBASE_SET = crate::Reg<pro_vecbase_set::PRO_VECBASE_SET_SPEC>;
#[doc = ""]
pub mod pro_vecbase_set;
#[doc = "Read-write, reset value `0`. Fields: [`R`](app_vecbase_ctrl::R), [`W`](app_vecbase_ctrl::W)."]
pub type APP_VECBASE_CTRL = crate::Reg<app_vecbase_ctrl::APP_VECBASE_CTRL_SPEC>;
#[doc = ""]
pub mod app_vecbase_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](app_vecbase_set::R), [`W`](app_vecbase_set::W)."]
pub type APP_VECBASE_SET = crate::Reg<app_vecbase_set::APP_VECBASE_SET_SPEC>;
#[doc = ""]
pub mod app_vecbase_set;
pub use crate::apb_ctrl::{date, DATE};
