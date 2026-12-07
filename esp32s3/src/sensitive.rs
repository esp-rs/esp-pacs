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
    #[doc = "0x00 - Cache data array configuration register 0."]
    #[inline(always)]
    pub const fn cache_dataarray_connect_0(self) -> CACHE_DATAARRAY_CONNECT_0 {
        unsafe { <CACHE_DATAARRAY_CONNECT_0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Cache data array configuration register 1."]
    #[inline(always)]
    pub const fn cache_dataarray_connect_1(self) -> CACHE_DATAARRAY_CONNECT_1 {
        unsafe { <CACHE_DATAARRAY_CONNECT_1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - APB peripheral configuration register 0."]
    #[inline(always)]
    pub const fn apb_peripheral_access_0(self) -> APB_PERIPHERAL_ACCESS_0 {
        unsafe { <APB_PERIPHERAL_ACCESS_0>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - APB peripheral configuration register 1."]
    #[inline(always)]
    pub const fn apb_peripheral_access_1(self) -> APB_PERIPHERAL_ACCESS_1 {
        unsafe { <APB_PERIPHERAL_ACCESS_1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Internal SRAM configuration register 0."]
    #[inline(always)]
    pub const fn internal_sram_usage_0(self) -> INTERNAL_SRAM_USAGE_0 {
        unsafe { <INTERNAL_SRAM_USAGE_0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Internal SRAM configuration register 1."]
    #[inline(always)]
    pub const fn internal_sram_usage_1(self) -> INTERNAL_SRAM_USAGE_1 {
        unsafe { <INTERNAL_SRAM_USAGE_1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Internal SRAM configuration register 2."]
    #[inline(always)]
    pub const fn internal_sram_usage_2(self) -> INTERNAL_SRAM_USAGE_2 {
        unsafe { <INTERNAL_SRAM_USAGE_2>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Internal SRAM configuration register 3."]
    #[inline(always)]
    pub const fn internal_sram_usage_3(self) -> INTERNAL_SRAM_USAGE_3 {
        unsafe { <INTERNAL_SRAM_USAGE_3>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Internal SRAM configuration register 4."]
    #[inline(always)]
    pub const fn internal_sram_usage_4(self) -> INTERNAL_SRAM_USAGE_4 {
        unsafe { <INTERNAL_SRAM_USAGE_4>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Retention configuration register."]
    #[inline(always)]
    pub const fn retention_disable(self) -> RETENTION_DISABLE {
        unsafe { <RETENTION_DISABLE>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Cache tag configuration register 0."]
    #[inline(always)]
    pub const fn cache_tag_access_0(self) -> CACHE_TAG_ACCESS_0 {
        unsafe { <CACHE_TAG_ACCESS_0>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Cache tag configuration register 1."]
    #[inline(always)]
    pub const fn cache_tag_access_1(self) -> CACHE_TAG_ACCESS_1 {
        unsafe { <CACHE_TAG_ACCESS_1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Cache MMU configuration register 0."]
    #[inline(always)]
    pub const fn cache_mmu_access_0(self) -> CACHE_MMU_ACCESS_0 {
        unsafe { <CACHE_MMU_ACCESS_0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Cache MMU configuration register 1."]
    #[inline(always)]
    pub const fn cache_mmu_access_1(self) -> CACHE_MMU_ACCESS_1 {
        unsafe { <CACHE_MMU_ACCESS_1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38..0xb0 - Cluster DMA_APBPERI%s, containing DMA_APBPERI*_PMS_CONSTRAIN_0, DMA_APBPERI*_PMS_CONSTRAIN_1"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of cluster in the array. `n == 0` corresponds to `DMA_APBPERI_SPI2` cluster.</div>"]
    #[inline(always)]
    pub const fn dma_apbperi(self, n: usize) -> DMA_APBPERI {
        #[allow(clippy::no_effect)]
        [(); 15][n];
        unsafe { <DMA_APBPERI>::from_ptr(self.ptr.wrapping_add(56 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x38..0xb0 - Cluster DMA_APBPERI%s, containing DMA_APBPERI*_PMS_CONSTRAIN_0, DMA_APBPERI*_PMS_CONSTRAIN_1"]
    #[inline(always)]
    pub fn dma_apbperi_iter(self) -> crate::ArrayIter<DMA_APBPERI> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(56), 8, 15) }
    }
    #[doc = "0xb0 - dma permission monitor configuration register 0."]
    #[inline(always)]
    pub const fn dma_apbperi_pms_monitor_0(self) -> DMA_APBPERI_PMS_MONITOR_0 {
        unsafe { <DMA_APBPERI_PMS_MONITOR_0>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - dma permission monitor configuration register 1."]
    #[inline(always)]
    pub const fn dma_apbperi_pms_monitor_1(self) -> DMA_APBPERI_PMS_MONITOR_1 {
        unsafe { <DMA_APBPERI_PMS_MONITOR_1>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - dma permission monitor configuration register 2."]
    #[inline(always)]
    pub const fn dma_apbperi_pms_monitor_2(self) -> DMA_APBPERI_PMS_MONITOR_2 {
        unsafe { <DMA_APBPERI_PMS_MONITOR_2>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - dma permission monitor configuration register 3."]
    #[inline(always)]
    pub const fn dma_apbperi_pms_monitor_3(self) -> DMA_APBPERI_PMS_MONITOR_3 {
        unsafe { <DMA_APBPERI_PMS_MONITOR_3>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - sram split line configuration register 0"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_0(
        self,
    ) -> CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0 {
        unsafe {
            <CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0>::from_ptr(
                self.ptr.wrapping_add(192).cast(),
            )
        }
    }
    #[doc = "0xc4 - sram split line configuration register 1"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_1(
        self,
    ) -> CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1 {
        unsafe {
            <CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1>::from_ptr(
                self.ptr.wrapping_add(196).cast(),
            )
        }
    }
    #[doc = "0xc8 - sram split line configuration register 1"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_2(
        self,
    ) -> CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_2 {
        unsafe {
            <CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_2>::from_ptr(
                self.ptr.wrapping_add(200).cast(),
            )
        }
    }
    #[doc = "0xcc - sram split line configuration register 1"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_3(
        self,
    ) -> CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_3 {
        unsafe {
            <CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_3>::from_ptr(
                self.ptr.wrapping_add(204).cast(),
            )
        }
    }
    #[doc = "0xd0 - sram split line configuration register 1"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_4(
        self,
    ) -> CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4 {
        unsafe {
            <CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4>::from_ptr(
                self.ptr.wrapping_add(208).cast(),
            )
        }
    }
    #[doc = "0xd4 - sram split line configuration register 1"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_5(
        self,
    ) -> CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5 {
        unsafe {
            <CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5>::from_ptr(
                self.ptr.wrapping_add(212).cast(),
            )
        }
    }
    #[doc = "0xd8 - corex iram0 permission configuration register 0"]
    #[inline(always)]
    pub const fn core_x_iram0_pms_constrain_0(self) -> CORE_X_IRAM0_PMS_CONSTRAIN_0 {
        unsafe { <CORE_X_IRAM0_PMS_CONSTRAIN_0>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - corex iram0 permission configuration register 0"]
    #[inline(always)]
    pub const fn core_x_iram0_pms_constrain_1(self) -> CORE_X_IRAM0_PMS_CONSTRAIN_1 {
        unsafe { <CORE_X_IRAM0_PMS_CONSTRAIN_1>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - corex iram0 permission configuration register 1"]
    #[inline(always)]
    pub const fn core_x_iram0_pms_constrain_2(self) -> CORE_X_IRAM0_PMS_CONSTRAIN_2 {
        unsafe { <CORE_X_IRAM0_PMS_CONSTRAIN_2>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - core0 iram0 permission monitor configuration register 0"]
    #[inline(always)]
    pub const fn core_0_iram0_pms_monitor_0(self) -> CORE_0_IRAM0_PMS_MONITOR_0 {
        unsafe { <CORE_0_IRAM0_PMS_MONITOR_0>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - core0 iram0 permission monitor configuration register 1"]
    #[inline(always)]
    pub const fn core_0_iram0_pms_monitor_1(self) -> CORE_0_IRAM0_PMS_MONITOR_1 {
        unsafe { <CORE_0_IRAM0_PMS_MONITOR_1>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - core0 iram0 permission monitor configuration register 2"]
    #[inline(always)]
    pub const fn core_0_iram0_pms_monitor_2(self) -> CORE_0_IRAM0_PMS_MONITOR_2 {
        unsafe { <CORE_0_IRAM0_PMS_MONITOR_2>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - core1 iram0 permission monitor configuration register 0"]
    #[inline(always)]
    pub const fn core_1_iram0_pms_monitor_0(self) -> CORE_1_IRAM0_PMS_MONITOR_0 {
        unsafe { <CORE_1_IRAM0_PMS_MONITOR_0>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - core1 iram0 permission monitor configuration register 1"]
    #[inline(always)]
    pub const fn core_1_iram0_pms_monitor_1(self) -> CORE_1_IRAM0_PMS_MONITOR_1 {
        unsafe { <CORE_1_IRAM0_PMS_MONITOR_1>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - core1 iram0 permission monitor configuration register 2"]
    #[inline(always)]
    pub const fn core_1_iram0_pms_monitor_2(self) -> CORE_1_IRAM0_PMS_MONITOR_2 {
        unsafe { <CORE_1_IRAM0_PMS_MONITOR_2>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - corex dram0 permission configuration register 0"]
    #[inline(always)]
    pub const fn core_x_dram0_pms_constrain_0(self) -> CORE_X_DRAM0_PMS_CONSTRAIN_0 {
        unsafe { <CORE_X_DRAM0_PMS_CONSTRAIN_0>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - corex dram0 permission configuration register 1"]
    #[inline(always)]
    pub const fn core_x_dram0_pms_constrain_1(self) -> CORE_X_DRAM0_PMS_CONSTRAIN_1 {
        unsafe { <CORE_X_DRAM0_PMS_CONSTRAIN_1>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - core0 dram0 permission monitor configuration register 0"]
    #[inline(always)]
    pub const fn core_0_dram0_pms_monitor_0(self) -> CORE_0_DRAM0_PMS_MONITOR_0 {
        unsafe { <CORE_0_DRAM0_PMS_MONITOR_0>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - core0 dram0 permission monitor configuration register 1"]
    #[inline(always)]
    pub const fn core_0_dram0_pms_monitor_1(self) -> CORE_0_DRAM0_PMS_MONITOR_1 {
        unsafe { <CORE_0_DRAM0_PMS_MONITOR_1>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - core0 dram0 permission monitor configuration register 2."]
    #[inline(always)]
    pub const fn core_0_dram0_pms_monitor_2(self) -> CORE_0_DRAM0_PMS_MONITOR_2 {
        unsafe { <CORE_0_DRAM0_PMS_MONITOR_2>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - core0 dram0 permission monitor configuration register 3."]
    #[inline(always)]
    pub const fn core_0_dram0_pms_monitor_3(self) -> CORE_0_DRAM0_PMS_MONITOR_3 {
        unsafe { <CORE_0_DRAM0_PMS_MONITOR_3>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - core1 dram0 permission monitor configuration register 0"]
    #[inline(always)]
    pub const fn core_1_dram0_pms_monitor_0(self) -> CORE_1_DRAM0_PMS_MONITOR_0 {
        unsafe { <CORE_1_DRAM0_PMS_MONITOR_0>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - core1 dram0 permission monitor configuration register 1"]
    #[inline(always)]
    pub const fn core_1_dram0_pms_monitor_1(self) -> CORE_1_DRAM0_PMS_MONITOR_1 {
        unsafe { <CORE_1_DRAM0_PMS_MONITOR_1>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - core1 dram0 permission monitor configuration register 2."]
    #[inline(always)]
    pub const fn core_1_dram0_pms_monitor_2(self) -> CORE_1_DRAM0_PMS_MONITOR_2 {
        unsafe { <CORE_1_DRAM0_PMS_MONITOR_2>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - core1 dram0 permission monitor configuration register 3."]
    #[inline(always)]
    pub const fn core_1_dram0_pms_monitor_3(self) -> CORE_1_DRAM0_PMS_MONITOR_3 {
        unsafe { <CORE_1_DRAM0_PMS_MONITOR_3>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - Core0 access peripherals permission configuration register 0."]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_0(self) -> CORE_0_PIF_PMS_CONSTRAIN_0 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_0>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - Core0 access peripherals permission configuration register 1."]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_1(self) -> CORE_0_PIF_PMS_CONSTRAIN_1 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_1>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - Core0 access peripherals permission configuration register 2."]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_2(self) -> CORE_0_PIF_PMS_CONSTRAIN_2 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_2>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - Core0 access peripherals permission configuration register 3."]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_3(self) -> CORE_0_PIF_PMS_CONSTRAIN_3 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_3>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - Core0 access peripherals permission configuration register 4."]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_4(self) -> CORE_0_PIF_PMS_CONSTRAIN_4 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_4>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - Core0 access peripherals permission configuration register 5."]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_5(self) -> CORE_0_PIF_PMS_CONSTRAIN_5 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_5>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - Core0 access peripherals permission configuration register 6."]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_6(self) -> CORE_0_PIF_PMS_CONSTRAIN_6 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_6>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - Core0 access peripherals permission configuration register 7."]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_7(self) -> CORE_0_PIF_PMS_CONSTRAIN_7 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_7>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - Core0 access peripherals permission configuration register 8."]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_8(self) -> CORE_0_PIF_PMS_CONSTRAIN_8 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_8>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - Core0 access peripherals permission configuration register 9."]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_9(self) -> CORE_0_PIF_PMS_CONSTRAIN_9 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_9>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - Core0 access peripherals permission configuration register 10."]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_10(self) -> CORE_0_PIF_PMS_CONSTRAIN_10 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_10>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - Core0 access peripherals permission configuration register 11."]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_11(self) -> CORE_0_PIF_PMS_CONSTRAIN_11 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_11>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - Core0 access peripherals permission configuration register 12."]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_12(self) -> CORE_0_PIF_PMS_CONSTRAIN_12 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_12>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - Core0 access peripherals permission configuration register 13."]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_13(self) -> CORE_0_PIF_PMS_CONSTRAIN_13 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_13>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - Core0 access peripherals permission configuration register 14."]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_14(self) -> CORE_0_PIF_PMS_CONSTRAIN_14 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_14>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - Core0 region permission register 0."]
    #[inline(always)]
    pub const fn core_0_region_pms_constrain_0(self) -> CORE_0_REGION_PMS_CONSTRAIN_0 {
        unsafe { <CORE_0_REGION_PMS_CONSTRAIN_0>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - Core0 region permission register 1."]
    #[inline(always)]
    pub const fn core_0_region_pms_constrain_1(self) -> CORE_0_REGION_PMS_CONSTRAIN_1 {
        unsafe { <CORE_0_REGION_PMS_CONSTRAIN_1>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - Core0 region permission register 2."]
    #[inline(always)]
    pub const fn core_0_region_pms_constrain_2(self) -> CORE_0_REGION_PMS_CONSTRAIN_2 {
        unsafe { <CORE_0_REGION_PMS_CONSTRAIN_2>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - Core0 region permission register 3."]
    #[inline(always)]
    pub const fn core_0_region_pms_constrain_3(self) -> CORE_0_REGION_PMS_CONSTRAIN_3 {
        unsafe { <CORE_0_REGION_PMS_CONSTRAIN_3>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - Core0 region permission register 4."]
    #[inline(always)]
    pub const fn core_0_region_pms_constrain_4(self) -> CORE_0_REGION_PMS_CONSTRAIN_4 {
        unsafe { <CORE_0_REGION_PMS_CONSTRAIN_4>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - Core0 region permission register 5."]
    #[inline(always)]
    pub const fn core_0_region_pms_constrain_5(self) -> CORE_0_REGION_PMS_CONSTRAIN_5 {
        unsafe { <CORE_0_REGION_PMS_CONSTRAIN_5>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - Core0 region permission register 6."]
    #[inline(always)]
    pub const fn core_0_region_pms_constrain_6(self) -> CORE_0_REGION_PMS_CONSTRAIN_6 {
        unsafe { <CORE_0_REGION_PMS_CONSTRAIN_6>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - Core0 region permission register 7."]
    #[inline(always)]
    pub const fn core_0_region_pms_constrain_7(self) -> CORE_0_REGION_PMS_CONSTRAIN_7 {
        unsafe { <CORE_0_REGION_PMS_CONSTRAIN_7>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - Core0 region permission register 8."]
    #[inline(always)]
    pub const fn core_0_region_pms_constrain_8(self) -> CORE_0_REGION_PMS_CONSTRAIN_8 {
        unsafe { <CORE_0_REGION_PMS_CONSTRAIN_8>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - Core0 region permission register 9."]
    #[inline(always)]
    pub const fn core_0_region_pms_constrain_9(self) -> CORE_0_REGION_PMS_CONSTRAIN_9 {
        unsafe { <CORE_0_REGION_PMS_CONSTRAIN_9>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - Core0 region permission register 10."]
    #[inline(always)]
    pub const fn core_0_region_pms_constrain_10(self) -> CORE_0_REGION_PMS_CONSTRAIN_10 {
        unsafe { <CORE_0_REGION_PMS_CONSTRAIN_10>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - Core0 region permission register 11."]
    #[inline(always)]
    pub const fn core_0_region_pms_constrain_11(self) -> CORE_0_REGION_PMS_CONSTRAIN_11 {
        unsafe { <CORE_0_REGION_PMS_CONSTRAIN_11>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - Core0 region permission register 12."]
    #[inline(always)]
    pub const fn core_0_region_pms_constrain_12(self) -> CORE_0_REGION_PMS_CONSTRAIN_12 {
        unsafe { <CORE_0_REGION_PMS_CONSTRAIN_12>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - Core0 region permission register 13."]
    #[inline(always)]
    pub const fn core_0_region_pms_constrain_13(self) -> CORE_0_REGION_PMS_CONSTRAIN_13 {
        unsafe { <CORE_0_REGION_PMS_CONSTRAIN_13>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - Core0 region permission register 14."]
    #[inline(always)]
    pub const fn core_0_region_pms_constrain_14(self) -> CORE_0_REGION_PMS_CONSTRAIN_14 {
        unsafe { <CORE_0_REGION_PMS_CONSTRAIN_14>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - Core0 permission report register 0."]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_0(self) -> CORE_0_PIF_PMS_MONITOR_0 {
        unsafe { <CORE_0_PIF_PMS_MONITOR_0>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - Core0 permission report register 1."]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_1(self) -> CORE_0_PIF_PMS_MONITOR_1 {
        unsafe { <CORE_0_PIF_PMS_MONITOR_1>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a4 - Core0 permission report register 2."]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_2(self) -> CORE_0_PIF_PMS_MONITOR_2 {
        unsafe { <CORE_0_PIF_PMS_MONITOR_2>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1a8 - Core0 permission report register 3."]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_3(self) -> CORE_0_PIF_PMS_MONITOR_3 {
        unsafe { <CORE_0_PIF_PMS_MONITOR_3>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - Core0 permission report register 4."]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_4(self) -> CORE_0_PIF_PMS_MONITOR_4 {
        unsafe { <CORE_0_PIF_PMS_MONITOR_4>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x1b0 - Core0 permission report register 5."]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_5(self) -> CORE_0_PIF_PMS_MONITOR_5 {
        unsafe { <CORE_0_PIF_PMS_MONITOR_5>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x1b4 - Core0 permission report register 6."]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_6(self) -> CORE_0_PIF_PMS_MONITOR_6 {
        unsafe { <CORE_0_PIF_PMS_MONITOR_6>::from_ptr(self.ptr.wrapping_add(436).cast()) }
    }
    #[doc = "0x1b8 - core0 vecbase override configuration register 0"]
    #[inline(always)]
    pub const fn core_0_vecbase_override_lock(self) -> CORE_0_VECBASE_OVERRIDE_LOCK {
        unsafe { <CORE_0_VECBASE_OVERRIDE_LOCK>::from_ptr(self.ptr.wrapping_add(440).cast()) }
    }
    #[doc = "0x1bc - core0 vecbase override configuration register 0"]
    #[inline(always)]
    pub const fn core_0_vecbase_override_0(self) -> CORE_0_VECBASE_OVERRIDE_0 {
        unsafe { <CORE_0_VECBASE_OVERRIDE_0>::from_ptr(self.ptr.wrapping_add(444).cast()) }
    }
    #[doc = "0x1c0 - core0 vecbase override configuration register 1"]
    #[inline(always)]
    pub const fn core_0_vecbase_override_1(self) -> CORE_0_VECBASE_OVERRIDE_1 {
        unsafe { <CORE_0_VECBASE_OVERRIDE_1>::from_ptr(self.ptr.wrapping_add(448).cast()) }
    }
    #[doc = "0x1c4 - core0 vecbase override configuration register 1"]
    #[inline(always)]
    pub const fn core_0_vecbase_override_2(self) -> CORE_0_VECBASE_OVERRIDE_2 {
        unsafe { <CORE_0_VECBASE_OVERRIDE_2>::from_ptr(self.ptr.wrapping_add(452).cast()) }
    }
    #[doc = "0x1c8 - core0 toomanyexception override configuration register 0."]
    #[inline(always)]
    pub const fn core_0_toomanyexceptions_m_override_0(
        self,
    ) -> CORE_0_TOOMANYEXCEPTIONS_M_OVERRIDE_0 {
        unsafe {
            <CORE_0_TOOMANYEXCEPTIONS_M_OVERRIDE_0>::from_ptr(self.ptr.wrapping_add(456).cast())
        }
    }
    #[doc = "0x1cc - core0 toomanyexception override configuration register 1."]
    #[inline(always)]
    pub const fn core_0_toomanyexceptions_m_override_1(
        self,
    ) -> CORE_0_TOOMANYEXCEPTIONS_M_OVERRIDE_1 {
        unsafe {
            <CORE_0_TOOMANYEXCEPTIONS_M_OVERRIDE_1>::from_ptr(self.ptr.wrapping_add(460).cast())
        }
    }
    #[doc = "0x1d0 - Core1 access peripherals permission configuration register 0."]
    #[inline(always)]
    pub const fn core_1_pif_pms_constrain_0(self) -> CORE_1_PIF_PMS_CONSTRAIN_0 {
        unsafe { <CORE_1_PIF_PMS_CONSTRAIN_0>::from_ptr(self.ptr.wrapping_add(464).cast()) }
    }
    #[doc = "0x1d4 - Core1 access peripherals permission configuration register 1."]
    #[inline(always)]
    pub const fn core_1_pif_pms_constrain_1(self) -> CORE_1_PIF_PMS_CONSTRAIN_1 {
        unsafe { <CORE_1_PIF_PMS_CONSTRAIN_1>::from_ptr(self.ptr.wrapping_add(468).cast()) }
    }
    #[doc = "0x1d8 - Core1 access peripherals permission configuration register 2."]
    #[inline(always)]
    pub const fn core_1_pif_pms_constrain_2(self) -> CORE_1_PIF_PMS_CONSTRAIN_2 {
        unsafe { <CORE_1_PIF_PMS_CONSTRAIN_2>::from_ptr(self.ptr.wrapping_add(472).cast()) }
    }
    #[doc = "0x1dc - Core1 access peripherals permission configuration register 3."]
    #[inline(always)]
    pub const fn core_1_pif_pms_constrain_3(self) -> CORE_1_PIF_PMS_CONSTRAIN_3 {
        unsafe { <CORE_1_PIF_PMS_CONSTRAIN_3>::from_ptr(self.ptr.wrapping_add(476).cast()) }
    }
    #[doc = "0x1e0 - Core1 access peripherals permission configuration register 4."]
    #[inline(always)]
    pub const fn core_1_pif_pms_constrain_4(self) -> CORE_1_PIF_PMS_CONSTRAIN_4 {
        unsafe { <CORE_1_PIF_PMS_CONSTRAIN_4>::from_ptr(self.ptr.wrapping_add(480).cast()) }
    }
    #[doc = "0x1e4 - Core1 access peripherals permission configuration register 5."]
    #[inline(always)]
    pub const fn core_1_pif_pms_constrain_5(self) -> CORE_1_PIF_PMS_CONSTRAIN_5 {
        unsafe { <CORE_1_PIF_PMS_CONSTRAIN_5>::from_ptr(self.ptr.wrapping_add(484).cast()) }
    }
    #[doc = "0x1e8 - Core1 access peripherals permission configuration register 6."]
    #[inline(always)]
    pub const fn core_1_pif_pms_constrain_6(self) -> CORE_1_PIF_PMS_CONSTRAIN_6 {
        unsafe { <CORE_1_PIF_PMS_CONSTRAIN_6>::from_ptr(self.ptr.wrapping_add(488).cast()) }
    }
    #[doc = "0x1ec - Core1 access peripherals permission configuration register 7."]
    #[inline(always)]
    pub const fn core_1_pif_pms_constrain_7(self) -> CORE_1_PIF_PMS_CONSTRAIN_7 {
        unsafe { <CORE_1_PIF_PMS_CONSTRAIN_7>::from_ptr(self.ptr.wrapping_add(492).cast()) }
    }
    #[doc = "0x1f0 - Core1 access peripherals permission configuration register 8."]
    #[inline(always)]
    pub const fn core_1_pif_pms_constrain_8(self) -> CORE_1_PIF_PMS_CONSTRAIN_8 {
        unsafe { <CORE_1_PIF_PMS_CONSTRAIN_8>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f4 - Core1 access peripherals permission configuration register 9."]
    #[inline(always)]
    pub const fn core_1_pif_pms_constrain_9(self) -> CORE_1_PIF_PMS_CONSTRAIN_9 {
        unsafe { <CORE_1_PIF_PMS_CONSTRAIN_9>::from_ptr(self.ptr.wrapping_add(500).cast()) }
    }
    #[doc = "0x1f8 - core1 access peripherals permission configuration register 10."]
    #[inline(always)]
    pub const fn core_1_pif_pms_constrain_10(self) -> CORE_1_PIF_PMS_CONSTRAIN_10 {
        unsafe { <CORE_1_PIF_PMS_CONSTRAIN_10>::from_ptr(self.ptr.wrapping_add(504).cast()) }
    }
    #[doc = "0x1fc - core1 access peripherals permission configuration register 11."]
    #[inline(always)]
    pub const fn core_1_pif_pms_constrain_11(self) -> CORE_1_PIF_PMS_CONSTRAIN_11 {
        unsafe { <CORE_1_PIF_PMS_CONSTRAIN_11>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
    #[doc = "0x200 - core1 access peripherals permission configuration register 12."]
    #[inline(always)]
    pub const fn core_1_pif_pms_constrain_12(self) -> CORE_1_PIF_PMS_CONSTRAIN_12 {
        unsafe { <CORE_1_PIF_PMS_CONSTRAIN_12>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x204 - core1 access peripherals permission configuration register 13."]
    #[inline(always)]
    pub const fn core_1_pif_pms_constrain_13(self) -> CORE_1_PIF_PMS_CONSTRAIN_13 {
        unsafe { <CORE_1_PIF_PMS_CONSTRAIN_13>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
    #[doc = "0x208 - core1 access peripherals permission configuration register 14."]
    #[inline(always)]
    pub const fn core_1_pif_pms_constrain_14(self) -> CORE_1_PIF_PMS_CONSTRAIN_14 {
        unsafe { <CORE_1_PIF_PMS_CONSTRAIN_14>::from_ptr(self.ptr.wrapping_add(520).cast()) }
    }
    #[doc = "0x20c - core1 region permission register 0."]
    #[inline(always)]
    pub const fn core_1_region_pms_constrain_0(self) -> CORE_1_REGION_PMS_CONSTRAIN_0 {
        unsafe { <CORE_1_REGION_PMS_CONSTRAIN_0>::from_ptr(self.ptr.wrapping_add(524).cast()) }
    }
    #[doc = "0x210 - core1 region permission register 1."]
    #[inline(always)]
    pub const fn core_1_region_pms_constrain_1(self) -> CORE_1_REGION_PMS_CONSTRAIN_1 {
        unsafe { <CORE_1_REGION_PMS_CONSTRAIN_1>::from_ptr(self.ptr.wrapping_add(528).cast()) }
    }
    #[doc = "0x214 - core1 region permission register 2."]
    #[inline(always)]
    pub const fn core_1_region_pms_constrain_2(self) -> CORE_1_REGION_PMS_CONSTRAIN_2 {
        unsafe { <CORE_1_REGION_PMS_CONSTRAIN_2>::from_ptr(self.ptr.wrapping_add(532).cast()) }
    }
    #[doc = "0x218 - core1 region permission register 3."]
    #[inline(always)]
    pub const fn core_1_region_pms_constrain_3(self) -> CORE_1_REGION_PMS_CONSTRAIN_3 {
        unsafe { <CORE_1_REGION_PMS_CONSTRAIN_3>::from_ptr(self.ptr.wrapping_add(536).cast()) }
    }
    #[doc = "0x21c - core1 region permission register 4."]
    #[inline(always)]
    pub const fn core_1_region_pms_constrain_4(self) -> CORE_1_REGION_PMS_CONSTRAIN_4 {
        unsafe { <CORE_1_REGION_PMS_CONSTRAIN_4>::from_ptr(self.ptr.wrapping_add(540).cast()) }
    }
    #[doc = "0x220 - core1 region permission register 5."]
    #[inline(always)]
    pub const fn core_1_region_pms_constrain_5(self) -> CORE_1_REGION_PMS_CONSTRAIN_5 {
        unsafe { <CORE_1_REGION_PMS_CONSTRAIN_5>::from_ptr(self.ptr.wrapping_add(544).cast()) }
    }
    #[doc = "0x224 - core1 region permission register 6."]
    #[inline(always)]
    pub const fn core_1_region_pms_constrain_6(self) -> CORE_1_REGION_PMS_CONSTRAIN_6 {
        unsafe { <CORE_1_REGION_PMS_CONSTRAIN_6>::from_ptr(self.ptr.wrapping_add(548).cast()) }
    }
    #[doc = "0x228 - core1 region permission register 7."]
    #[inline(always)]
    pub const fn core_1_region_pms_constrain_7(self) -> CORE_1_REGION_PMS_CONSTRAIN_7 {
        unsafe { <CORE_1_REGION_PMS_CONSTRAIN_7>::from_ptr(self.ptr.wrapping_add(552).cast()) }
    }
    #[doc = "0x22c - core1 region permission register 8."]
    #[inline(always)]
    pub const fn core_1_region_pms_constrain_8(self) -> CORE_1_REGION_PMS_CONSTRAIN_8 {
        unsafe { <CORE_1_REGION_PMS_CONSTRAIN_8>::from_ptr(self.ptr.wrapping_add(556).cast()) }
    }
    #[doc = "0x230 - core1 region permission register 9."]
    #[inline(always)]
    pub const fn core_1_region_pms_constrain_9(self) -> CORE_1_REGION_PMS_CONSTRAIN_9 {
        unsafe { <CORE_1_REGION_PMS_CONSTRAIN_9>::from_ptr(self.ptr.wrapping_add(560).cast()) }
    }
    #[doc = "0x234 - core1 region permission register 10."]
    #[inline(always)]
    pub const fn core_1_region_pms_constrain_10(self) -> CORE_1_REGION_PMS_CONSTRAIN_10 {
        unsafe { <CORE_1_REGION_PMS_CONSTRAIN_10>::from_ptr(self.ptr.wrapping_add(564).cast()) }
    }
    #[doc = "0x238 - core1 region permission register 11."]
    #[inline(always)]
    pub const fn core_1_region_pms_constrain_11(self) -> CORE_1_REGION_PMS_CONSTRAIN_11 {
        unsafe { <CORE_1_REGION_PMS_CONSTRAIN_11>::from_ptr(self.ptr.wrapping_add(568).cast()) }
    }
    #[doc = "0x23c - core1 region permission register 12."]
    #[inline(always)]
    pub const fn core_1_region_pms_constrain_12(self) -> CORE_1_REGION_PMS_CONSTRAIN_12 {
        unsafe { <CORE_1_REGION_PMS_CONSTRAIN_12>::from_ptr(self.ptr.wrapping_add(572).cast()) }
    }
    #[doc = "0x240 - core1 region permission register 13."]
    #[inline(always)]
    pub const fn core_1_region_pms_constrain_13(self) -> CORE_1_REGION_PMS_CONSTRAIN_13 {
        unsafe { <CORE_1_REGION_PMS_CONSTRAIN_13>::from_ptr(self.ptr.wrapping_add(576).cast()) }
    }
    #[doc = "0x244 - core1 region permission register 14."]
    #[inline(always)]
    pub const fn core_1_region_pms_constrain_14(self) -> CORE_1_REGION_PMS_CONSTRAIN_14 {
        unsafe { <CORE_1_REGION_PMS_CONSTRAIN_14>::from_ptr(self.ptr.wrapping_add(580).cast()) }
    }
    #[doc = "0x248 - core1 permission report register 0."]
    #[inline(always)]
    pub const fn core_1_pif_pms_monitor_0(self) -> CORE_1_PIF_PMS_MONITOR_0 {
        unsafe { <CORE_1_PIF_PMS_MONITOR_0>::from_ptr(self.ptr.wrapping_add(584).cast()) }
    }
    #[doc = "0x24c - core1 permission report register 1."]
    #[inline(always)]
    pub const fn core_1_pif_pms_monitor_1(self) -> CORE_1_PIF_PMS_MONITOR_1 {
        unsafe { <CORE_1_PIF_PMS_MONITOR_1>::from_ptr(self.ptr.wrapping_add(588).cast()) }
    }
    #[doc = "0x250 - core1 permission report register 2."]
    #[inline(always)]
    pub const fn core_1_pif_pms_monitor_2(self) -> CORE_1_PIF_PMS_MONITOR_2 {
        unsafe { <CORE_1_PIF_PMS_MONITOR_2>::from_ptr(self.ptr.wrapping_add(592).cast()) }
    }
    #[doc = "0x254 - core1 permission report register 3."]
    #[inline(always)]
    pub const fn core_1_pif_pms_monitor_3(self) -> CORE_1_PIF_PMS_MONITOR_3 {
        unsafe { <CORE_1_PIF_PMS_MONITOR_3>::from_ptr(self.ptr.wrapping_add(596).cast()) }
    }
    #[doc = "0x258 - core1 permission report register 4."]
    #[inline(always)]
    pub const fn core_1_pif_pms_monitor_4(self) -> CORE_1_PIF_PMS_MONITOR_4 {
        unsafe { <CORE_1_PIF_PMS_MONITOR_4>::from_ptr(self.ptr.wrapping_add(600).cast()) }
    }
    #[doc = "0x25c - core1 permission report register 5."]
    #[inline(always)]
    pub const fn core_1_pif_pms_monitor_5(self) -> CORE_1_PIF_PMS_MONITOR_5 {
        unsafe { <CORE_1_PIF_PMS_MONITOR_5>::from_ptr(self.ptr.wrapping_add(604).cast()) }
    }
    #[doc = "0x260 - core1 permission report register 6."]
    #[inline(always)]
    pub const fn core_1_pif_pms_monitor_6(self) -> CORE_1_PIF_PMS_MONITOR_6 {
        unsafe { <CORE_1_PIF_PMS_MONITOR_6>::from_ptr(self.ptr.wrapping_add(608).cast()) }
    }
    #[doc = "0x264 - core1 vecbase override configuration register 0"]
    #[inline(always)]
    pub const fn core_1_vecbase_override_lock(self) -> CORE_1_VECBASE_OVERRIDE_LOCK {
        unsafe { <CORE_1_VECBASE_OVERRIDE_LOCK>::from_ptr(self.ptr.wrapping_add(612).cast()) }
    }
    #[doc = "0x268 - core1 vecbase override configuration register 0"]
    #[inline(always)]
    pub const fn core_1_vecbase_override_0(self) -> CORE_1_VECBASE_OVERRIDE_0 {
        unsafe { <CORE_1_VECBASE_OVERRIDE_0>::from_ptr(self.ptr.wrapping_add(616).cast()) }
    }
    #[doc = "0x26c - core1 vecbase override configuration register 1"]
    #[inline(always)]
    pub const fn core_1_vecbase_override_1(self) -> CORE_1_VECBASE_OVERRIDE_1 {
        unsafe { <CORE_1_VECBASE_OVERRIDE_1>::from_ptr(self.ptr.wrapping_add(620).cast()) }
    }
    #[doc = "0x270 - core1 vecbase override configuration register 1"]
    #[inline(always)]
    pub const fn core_1_vecbase_override_2(self) -> CORE_1_VECBASE_OVERRIDE_2 {
        unsafe { <CORE_1_VECBASE_OVERRIDE_2>::from_ptr(self.ptr.wrapping_add(624).cast()) }
    }
    #[doc = "0x274 - core1 toomanyexception override configuration register 0."]
    #[inline(always)]
    pub const fn core_1_toomanyexceptions_m_override_0(
        self,
    ) -> CORE_1_TOOMANYEXCEPTIONS_M_OVERRIDE_0 {
        unsafe {
            <CORE_1_TOOMANYEXCEPTIONS_M_OVERRIDE_0>::from_ptr(self.ptr.wrapping_add(628).cast())
        }
    }
    #[doc = "0x278 - core1 toomanyexception override configuration register 1."]
    #[inline(always)]
    pub const fn core_1_toomanyexceptions_m_override_1(
        self,
    ) -> CORE_1_TOOMANYEXCEPTIONS_M_OVERRIDE_1 {
        unsafe {
            <CORE_1_TOOMANYEXCEPTIONS_M_OVERRIDE_1>::from_ptr(self.ptr.wrapping_add(632).cast())
        }
    }
    #[doc = "0x27c - BackUp access peripherals permission configuration register 0."]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_0(self) -> BACKUP_BUS_PMS_CONSTRAIN_0 {
        unsafe { <BACKUP_BUS_PMS_CONSTRAIN_0>::from_ptr(self.ptr.wrapping_add(636).cast()) }
    }
    #[doc = "0x280 - BackUp access peripherals permission configuration register 1."]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_1(self) -> BACKUP_BUS_PMS_CONSTRAIN_1 {
        unsafe { <BACKUP_BUS_PMS_CONSTRAIN_1>::from_ptr(self.ptr.wrapping_add(640).cast()) }
    }
    #[doc = "0x284 - BackUp access peripherals permission configuration register 2."]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_2(self) -> BACKUP_BUS_PMS_CONSTRAIN_2 {
        unsafe { <BACKUP_BUS_PMS_CONSTRAIN_2>::from_ptr(self.ptr.wrapping_add(644).cast()) }
    }
    #[doc = "0x288 - BackUp access peripherals permission configuration register 3."]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_3(self) -> BACKUP_BUS_PMS_CONSTRAIN_3 {
        unsafe { <BACKUP_BUS_PMS_CONSTRAIN_3>::from_ptr(self.ptr.wrapping_add(648).cast()) }
    }
    #[doc = "0x28c - BackUp access peripherals permission configuration register 4."]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_4(self) -> BACKUP_BUS_PMS_CONSTRAIN_4 {
        unsafe { <BACKUP_BUS_PMS_CONSTRAIN_4>::from_ptr(self.ptr.wrapping_add(652).cast()) }
    }
    #[doc = "0x290 - BackUp access peripherals permission configuration register 5."]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_5(self) -> BACKUP_BUS_PMS_CONSTRAIN_5 {
        unsafe { <BACKUP_BUS_PMS_CONSTRAIN_5>::from_ptr(self.ptr.wrapping_add(656).cast()) }
    }
    #[doc = "0x294 - BackUp access peripherals permission configuration register 6."]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_6(self) -> BACKUP_BUS_PMS_CONSTRAIN_6 {
        unsafe { <BACKUP_BUS_PMS_CONSTRAIN_6>::from_ptr(self.ptr.wrapping_add(660).cast()) }
    }
    #[doc = "0x298 - BackUp permission report register 0."]
    #[inline(always)]
    pub const fn backup_bus_pms_monitor_0(self) -> BACKUP_BUS_PMS_MONITOR_0 {
        unsafe { <BACKUP_BUS_PMS_MONITOR_0>::from_ptr(self.ptr.wrapping_add(664).cast()) }
    }
    #[doc = "0x29c - BackUp permission report register 1."]
    #[inline(always)]
    pub const fn backup_bus_pms_monitor_1(self) -> BACKUP_BUS_PMS_MONITOR_1 {
        unsafe { <BACKUP_BUS_PMS_MONITOR_1>::from_ptr(self.ptr.wrapping_add(668).cast()) }
    }
    #[doc = "0x2a0 - BackUp permission report register 2."]
    #[inline(always)]
    pub const fn backup_bus_pms_monitor_2(self) -> BACKUP_BUS_PMS_MONITOR_2 {
        unsafe { <BACKUP_BUS_PMS_MONITOR_2>::from_ptr(self.ptr.wrapping_add(672).cast()) }
    }
    #[doc = "0x2a4 - BackUp permission report register 3."]
    #[inline(always)]
    pub const fn backup_bus_pms_monitor_3(self) -> BACKUP_BUS_PMS_MONITOR_3 {
        unsafe { <BACKUP_BUS_PMS_MONITOR_3>::from_ptr(self.ptr.wrapping_add(676).cast()) }
    }
    #[doc = "0x2a8 - EDMA boundary lock register."]
    #[inline(always)]
    pub const fn edma_boundary_lock(self) -> EDMA_BOUNDARY_LOCK {
        unsafe { <EDMA_BOUNDARY_LOCK>::from_ptr(self.ptr.wrapping_add(680).cast()) }
    }
    #[doc = "0x2ac - EDMA boundary 0 configuration"]
    #[inline(always)]
    pub const fn edma_boundary_0(self) -> EDMA_BOUNDARY_0 {
        unsafe { <EDMA_BOUNDARY_0>::from_ptr(self.ptr.wrapping_add(684).cast()) }
    }
    #[doc = "0x2b0 - EDMA boundary 1 configuration"]
    #[inline(always)]
    pub const fn edma_boundary_1(self) -> EDMA_BOUNDARY_1 {
        unsafe { <EDMA_BOUNDARY_1>::from_ptr(self.ptr.wrapping_add(688).cast()) }
    }
    #[doc = "0x2b4 - EDMA boundary 2 configuration"]
    #[inline(always)]
    pub const fn edma_boundary_2(self) -> EDMA_BOUNDARY_2 {
        unsafe { <EDMA_BOUNDARY_2>::from_ptr(self.ptr.wrapping_add(692).cast()) }
    }
    #[doc = "0x2b8 - EDMA-SPI2 permission lock register."]
    #[inline(always)]
    pub const fn edma_pms_spi2_lock(self) -> EDMA_PMS_SPI2_LOCK {
        unsafe { <EDMA_PMS_SPI2_LOCK>::from_ptr(self.ptr.wrapping_add(696).cast()) }
    }
    #[doc = "0x2bc - EDMA-SPI2 permission control register."]
    #[inline(always)]
    pub const fn edma_pms_spi2(self) -> EDMA_PMS_SPI2 {
        unsafe { <EDMA_PMS_SPI2>::from_ptr(self.ptr.wrapping_add(700).cast()) }
    }
    #[doc = "0x2c0 - EDMA-SPI3 permission lock register."]
    #[inline(always)]
    pub const fn edma_pms_spi3_lock(self) -> EDMA_PMS_SPI3_LOCK {
        unsafe { <EDMA_PMS_SPI3_LOCK>::from_ptr(self.ptr.wrapping_add(704).cast()) }
    }
    #[doc = "0x2c4 - EDMA-SPI3 permission control register."]
    #[inline(always)]
    pub const fn edma_pms_spi3(self) -> EDMA_PMS_SPI3 {
        unsafe { <EDMA_PMS_SPI3>::from_ptr(self.ptr.wrapping_add(708).cast()) }
    }
    #[doc = "0x2c8 - EDMA-UHCI0 permission lock register."]
    #[inline(always)]
    pub const fn edma_pms_uhci0_lock(self) -> EDMA_PMS_UHCI0_LOCK {
        unsafe { <EDMA_PMS_UHCI0_LOCK>::from_ptr(self.ptr.wrapping_add(712).cast()) }
    }
    #[doc = "0x2cc - EDMA-UHCI0 permission control register."]
    #[inline(always)]
    pub const fn edma_pms_uhci0(self) -> EDMA_PMS_UHCI0 {
        unsafe { <EDMA_PMS_UHCI0>::from_ptr(self.ptr.wrapping_add(716).cast()) }
    }
    #[doc = "0x2d0 - EDMA-I2S0 permission lock register."]
    #[inline(always)]
    pub const fn edma_pms_i2s0_lock(self) -> EDMA_PMS_I2S0_LOCK {
        unsafe { <EDMA_PMS_I2S0_LOCK>::from_ptr(self.ptr.wrapping_add(720).cast()) }
    }
    #[doc = "0x2d4 - EDMA-I2S0 permission control register."]
    #[inline(always)]
    pub const fn edma_pms_i2s0(self) -> EDMA_PMS_I2S0 {
        unsafe { <EDMA_PMS_I2S0>::from_ptr(self.ptr.wrapping_add(724).cast()) }
    }
    #[doc = "0x2d8 - EDMA-I2S1 permission lock register."]
    #[inline(always)]
    pub const fn edma_pms_i2s1_lock(self) -> EDMA_PMS_I2S1_LOCK {
        unsafe { <EDMA_PMS_I2S1_LOCK>::from_ptr(self.ptr.wrapping_add(728).cast()) }
    }
    #[doc = "0x2dc - EDMA-I2S1 permission control register."]
    #[inline(always)]
    pub const fn edma_pms_i2s1(self) -> EDMA_PMS_I2S1 {
        unsafe { <EDMA_PMS_I2S1>::from_ptr(self.ptr.wrapping_add(732).cast()) }
    }
    #[doc = "0x2e0 - EDMA-LCD/CAM permission lock register."]
    #[inline(always)]
    pub const fn edma_pms_lcd_cam_lock(self) -> EDMA_PMS_LCD_CAM_LOCK {
        unsafe { <EDMA_PMS_LCD_CAM_LOCK>::from_ptr(self.ptr.wrapping_add(736).cast()) }
    }
    #[doc = "0x2e4 - EDMA-LCD/CAM permission control register."]
    #[inline(always)]
    pub const fn edma_pms_lcd_cam(self) -> EDMA_PMS_LCD_CAM {
        unsafe { <EDMA_PMS_LCD_CAM>::from_ptr(self.ptr.wrapping_add(740).cast()) }
    }
    #[doc = "0x2e8 - EDMA-AES permission lock register."]
    #[inline(always)]
    pub const fn edma_pms_aes_lock(self) -> EDMA_PMS_AES_LOCK {
        unsafe { <EDMA_PMS_AES_LOCK>::from_ptr(self.ptr.wrapping_add(744).cast()) }
    }
    #[doc = "0x2ec - EDMA-AES permission control register."]
    #[inline(always)]
    pub const fn edma_pms_aes(self) -> EDMA_PMS_AES {
        unsafe { <EDMA_PMS_AES>::from_ptr(self.ptr.wrapping_add(748).cast()) }
    }
    #[doc = "0x2f0 - EDMA-SHA permission lock register."]
    #[inline(always)]
    pub const fn edma_pms_sha_lock(self) -> EDMA_PMS_SHA_LOCK {
        unsafe { <EDMA_PMS_SHA_LOCK>::from_ptr(self.ptr.wrapping_add(752).cast()) }
    }
    #[doc = "0x2f4 - EDMA-SHA permission control register."]
    #[inline(always)]
    pub const fn edma_pms_sha(self) -> EDMA_PMS_SHA {
        unsafe { <EDMA_PMS_SHA>::from_ptr(self.ptr.wrapping_add(756).cast()) }
    }
    #[doc = "0x2f8 - EDMA-ADC/DAC permission lock register."]
    #[inline(always)]
    pub const fn edma_pms_adc_dac_lock(self) -> EDMA_PMS_ADC_DAC_LOCK {
        unsafe { <EDMA_PMS_ADC_DAC_LOCK>::from_ptr(self.ptr.wrapping_add(760).cast()) }
    }
    #[doc = "0x2fc - EDMA-ADC/DAC permission control register."]
    #[inline(always)]
    pub const fn edma_pms_adc_dac(self) -> EDMA_PMS_ADC_DAC {
        unsafe { <EDMA_PMS_ADC_DAC>::from_ptr(self.ptr.wrapping_add(764).cast()) }
    }
    #[doc = "0x300 - EDMA-RMT permission lock register."]
    #[inline(always)]
    pub const fn edma_pms_rmt_lock(self) -> EDMA_PMS_RMT_LOCK {
        unsafe { <EDMA_PMS_RMT_LOCK>::from_ptr(self.ptr.wrapping_add(768).cast()) }
    }
    #[doc = "0x304 - EDMA-RMT permission control register."]
    #[inline(always)]
    pub const fn edma_pms_rmt(self) -> EDMA_PMS_RMT {
        unsafe { <EDMA_PMS_RMT>::from_ptr(self.ptr.wrapping_add(772).cast()) }
    }
    #[doc = "0x308 - Sensitive module clock gate configuration register."]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(776).cast()) }
    }
    #[doc = "0x30c - RTC coprocessor permission register."]
    #[inline(always)]
    pub const fn rtc_pms(self) -> RTC_PMS {
        unsafe { <RTC_PMS>::from_ptr(self.ptr.wrapping_add(780).cast()) }
    }
    #[doc = "0xffc - Sensitive version register."]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(4092).cast()) }
    }
}
#[doc = "Cache data array configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](cache_dataarray_connect_0::R), [`W`](cache_dataarray_connect_0::W)."]
pub type CACHE_DATAARRAY_CONNECT_0 =
    crate::Reg<cache_dataarray_connect_0::CACHE_DATAARRAY_CONNECT_0_SPEC>;
#[doc = "Cache data array configuration register 0."]
pub mod cache_dataarray_connect_0;
#[doc = "Cache data array configuration register 1.\n\nRead-write, reset value `0xff`. Fields: [`R`](cache_dataarray_connect_1::R), [`W`](cache_dataarray_connect_1::W)."]
pub type CACHE_DATAARRAY_CONNECT_1 =
    crate::Reg<cache_dataarray_connect_1::CACHE_DATAARRAY_CONNECT_1_SPEC>;
#[doc = "Cache data array configuration register 1."]
pub mod cache_dataarray_connect_1;
#[doc = "APB peripheral configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](apb_peripheral_access_0::R), [`W`](apb_peripheral_access_0::W)."]
pub type APB_PERIPHERAL_ACCESS_0 =
    crate::Reg<apb_peripheral_access_0::APB_PERIPHERAL_ACCESS_0_SPEC>;
#[doc = "APB peripheral configuration register 0."]
pub mod apb_peripheral_access_0;
#[doc = "APB peripheral configuration register 1.\n\nRead-write, reset value `0x01`. Fields: [`R`](apb_peripheral_access_1::R), [`W`](apb_peripheral_access_1::W)."]
pub type APB_PERIPHERAL_ACCESS_1 =
    crate::Reg<apb_peripheral_access_1::APB_PERIPHERAL_ACCESS_1_SPEC>;
#[doc = "APB peripheral configuration register 1."]
pub mod apb_peripheral_access_1;
#[doc = "Internal SRAM configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](internal_sram_usage_0::R), [`W`](internal_sram_usage_0::W)."]
pub type INTERNAL_SRAM_USAGE_0 = crate::Reg<internal_sram_usage_0::INTERNAL_SRAM_USAGE_0_SPEC>;
#[doc = "Internal SRAM configuration register 0."]
pub mod internal_sram_usage_0;
#[doc = "Internal SRAM configuration register 1.\n\nRead-write, reset value `0x07ff`. Fields: [`R`](internal_sram_usage_1::R), [`W`](internal_sram_usage_1::W)."]
pub type INTERNAL_SRAM_USAGE_1 = crate::Reg<internal_sram_usage_1::INTERNAL_SRAM_USAGE_1_SPEC>;
#[doc = "Internal SRAM configuration register 1."]
pub mod internal_sram_usage_1;
#[doc = "Internal SRAM configuration register 2.\n\nRead-write, reset value `0`. Fields: [`R`](internal_sram_usage_2::R), [`W`](internal_sram_usage_2::W)."]
pub type INTERNAL_SRAM_USAGE_2 = crate::Reg<internal_sram_usage_2::INTERNAL_SRAM_USAGE_2_SPEC>;
#[doc = "Internal SRAM configuration register 2."]
pub mod internal_sram_usage_2;
#[doc = "Internal SRAM configuration register 3.\n\nRead-write, reset value `0`. Fields: [`R`](internal_sram_usage_3::R), [`W`](internal_sram_usage_3::W)."]
pub type INTERNAL_SRAM_USAGE_3 = crate::Reg<internal_sram_usage_3::INTERNAL_SRAM_USAGE_3_SPEC>;
#[doc = "Internal SRAM configuration register 3."]
pub mod internal_sram_usage_3;
#[doc = "Internal SRAM configuration register 4.\n\nRead-write, reset value `0`. Fields: [`R`](internal_sram_usage_4::R), [`W`](internal_sram_usage_4::W)."]
pub type INTERNAL_SRAM_USAGE_4 = crate::Reg<internal_sram_usage_4::INTERNAL_SRAM_USAGE_4_SPEC>;
#[doc = "Internal SRAM configuration register 4."]
pub mod internal_sram_usage_4;
#[doc = "Retention configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](retention_disable::R), [`W`](retention_disable::W)."]
pub type RETENTION_DISABLE = crate::Reg<retention_disable::RETENTION_DISABLE_SPEC>;
#[doc = "Retention configuration register."]
pub mod retention_disable;
#[doc = "Cache tag configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](cache_tag_access_0::R), [`W`](cache_tag_access_0::W)."]
pub type CACHE_TAG_ACCESS_0 = crate::Reg<cache_tag_access_0::CACHE_TAG_ACCESS_0_SPEC>;
#[doc = "Cache tag configuration register 0."]
pub mod cache_tag_access_0;
#[doc = "Cache tag configuration register 1.\n\nRead-write, reset value `0x0f`. Fields: [`R`](cache_tag_access_1::R), [`W`](cache_tag_access_1::W)."]
pub type CACHE_TAG_ACCESS_1 = crate::Reg<cache_tag_access_1::CACHE_TAG_ACCESS_1_SPEC>;
#[doc = "Cache tag configuration register 1."]
pub mod cache_tag_access_1;
#[doc = "Cache MMU configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](cache_mmu_access_0::R), [`W`](cache_mmu_access_0::W)."]
pub type CACHE_MMU_ACCESS_0 = crate::Reg<cache_mmu_access_0::CACHE_MMU_ACCESS_0_SPEC>;
#[doc = "Cache MMU configuration register 0."]
pub mod cache_mmu_access_0;
#[doc = "Cache MMU configuration register 1.\n\nRead-write, reset value `0x03`. Fields: [`R`](cache_mmu_access_1::R), [`W`](cache_mmu_access_1::W)."]
pub type CACHE_MMU_ACCESS_1 = crate::Reg<cache_mmu_access_1::CACHE_MMU_ACCESS_1_SPEC>;
#[doc = "Cache MMU configuration register 1."]
pub mod cache_mmu_access_1;
#[doc = "Cluster DMA_APBPERI%s, containing DMA_APBPERI*_PMS_CONSTRAIN_0, DMA_APBPERI*_PMS_CONSTRAIN_1"]
pub use self::dma_apbperi::DMA_APBPERI;
#[doc = r"Cluster"]
#[doc = "Cluster DMA_APBPERI%s, containing DMA_APBPERI*_PMS_CONSTRAIN_0, DMA_APBPERI*_PMS_CONSTRAIN_1"]
pub mod dma_apbperi;
#[doc = "dma permission monitor configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](dma_apbperi_pms_monitor_0::R), [`W`](dma_apbperi_pms_monitor_0::W)."]
pub type DMA_APBPERI_PMS_MONITOR_0 =
    crate::Reg<dma_apbperi_pms_monitor_0::DMA_APBPERI_PMS_MONITOR_0_SPEC>;
#[doc = "dma permission monitor configuration register 0."]
pub mod dma_apbperi_pms_monitor_0;
#[doc = "dma permission monitor configuration register 1.\n\nRead-write, reset value `0x03`. Fields: [`R`](dma_apbperi_pms_monitor_1::R), [`W`](dma_apbperi_pms_monitor_1::W)."]
pub type DMA_APBPERI_PMS_MONITOR_1 =
    crate::Reg<dma_apbperi_pms_monitor_1::DMA_APBPERI_PMS_MONITOR_1_SPEC>;
#[doc = "dma permission monitor configuration register 1."]
pub mod dma_apbperi_pms_monitor_1;
#[doc = "dma permission monitor configuration register 2.\n\nRead-only, reset value `0`. Fields: [`R`](dma_apbperi_pms_monitor_2::R)."]
pub type DMA_APBPERI_PMS_MONITOR_2 =
    crate::Reg<dma_apbperi_pms_monitor_2::DMA_APBPERI_PMS_MONITOR_2_SPEC>;
#[doc = "dma permission monitor configuration register 2."]
pub mod dma_apbperi_pms_monitor_2;
#[doc = "dma permission monitor configuration register 3.\n\nRead-only, reset value `0`. Fields: [`R`](dma_apbperi_pms_monitor_3::R)."]
pub type DMA_APBPERI_PMS_MONITOR_3 =
    crate::Reg<dma_apbperi_pms_monitor_3::DMA_APBPERI_PMS_MONITOR_3_SPEC>;
#[doc = "dma permission monitor configuration register 3."]
pub mod dma_apbperi_pms_monitor_3;
#[doc = "sram split line configuration register 0\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_dma_split_line_constrain_0::R), [`W`](core_x_iram0_dram0_dma_split_line_constrain_0::W)."]
pub type CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0 = crate :: Reg < core_x_iram0_dram0_dma_split_line_constrain_0 :: CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0_SPEC > ;
#[doc = "sram split line configuration register 0"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_0;
#[doc = "sram split line configuration register 1\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_dma_split_line_constrain_1::R), [`W`](core_x_iram0_dram0_dma_split_line_constrain_1::W)."]
pub type CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1 = crate :: Reg < core_x_iram0_dram0_dma_split_line_constrain_1 :: CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1_SPEC > ;
#[doc = "sram split line configuration register 1"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_1;
#[doc = "sram split line configuration register 1\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_dma_split_line_constrain_2::R), [`W`](core_x_iram0_dram0_dma_split_line_constrain_2::W)."]
pub type CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_2 = crate :: Reg < core_x_iram0_dram0_dma_split_line_constrain_2 :: CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_2_SPEC > ;
#[doc = "sram split line configuration register 1"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_2;
#[doc = "sram split line configuration register 1\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_dma_split_line_constrain_3::R), [`W`](core_x_iram0_dram0_dma_split_line_constrain_3::W)."]
pub type CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_3 = crate :: Reg < core_x_iram0_dram0_dma_split_line_constrain_3 :: CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_3_SPEC > ;
#[doc = "sram split line configuration register 1"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_3;
#[doc = "sram split line configuration register 1\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_dma_split_line_constrain_4::R), [`W`](core_x_iram0_dram0_dma_split_line_constrain_4::W)."]
pub type CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4 = crate :: Reg < core_x_iram0_dram0_dma_split_line_constrain_4 :: CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4_SPEC > ;
#[doc = "sram split line configuration register 1"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_4;
#[doc = "sram split line configuration register 1\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_dma_split_line_constrain_5::R), [`W`](core_x_iram0_dram0_dma_split_line_constrain_5::W)."]
pub type CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5 = crate :: Reg < core_x_iram0_dram0_dma_split_line_constrain_5 :: CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_SPEC > ;
#[doc = "sram split line configuration register 1"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_5;
#[doc = "corex iram0 permission configuration register 0\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_pms_constrain_0::R), [`W`](core_x_iram0_pms_constrain_0::W)."]
pub type CORE_X_IRAM0_PMS_CONSTRAIN_0 =
    crate::Reg<core_x_iram0_pms_constrain_0::CORE_X_IRAM0_PMS_CONSTRAIN_0_SPEC>;
#[doc = "corex iram0 permission configuration register 0"]
pub mod core_x_iram0_pms_constrain_0;
#[doc = "corex iram0 permission configuration register 0\n\nRead-write, reset value `0x001f_ffff`. Fields: [`R`](core_x_iram0_pms_constrain_1::R), [`W`](core_x_iram0_pms_constrain_1::W)."]
pub type CORE_X_IRAM0_PMS_CONSTRAIN_1 =
    crate::Reg<core_x_iram0_pms_constrain_1::CORE_X_IRAM0_PMS_CONSTRAIN_1_SPEC>;
#[doc = "corex iram0 permission configuration register 0"]
pub mod core_x_iram0_pms_constrain_1;
#[doc = "corex iram0 permission configuration register 1\n\nRead-write, reset value `0x001f_ffff`. Fields: [`R`](core_x_iram0_pms_constrain_2::R), [`W`](core_x_iram0_pms_constrain_2::W)."]
pub type CORE_X_IRAM0_PMS_CONSTRAIN_2 =
    crate::Reg<core_x_iram0_pms_constrain_2::CORE_X_IRAM0_PMS_CONSTRAIN_2_SPEC>;
#[doc = "corex iram0 permission configuration register 1"]
pub mod core_x_iram0_pms_constrain_2;
#[doc = "core0 iram0 permission monitor configuration register 0\n\nRead-write, reset value `0`. Fields: [`R`](core_0_iram0_pms_monitor_0::R), [`W`](core_0_iram0_pms_monitor_0::W)."]
pub type CORE_0_IRAM0_PMS_MONITOR_0 =
    crate::Reg<core_0_iram0_pms_monitor_0::CORE_0_IRAM0_PMS_MONITOR_0_SPEC>;
#[doc = "core0 iram0 permission monitor configuration register 0"]
pub mod core_0_iram0_pms_monitor_0;
#[doc = "core0 iram0 permission monitor configuration register 1\n\nRead-write, reset value `0x03`. Fields: [`R`](core_0_iram0_pms_monitor_1::R), [`W`](core_0_iram0_pms_monitor_1::W)."]
pub type CORE_0_IRAM0_PMS_MONITOR_1 =
    crate::Reg<core_0_iram0_pms_monitor_1::CORE_0_IRAM0_PMS_MONITOR_1_SPEC>;
#[doc = "core0 iram0 permission monitor configuration register 1"]
pub mod core_0_iram0_pms_monitor_1;
#[doc = "core0 iram0 permission monitor configuration register 2\n\nRead-only, reset value `0`. Fields: [`R`](core_0_iram0_pms_monitor_2::R)."]
pub type CORE_0_IRAM0_PMS_MONITOR_2 =
    crate::Reg<core_0_iram0_pms_monitor_2::CORE_0_IRAM0_PMS_MONITOR_2_SPEC>;
#[doc = "core0 iram0 permission monitor configuration register 2"]
pub mod core_0_iram0_pms_monitor_2;
#[doc = "core1 iram0 permission monitor configuration register 0\n\nRead-write, reset value `0`. Fields: [`R`](core_1_iram0_pms_monitor_0::R), [`W`](core_1_iram0_pms_monitor_0::W)."]
pub type CORE_1_IRAM0_PMS_MONITOR_0 =
    crate::Reg<core_1_iram0_pms_monitor_0::CORE_1_IRAM0_PMS_MONITOR_0_SPEC>;
#[doc = "core1 iram0 permission monitor configuration register 0"]
pub mod core_1_iram0_pms_monitor_0;
#[doc = "core1 iram0 permission monitor configuration register 1\n\nRead-write, reset value `0x03`. Fields: [`R`](core_1_iram0_pms_monitor_1::R), [`W`](core_1_iram0_pms_monitor_1::W)."]
pub type CORE_1_IRAM0_PMS_MONITOR_1 =
    crate::Reg<core_1_iram0_pms_monitor_1::CORE_1_IRAM0_PMS_MONITOR_1_SPEC>;
#[doc = "core1 iram0 permission monitor configuration register 1"]
pub mod core_1_iram0_pms_monitor_1;
#[doc = "core1 iram0 permission monitor configuration register 2\n\nRead-only, reset value `0`. Fields: [`R`](core_1_iram0_pms_monitor_2::R)."]
pub type CORE_1_IRAM0_PMS_MONITOR_2 =
    crate::Reg<core_1_iram0_pms_monitor_2::CORE_1_IRAM0_PMS_MONITOR_2_SPEC>;
#[doc = "core1 iram0 permission monitor configuration register 2"]
pub mod core_1_iram0_pms_monitor_2;
#[doc = "corex dram0 permission configuration register 0\n\nRead-write, reset value `0`. Fields: [`R`](core_x_dram0_pms_constrain_0::R), [`W`](core_x_dram0_pms_constrain_0::W)."]
pub type CORE_X_DRAM0_PMS_CONSTRAIN_0 =
    crate::Reg<core_x_dram0_pms_constrain_0::CORE_X_DRAM0_PMS_CONSTRAIN_0_SPEC>;
#[doc = "corex dram0 permission configuration register 0"]
pub mod core_x_dram0_pms_constrain_0;
#[doc = "corex dram0 permission configuration register 1\n\nRead-write, reset value `0x0fff_ffff`. Fields: [`R`](core_x_dram0_pms_constrain_1::R), [`W`](core_x_dram0_pms_constrain_1::W)."]
pub type CORE_X_DRAM0_PMS_CONSTRAIN_1 =
    crate::Reg<core_x_dram0_pms_constrain_1::CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC>;
#[doc = "corex dram0 permission configuration register 1"]
pub mod core_x_dram0_pms_constrain_1;
#[doc = "core0 dram0 permission monitor configuration register 0\n\nRead-write, reset value `0`. Fields: [`R`](core_0_dram0_pms_monitor_0::R), [`W`](core_0_dram0_pms_monitor_0::W)."]
pub type CORE_0_DRAM0_PMS_MONITOR_0 =
    crate::Reg<core_0_dram0_pms_monitor_0::CORE_0_DRAM0_PMS_MONITOR_0_SPEC>;
#[doc = "core0 dram0 permission monitor configuration register 0"]
pub mod core_0_dram0_pms_monitor_0;
#[doc = "core0 dram0 permission monitor configuration register 1\n\nRead-write, reset value `0x03`. Fields: [`R`](core_0_dram0_pms_monitor_1::R), [`W`](core_0_dram0_pms_monitor_1::W)."]
pub type CORE_0_DRAM0_PMS_MONITOR_1 =
    crate::Reg<core_0_dram0_pms_monitor_1::CORE_0_DRAM0_PMS_MONITOR_1_SPEC>;
#[doc = "core0 dram0 permission monitor configuration register 1"]
pub mod core_0_dram0_pms_monitor_1;
#[doc = "core0 dram0 permission monitor configuration register 2.\n\nRead-only, reset value `0`. Fields: [`R`](core_0_dram0_pms_monitor_2::R)."]
pub type CORE_0_DRAM0_PMS_MONITOR_2 =
    crate::Reg<core_0_dram0_pms_monitor_2::CORE_0_DRAM0_PMS_MONITOR_2_SPEC>;
#[doc = "core0 dram0 permission monitor configuration register 2."]
pub mod core_0_dram0_pms_monitor_2;
#[doc = "core0 dram0 permission monitor configuration register 3.\n\nRead-only, reset value `0`. Fields: [`R`](core_0_dram0_pms_monitor_3::R)."]
pub type CORE_0_DRAM0_PMS_MONITOR_3 =
    crate::Reg<core_0_dram0_pms_monitor_3::CORE_0_DRAM0_PMS_MONITOR_3_SPEC>;
#[doc = "core0 dram0 permission monitor configuration register 3."]
pub mod core_0_dram0_pms_monitor_3;
#[doc = "core1 dram0 permission monitor configuration register 0\n\nRead-write, reset value `0`. Fields: [`R`](core_1_dram0_pms_monitor_0::R), [`W`](core_1_dram0_pms_monitor_0::W)."]
pub type CORE_1_DRAM0_PMS_MONITOR_0 =
    crate::Reg<core_1_dram0_pms_monitor_0::CORE_1_DRAM0_PMS_MONITOR_0_SPEC>;
#[doc = "core1 dram0 permission monitor configuration register 0"]
pub mod core_1_dram0_pms_monitor_0;
#[doc = "core1 dram0 permission monitor configuration register 1\n\nRead-write, reset value `0x03`. Fields: [`R`](core_1_dram0_pms_monitor_1::R), [`W`](core_1_dram0_pms_monitor_1::W)."]
pub type CORE_1_DRAM0_PMS_MONITOR_1 =
    crate::Reg<core_1_dram0_pms_monitor_1::CORE_1_DRAM0_PMS_MONITOR_1_SPEC>;
#[doc = "core1 dram0 permission monitor configuration register 1"]
pub mod core_1_dram0_pms_monitor_1;
#[doc = "core1 dram0 permission monitor configuration register 2.\n\nRead-only, reset value `0`. Fields: [`R`](core_1_dram0_pms_monitor_2::R)."]
pub type CORE_1_DRAM0_PMS_MONITOR_2 =
    crate::Reg<core_1_dram0_pms_monitor_2::CORE_1_DRAM0_PMS_MONITOR_2_SPEC>;
#[doc = "core1 dram0 permission monitor configuration register 2."]
pub mod core_1_dram0_pms_monitor_2;
#[doc = "core1 dram0 permission monitor configuration register 3.\n\nRead-only, reset value `0`. Fields: [`R`](core_1_dram0_pms_monitor_3::R)."]
pub type CORE_1_DRAM0_PMS_MONITOR_3 =
    crate::Reg<core_1_dram0_pms_monitor_3::CORE_1_DRAM0_PMS_MONITOR_3_SPEC>;
#[doc = "core1 dram0 permission monitor configuration register 3."]
pub mod core_1_dram0_pms_monitor_3;
#[doc = "Core0 access peripherals permission configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](core_0_pif_pms_constrain_0::R), [`W`](core_0_pif_pms_constrain_0::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_0 =
    crate::Reg<core_0_pif_pms_constrain_0::CORE_0_PIF_PMS_CONSTRAIN_0_SPEC>;
#[doc = "Core0 access peripherals permission configuration register 0."]
pub mod core_0_pif_pms_constrain_0;
#[doc = "Core0 access peripherals permission configuration register 1.\n\nRead-write, reset value `0xff33_cfff`. Fields: [`R`](core_0_pif_pms_constrain_1::R), [`W`](core_0_pif_pms_constrain_1::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_1 =
    crate::Reg<core_0_pif_pms_constrain_1::CORE_0_PIF_PMS_CONSTRAIN_1_SPEC>;
#[doc = "Core0 access peripherals permission configuration register 1."]
pub mod core_0_pif_pms_constrain_1;
#[doc = "Core0 access peripherals permission configuration register 2.\n\nRead-write, reset value `0xffcf_fff3`. Fields: [`R`](core_0_pif_pms_constrain_2::R), [`W`](core_0_pif_pms_constrain_2::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_2 =
    crate::Reg<core_0_pif_pms_constrain_2::CORE_0_PIF_PMS_CONSTRAIN_2_SPEC>;
#[doc = "Core0 access peripherals permission configuration register 2."]
pub mod core_0_pif_pms_constrain_2;
#[doc = "Core0 access peripherals permission configuration register 3.\n\nRead-write, reset value `0x3cc3_ffff`. Fields: [`R`](core_0_pif_pms_constrain_3::R), [`W`](core_0_pif_pms_constrain_3::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_3 =
    crate::Reg<core_0_pif_pms_constrain_3::CORE_0_PIF_PMS_CONSTRAIN_3_SPEC>;
#[doc = "Core0 access peripherals permission configuration register 3."]
pub mod core_0_pif_pms_constrain_3;
#[doc = "Core0 access peripherals permission configuration register 4.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_0_pif_pms_constrain_4::R), [`W`](core_0_pif_pms_constrain_4::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_4 =
    crate::Reg<core_0_pif_pms_constrain_4::CORE_0_PIF_PMS_CONSTRAIN_4_SPEC>;
#[doc = "Core0 access peripherals permission configuration register 4."]
pub mod core_0_pif_pms_constrain_4;
#[doc = "Core0 access peripherals permission configuration register 5.\n\nRead-write, reset value `0xff33_cfff`. Fields: [`R`](core_0_pif_pms_constrain_5::R), [`W`](core_0_pif_pms_constrain_5::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_5 =
    crate::Reg<core_0_pif_pms_constrain_5::CORE_0_PIF_PMS_CONSTRAIN_5_SPEC>;
#[doc = "Core0 access peripherals permission configuration register 5."]
pub mod core_0_pif_pms_constrain_5;
#[doc = "Core0 access peripherals permission configuration register 6.\n\nRead-write, reset value `0xffcf_fff3`. Fields: [`R`](core_0_pif_pms_constrain_6::R), [`W`](core_0_pif_pms_constrain_6::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_6 =
    crate::Reg<core_0_pif_pms_constrain_6::CORE_0_PIF_PMS_CONSTRAIN_6_SPEC>;
#[doc = "Core0 access peripherals permission configuration register 6."]
pub mod core_0_pif_pms_constrain_6;
#[doc = "Core0 access peripherals permission configuration register 7.\n\nRead-write, reset value `0x3cc3_ffff`. Fields: [`R`](core_0_pif_pms_constrain_7::R), [`W`](core_0_pif_pms_constrain_7::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_7 =
    crate::Reg<core_0_pif_pms_constrain_7::CORE_0_PIF_PMS_CONSTRAIN_7_SPEC>;
#[doc = "Core0 access peripherals permission configuration register 7."]
pub mod core_0_pif_pms_constrain_7;
#[doc = "Core0 access peripherals permission configuration register 8.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_0_pif_pms_constrain_8::R), [`W`](core_0_pif_pms_constrain_8::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_8 =
    crate::Reg<core_0_pif_pms_constrain_8::CORE_0_PIF_PMS_CONSTRAIN_8_SPEC>;
#[doc = "Core0 access peripherals permission configuration register 8."]
pub mod core_0_pif_pms_constrain_8;
#[doc = "Core0 access peripherals permission configuration register 9.\n\nRead-write, reset value `0x003f_ffff`. Fields: [`R`](core_0_pif_pms_constrain_9::R), [`W`](core_0_pif_pms_constrain_9::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_9 =
    crate::Reg<core_0_pif_pms_constrain_9::CORE_0_PIF_PMS_CONSTRAIN_9_SPEC>;
#[doc = "Core0 access peripherals permission configuration register 9."]
pub mod core_0_pif_pms_constrain_9;
#[doc = "Core0 access peripherals permission configuration register 10.\n\nRead-write, reset value `0x0fff`. Fields: [`R`](core_0_pif_pms_constrain_10::R), [`W`](core_0_pif_pms_constrain_10::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_10 =
    crate::Reg<core_0_pif_pms_constrain_10::CORE_0_PIF_PMS_CONSTRAIN_10_SPEC>;
#[doc = "Core0 access peripherals permission configuration register 10."]
pub mod core_0_pif_pms_constrain_10;
#[doc = "Core0 access peripherals permission configuration register 11.\n\nRead-write, reset value `0x003f_ffff`. Fields: [`R`](core_0_pif_pms_constrain_11::R), [`W`](core_0_pif_pms_constrain_11::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_11 =
    crate::Reg<core_0_pif_pms_constrain_11::CORE_0_PIF_PMS_CONSTRAIN_11_SPEC>;
#[doc = "Core0 access peripherals permission configuration register 11."]
pub mod core_0_pif_pms_constrain_11;
#[doc = "Core0 access peripherals permission configuration register 12.\n\nRead-write, reset value `0x0fff`. Fields: [`R`](core_0_pif_pms_constrain_12::R), [`W`](core_0_pif_pms_constrain_12::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_12 =
    crate::Reg<core_0_pif_pms_constrain_12::CORE_0_PIF_PMS_CONSTRAIN_12_SPEC>;
#[doc = "Core0 access peripherals permission configuration register 12."]
pub mod core_0_pif_pms_constrain_12;
#[doc = "Core0 access peripherals permission configuration register 13.\n\nRead-write, reset value `0x003f_ffff`. Fields: [`R`](core_0_pif_pms_constrain_13::R), [`W`](core_0_pif_pms_constrain_13::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_13 =
    crate::Reg<core_0_pif_pms_constrain_13::CORE_0_PIF_PMS_CONSTRAIN_13_SPEC>;
#[doc = "Core0 access peripherals permission configuration register 13."]
pub mod core_0_pif_pms_constrain_13;
#[doc = "Core0 access peripherals permission configuration register 14.\n\nRead-write, reset value `0x0fff`. Fields: [`R`](core_0_pif_pms_constrain_14::R), [`W`](core_0_pif_pms_constrain_14::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_14 =
    crate::Reg<core_0_pif_pms_constrain_14::CORE_0_PIF_PMS_CONSTRAIN_14_SPEC>;
#[doc = "Core0 access peripherals permission configuration register 14."]
pub mod core_0_pif_pms_constrain_14;
#[doc = "Core0 region permission register 0.\n\nRead-write, reset value `0`. Fields: [`R`](core_0_region_pms_constrain_0::R), [`W`](core_0_region_pms_constrain_0::W)."]
pub type CORE_0_REGION_PMS_CONSTRAIN_0 =
    crate::Reg<core_0_region_pms_constrain_0::CORE_0_REGION_PMS_CONSTRAIN_0_SPEC>;
#[doc = "Core0 region permission register 0."]
pub mod core_0_region_pms_constrain_0;
#[doc = "Core0 region permission register 1.\n\nRead-write, reset value `0x003f_ffff`. Fields: [`R`](core_0_region_pms_constrain_1::R), [`W`](core_0_region_pms_constrain_1::W)."]
pub type CORE_0_REGION_PMS_CONSTRAIN_1 =
    crate::Reg<core_0_region_pms_constrain_1::CORE_0_REGION_PMS_CONSTRAIN_1_SPEC>;
#[doc = "Core0 region permission register 1."]
pub mod core_0_region_pms_constrain_1;
#[doc = "Core0 region permission register 2.\n\nRead-write, reset value `0x003f_ffff`. Fields: [`R`](core_0_region_pms_constrain_2::R), [`W`](core_0_region_pms_constrain_2::W)."]
pub type CORE_0_REGION_PMS_CONSTRAIN_2 =
    crate::Reg<core_0_region_pms_constrain_2::CORE_0_REGION_PMS_CONSTRAIN_2_SPEC>;
#[doc = "Core0 region permission register 2."]
pub mod core_0_region_pms_constrain_2;
#[doc = "Core0 region permission register 3.\n\nRead-write, reset value `0`. Fields: [`R`](core_0_region_pms_constrain_3::R), [`W`](core_0_region_pms_constrain_3::W)."]
pub type CORE_0_REGION_PMS_CONSTRAIN_3 =
    crate::Reg<core_0_region_pms_constrain_3::CORE_0_REGION_PMS_CONSTRAIN_3_SPEC>;
#[doc = "Core0 region permission register 3."]
pub mod core_0_region_pms_constrain_3;
#[doc = "Core0 region permission register 4.\n\nRead-write, reset value `0`. Fields: [`R`](core_0_region_pms_constrain_4::R), [`W`](core_0_region_pms_constrain_4::W)."]
pub type CORE_0_REGION_PMS_CONSTRAIN_4 =
    crate::Reg<core_0_region_pms_constrain_4::CORE_0_REGION_PMS_CONSTRAIN_4_SPEC>;
#[doc = "Core0 region permission register 4."]
pub mod core_0_region_pms_constrain_4;
#[doc = "Core0 region permission register 5.\n\nRead-write, reset value `0`. Fields: [`R`](core_0_region_pms_constrain_5::R), [`W`](core_0_region_pms_constrain_5::W)."]
pub type CORE_0_REGION_PMS_CONSTRAIN_5 =
    crate::Reg<core_0_region_pms_constrain_5::CORE_0_REGION_PMS_CONSTRAIN_5_SPEC>;
#[doc = "Core0 region permission register 5."]
pub mod core_0_region_pms_constrain_5;
#[doc = "Core0 region permission register 6.\n\nRead-write, reset value `0`. Fields: [`R`](core_0_region_pms_constrain_6::R), [`W`](core_0_region_pms_constrain_6::W)."]
pub type CORE_0_REGION_PMS_CONSTRAIN_6 =
    crate::Reg<core_0_region_pms_constrain_6::CORE_0_REGION_PMS_CONSTRAIN_6_SPEC>;
#[doc = "Core0 region permission register 6."]
pub mod core_0_region_pms_constrain_6;
#[doc = "Core0 region permission register 7.\n\nRead-write, reset value `0`. Fields: [`R`](core_0_region_pms_constrain_7::R), [`W`](core_0_region_pms_constrain_7::W)."]
pub type CORE_0_REGION_PMS_CONSTRAIN_7 =
    crate::Reg<core_0_region_pms_constrain_7::CORE_0_REGION_PMS_CONSTRAIN_7_SPEC>;
#[doc = "Core0 region permission register 7."]
pub mod core_0_region_pms_constrain_7;
#[doc = "Core0 region permission register 8.\n\nRead-write, reset value `0`. Fields: [`R`](core_0_region_pms_constrain_8::R), [`W`](core_0_region_pms_constrain_8::W)."]
pub type CORE_0_REGION_PMS_CONSTRAIN_8 =
    crate::Reg<core_0_region_pms_constrain_8::CORE_0_REGION_PMS_CONSTRAIN_8_SPEC>;
#[doc = "Core0 region permission register 8."]
pub mod core_0_region_pms_constrain_8;
#[doc = "Core0 region permission register 9.\n\nRead-write, reset value `0`. Fields: [`R`](core_0_region_pms_constrain_9::R), [`W`](core_0_region_pms_constrain_9::W)."]
pub type CORE_0_REGION_PMS_CONSTRAIN_9 =
    crate::Reg<core_0_region_pms_constrain_9::CORE_0_REGION_PMS_CONSTRAIN_9_SPEC>;
#[doc = "Core0 region permission register 9."]
pub mod core_0_region_pms_constrain_9;
#[doc = "Core0 region permission register 10.\n\nRead-write, reset value `0`. Fields: [`R`](core_0_region_pms_constrain_10::R), [`W`](core_0_region_pms_constrain_10::W)."]
pub type CORE_0_REGION_PMS_CONSTRAIN_10 =
    crate::Reg<core_0_region_pms_constrain_10::CORE_0_REGION_PMS_CONSTRAIN_10_SPEC>;
#[doc = "Core0 region permission register 10."]
pub mod core_0_region_pms_constrain_10;
#[doc = "Core0 region permission register 11.\n\nRead-write, reset value `0`. Fields: [`R`](core_0_region_pms_constrain_11::R), [`W`](core_0_region_pms_constrain_11::W)."]
pub type CORE_0_REGION_PMS_CONSTRAIN_11 =
    crate::Reg<core_0_region_pms_constrain_11::CORE_0_REGION_PMS_CONSTRAIN_11_SPEC>;
#[doc = "Core0 region permission register 11."]
pub mod core_0_region_pms_constrain_11;
#[doc = "Core0 region permission register 12.\n\nRead-write, reset value `0`. Fields: [`R`](core_0_region_pms_constrain_12::R), [`W`](core_0_region_pms_constrain_12::W)."]
pub type CORE_0_REGION_PMS_CONSTRAIN_12 =
    crate::Reg<core_0_region_pms_constrain_12::CORE_0_REGION_PMS_CONSTRAIN_12_SPEC>;
#[doc = "Core0 region permission register 12."]
pub mod core_0_region_pms_constrain_12;
#[doc = "Core0 region permission register 13.\n\nRead-write, reset value `0`. Fields: [`R`](core_0_region_pms_constrain_13::R), [`W`](core_0_region_pms_constrain_13::W)."]
pub type CORE_0_REGION_PMS_CONSTRAIN_13 =
    crate::Reg<core_0_region_pms_constrain_13::CORE_0_REGION_PMS_CONSTRAIN_13_SPEC>;
#[doc = "Core0 region permission register 13."]
pub mod core_0_region_pms_constrain_13;
#[doc = "Core0 region permission register 14.\n\nRead-write, reset value `0`. Fields: [`R`](core_0_region_pms_constrain_14::R), [`W`](core_0_region_pms_constrain_14::W)."]
pub type CORE_0_REGION_PMS_CONSTRAIN_14 =
    crate::Reg<core_0_region_pms_constrain_14::CORE_0_REGION_PMS_CONSTRAIN_14_SPEC>;
#[doc = "Core0 region permission register 14."]
pub mod core_0_region_pms_constrain_14;
#[doc = "Core0 permission report register 0.\n\nRead-write, reset value `0`. Fields: [`R`](core_0_pif_pms_monitor_0::R), [`W`](core_0_pif_pms_monitor_0::W)."]
pub type CORE_0_PIF_PMS_MONITOR_0 =
    crate::Reg<core_0_pif_pms_monitor_0::CORE_0_PIF_PMS_MONITOR_0_SPEC>;
#[doc = "Core0 permission report register 0."]
pub mod core_0_pif_pms_monitor_0;
#[doc = "Core0 permission report register 1.\n\nRead-write, reset value `0x03`. Fields: [`R`](core_0_pif_pms_monitor_1::R), [`W`](core_0_pif_pms_monitor_1::W)."]
pub type CORE_0_PIF_PMS_MONITOR_1 =
    crate::Reg<core_0_pif_pms_monitor_1::CORE_0_PIF_PMS_MONITOR_1_SPEC>;
#[doc = "Core0 permission report register 1."]
pub mod core_0_pif_pms_monitor_1;
#[doc = "Core0 permission report register 2.\n\nRead-only, reset value `0`. Fields: [`R`](core_0_pif_pms_monitor_2::R)."]
pub type CORE_0_PIF_PMS_MONITOR_2 =
    crate::Reg<core_0_pif_pms_monitor_2::CORE_0_PIF_PMS_MONITOR_2_SPEC>;
#[doc = "Core0 permission report register 2."]
pub mod core_0_pif_pms_monitor_2;
#[doc = "Core0 permission report register 3.\n\nRead-only, reset value `0`. Fields: [`R`](core_0_pif_pms_monitor_3::R)."]
pub type CORE_0_PIF_PMS_MONITOR_3 =
    crate::Reg<core_0_pif_pms_monitor_3::CORE_0_PIF_PMS_MONITOR_3_SPEC>;
#[doc = "Core0 permission report register 3."]
pub mod core_0_pif_pms_monitor_3;
#[doc = "Core0 permission report register 4.\n\nRead-write, reset value `0x03`. Fields: [`R`](core_0_pif_pms_monitor_4::R), [`W`](core_0_pif_pms_monitor_4::W)."]
pub type CORE_0_PIF_PMS_MONITOR_4 =
    crate::Reg<core_0_pif_pms_monitor_4::CORE_0_PIF_PMS_MONITOR_4_SPEC>;
#[doc = "Core0 permission report register 4."]
pub mod core_0_pif_pms_monitor_4;
#[doc = "Core0 permission report register 5.\n\nRead-only, reset value `0`. Fields: [`R`](core_0_pif_pms_monitor_5::R)."]
pub type CORE_0_PIF_PMS_MONITOR_5 =
    crate::Reg<core_0_pif_pms_monitor_5::CORE_0_PIF_PMS_MONITOR_5_SPEC>;
#[doc = "Core0 permission report register 5."]
pub mod core_0_pif_pms_monitor_5;
#[doc = "Core0 permission report register 6.\n\nRead-only, reset value `0`. Fields: [`R`](core_0_pif_pms_monitor_6::R)."]
pub type CORE_0_PIF_PMS_MONITOR_6 =
    crate::Reg<core_0_pif_pms_monitor_6::CORE_0_PIF_PMS_MONITOR_6_SPEC>;
#[doc = "Core0 permission report register 6."]
pub mod core_0_pif_pms_monitor_6;
#[doc = "core0 vecbase override configuration register 0\n\nRead-write, reset value `0`. Fields: [`R`](core_0_vecbase_override_lock::R), [`W`](core_0_vecbase_override_lock::W)."]
pub type CORE_0_VECBASE_OVERRIDE_LOCK =
    crate::Reg<core_0_vecbase_override_lock::CORE_0_VECBASE_OVERRIDE_LOCK_SPEC>;
#[doc = "core0 vecbase override configuration register 0"]
pub mod core_0_vecbase_override_lock;
#[doc = "core0 vecbase override configuration register 0\n\nRead-write, reset value `0x01`. Fields: [`R`](core_0_vecbase_override_0::R), [`W`](core_0_vecbase_override_0::W)."]
pub type CORE_0_VECBASE_OVERRIDE_0 =
    crate::Reg<core_0_vecbase_override_0::CORE_0_VECBASE_OVERRIDE_0_SPEC>;
#[doc = "core0 vecbase override configuration register 0"]
pub mod core_0_vecbase_override_0;
#[doc = "core0 vecbase override configuration register 1\n\nRead-write, reset value `0`. Fields: [`R`](core_0_vecbase_override_1::R), [`W`](core_0_vecbase_override_1::W)."]
pub type CORE_0_VECBASE_OVERRIDE_1 =
    crate::Reg<core_0_vecbase_override_1::CORE_0_VECBASE_OVERRIDE_1_SPEC>;
#[doc = "core0 vecbase override configuration register 1"]
pub mod core_0_vecbase_override_1;
#[doc = "core0 vecbase override configuration register 1\n\nRead-write, reset value `0`. Fields: [`R`](core_0_vecbase_override_2::R), [`W`](core_0_vecbase_override_2::W)."]
pub type CORE_0_VECBASE_OVERRIDE_2 =
    crate::Reg<core_0_vecbase_override_2::CORE_0_VECBASE_OVERRIDE_2_SPEC>;
#[doc = "core0 vecbase override configuration register 1"]
pub mod core_0_vecbase_override_2;
#[doc = "core0 toomanyexception override configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](core_0_toomanyexceptions_m_override_0::R), [`W`](core_0_toomanyexceptions_m_override_0::W)."]
pub type CORE_0_TOOMANYEXCEPTIONS_M_OVERRIDE_0 =
    crate::Reg<core_0_toomanyexceptions_m_override_0::CORE_0_TOOMANYEXCEPTIONS_M_OVERRIDE_0_SPEC>;
#[doc = "core0 toomanyexception override configuration register 0."]
pub mod core_0_toomanyexceptions_m_override_0;
#[doc = "core0 toomanyexception override configuration register 1.\n\nRead-write, reset value `0x01`. Fields: [`R`](core_0_toomanyexceptions_m_override_1::R), [`W`](core_0_toomanyexceptions_m_override_1::W)."]
pub type CORE_0_TOOMANYEXCEPTIONS_M_OVERRIDE_1 =
    crate::Reg<core_0_toomanyexceptions_m_override_1::CORE_0_TOOMANYEXCEPTIONS_M_OVERRIDE_1_SPEC>;
#[doc = "core0 toomanyexception override configuration register 1."]
pub mod core_0_toomanyexceptions_m_override_1;
#[doc = "Core1 access peripherals permission configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](core_1_pif_pms_constrain_0::R), [`W`](core_1_pif_pms_constrain_0::W)."]
pub type CORE_1_PIF_PMS_CONSTRAIN_0 =
    crate::Reg<core_1_pif_pms_constrain_0::CORE_1_PIF_PMS_CONSTRAIN_0_SPEC>;
#[doc = "Core1 access peripherals permission configuration register 0."]
pub mod core_1_pif_pms_constrain_0;
#[doc = "Core1 access peripherals permission configuration register 1.\n\nRead-write, reset value `0xff33_cfff`. Fields: [`R`](core_1_pif_pms_constrain_1::R), [`W`](core_1_pif_pms_constrain_1::W)."]
pub type CORE_1_PIF_PMS_CONSTRAIN_1 =
    crate::Reg<core_1_pif_pms_constrain_1::CORE_1_PIF_PMS_CONSTRAIN_1_SPEC>;
#[doc = "Core1 access peripherals permission configuration register 1."]
pub mod core_1_pif_pms_constrain_1;
#[doc = "Core1 access peripherals permission configuration register 2.\n\nRead-write, reset value `0xffcf_fff3`. Fields: [`R`](core_1_pif_pms_constrain_2::R), [`W`](core_1_pif_pms_constrain_2::W)."]
pub type CORE_1_PIF_PMS_CONSTRAIN_2 =
    crate::Reg<core_1_pif_pms_constrain_2::CORE_1_PIF_PMS_CONSTRAIN_2_SPEC>;
#[doc = "Core1 access peripherals permission configuration register 2."]
pub mod core_1_pif_pms_constrain_2;
#[doc = "Core1 access peripherals permission configuration register 3.\n\nRead-write, reset value `0x3cc3_ffff`. Fields: [`R`](core_1_pif_pms_constrain_3::R), [`W`](core_1_pif_pms_constrain_3::W)."]
pub type CORE_1_PIF_PMS_CONSTRAIN_3 =
    crate::Reg<core_1_pif_pms_constrain_3::CORE_1_PIF_PMS_CONSTRAIN_3_SPEC>;
#[doc = "Core1 access peripherals permission configuration register 3."]
pub mod core_1_pif_pms_constrain_3;
#[doc = "Core1 access peripherals permission configuration register 4.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_1_pif_pms_constrain_4::R), [`W`](core_1_pif_pms_constrain_4::W)."]
pub type CORE_1_PIF_PMS_CONSTRAIN_4 =
    crate::Reg<core_1_pif_pms_constrain_4::CORE_1_PIF_PMS_CONSTRAIN_4_SPEC>;
#[doc = "Core1 access peripherals permission configuration register 4."]
pub mod core_1_pif_pms_constrain_4;
#[doc = "Core1 access peripherals permission configuration register 5.\n\nRead-write, reset value `0xff33_cfff`. Fields: [`R`](core_1_pif_pms_constrain_5::R), [`W`](core_1_pif_pms_constrain_5::W)."]
pub type CORE_1_PIF_PMS_CONSTRAIN_5 =
    crate::Reg<core_1_pif_pms_constrain_5::CORE_1_PIF_PMS_CONSTRAIN_5_SPEC>;
#[doc = "Core1 access peripherals permission configuration register 5."]
pub mod core_1_pif_pms_constrain_5;
#[doc = "Core1 access peripherals permission configuration register 6.\n\nRead-write, reset value `0xffcf_fff3`. Fields: [`R`](core_1_pif_pms_constrain_6::R), [`W`](core_1_pif_pms_constrain_6::W)."]
pub type CORE_1_PIF_PMS_CONSTRAIN_6 =
    crate::Reg<core_1_pif_pms_constrain_6::CORE_1_PIF_PMS_CONSTRAIN_6_SPEC>;
#[doc = "Core1 access peripherals permission configuration register 6."]
pub mod core_1_pif_pms_constrain_6;
#[doc = "Core1 access peripherals permission configuration register 7.\n\nRead-write, reset value `0x3cc3_ffff`. Fields: [`R`](core_1_pif_pms_constrain_7::R), [`W`](core_1_pif_pms_constrain_7::W)."]
pub type CORE_1_PIF_PMS_CONSTRAIN_7 =
    crate::Reg<core_1_pif_pms_constrain_7::CORE_1_PIF_PMS_CONSTRAIN_7_SPEC>;
#[doc = "Core1 access peripherals permission configuration register 7."]
pub mod core_1_pif_pms_constrain_7;
#[doc = "Core1 access peripherals permission configuration register 8.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](core_1_pif_pms_constrain_8::R), [`W`](core_1_pif_pms_constrain_8::W)."]
pub type CORE_1_PIF_PMS_CONSTRAIN_8 =
    crate::Reg<core_1_pif_pms_constrain_8::CORE_1_PIF_PMS_CONSTRAIN_8_SPEC>;
#[doc = "Core1 access peripherals permission configuration register 8."]
pub mod core_1_pif_pms_constrain_8;
#[doc = "Core1 access peripherals permission configuration register 9.\n\nRead-write, reset value `0x003f_ffff`. Fields: [`R`](core_1_pif_pms_constrain_9::R), [`W`](core_1_pif_pms_constrain_9::W)."]
pub type CORE_1_PIF_PMS_CONSTRAIN_9 =
    crate::Reg<core_1_pif_pms_constrain_9::CORE_1_PIF_PMS_CONSTRAIN_9_SPEC>;
#[doc = "Core1 access peripherals permission configuration register 9."]
pub mod core_1_pif_pms_constrain_9;
#[doc = "core1 access peripherals permission configuration register 10.\n\nRead-write, reset value `0x0fff`. Fields: [`R`](core_1_pif_pms_constrain_10::R), [`W`](core_1_pif_pms_constrain_10::W)."]
pub type CORE_1_PIF_PMS_CONSTRAIN_10 =
    crate::Reg<core_1_pif_pms_constrain_10::CORE_1_PIF_PMS_CONSTRAIN_10_SPEC>;
#[doc = "core1 access peripherals permission configuration register 10."]
pub mod core_1_pif_pms_constrain_10;
#[doc = "core1 access peripherals permission configuration register 11.\n\nRead-write, reset value `0x003f_ffff`. Fields: [`R`](core_1_pif_pms_constrain_11::R), [`W`](core_1_pif_pms_constrain_11::W)."]
pub type CORE_1_PIF_PMS_CONSTRAIN_11 =
    crate::Reg<core_1_pif_pms_constrain_11::CORE_1_PIF_PMS_CONSTRAIN_11_SPEC>;
#[doc = "core1 access peripherals permission configuration register 11."]
pub mod core_1_pif_pms_constrain_11;
#[doc = "core1 access peripherals permission configuration register 12.\n\nRead-write, reset value `0x0fff`. Fields: [`R`](core_1_pif_pms_constrain_12::R), [`W`](core_1_pif_pms_constrain_12::W)."]
pub type CORE_1_PIF_PMS_CONSTRAIN_12 =
    crate::Reg<core_1_pif_pms_constrain_12::CORE_1_PIF_PMS_CONSTRAIN_12_SPEC>;
#[doc = "core1 access peripherals permission configuration register 12."]
pub mod core_1_pif_pms_constrain_12;
#[doc = "core1 access peripherals permission configuration register 13.\n\nRead-write, reset value `0x003f_ffff`. Fields: [`R`](core_1_pif_pms_constrain_13::R), [`W`](core_1_pif_pms_constrain_13::W)."]
pub type CORE_1_PIF_PMS_CONSTRAIN_13 =
    crate::Reg<core_1_pif_pms_constrain_13::CORE_1_PIF_PMS_CONSTRAIN_13_SPEC>;
#[doc = "core1 access peripherals permission configuration register 13."]
pub mod core_1_pif_pms_constrain_13;
#[doc = "core1 access peripherals permission configuration register 14.\n\nRead-write, reset value `0x0fff`. Fields: [`R`](core_1_pif_pms_constrain_14::R), [`W`](core_1_pif_pms_constrain_14::W)."]
pub type CORE_1_PIF_PMS_CONSTRAIN_14 =
    crate::Reg<core_1_pif_pms_constrain_14::CORE_1_PIF_PMS_CONSTRAIN_14_SPEC>;
#[doc = "core1 access peripherals permission configuration register 14."]
pub mod core_1_pif_pms_constrain_14;
#[doc = "core1 region permission register 0.\n\nRead-write, reset value `0`. Fields: [`R`](core_1_region_pms_constrain_0::R), [`W`](core_1_region_pms_constrain_0::W)."]
pub type CORE_1_REGION_PMS_CONSTRAIN_0 =
    crate::Reg<core_1_region_pms_constrain_0::CORE_1_REGION_PMS_CONSTRAIN_0_SPEC>;
#[doc = "core1 region permission register 0."]
pub mod core_1_region_pms_constrain_0;
#[doc = "core1 region permission register 1.\n\nRead-write, reset value `0x003f_ffff`. Fields: [`R`](core_1_region_pms_constrain_1::R), [`W`](core_1_region_pms_constrain_1::W)."]
pub type CORE_1_REGION_PMS_CONSTRAIN_1 =
    crate::Reg<core_1_region_pms_constrain_1::CORE_1_REGION_PMS_CONSTRAIN_1_SPEC>;
#[doc = "core1 region permission register 1."]
pub mod core_1_region_pms_constrain_1;
#[doc = "core1 region permission register 2.\n\nRead-write, reset value `0x003f_ffff`. Fields: [`R`](core_1_region_pms_constrain_2::R), [`W`](core_1_region_pms_constrain_2::W)."]
pub type CORE_1_REGION_PMS_CONSTRAIN_2 =
    crate::Reg<core_1_region_pms_constrain_2::CORE_1_REGION_PMS_CONSTRAIN_2_SPEC>;
#[doc = "core1 region permission register 2."]
pub mod core_1_region_pms_constrain_2;
#[doc = "core1 region permission register 3.\n\nRead-write, reset value `0`. Fields: [`R`](core_1_region_pms_constrain_3::R), [`W`](core_1_region_pms_constrain_3::W)."]
pub type CORE_1_REGION_PMS_CONSTRAIN_3 =
    crate::Reg<core_1_region_pms_constrain_3::CORE_1_REGION_PMS_CONSTRAIN_3_SPEC>;
#[doc = "core1 region permission register 3."]
pub mod core_1_region_pms_constrain_3;
#[doc = "core1 region permission register 4.\n\nRead-write, reset value `0`. Fields: [`R`](core_1_region_pms_constrain_4::R), [`W`](core_1_region_pms_constrain_4::W)."]
pub type CORE_1_REGION_PMS_CONSTRAIN_4 =
    crate::Reg<core_1_region_pms_constrain_4::CORE_1_REGION_PMS_CONSTRAIN_4_SPEC>;
#[doc = "core1 region permission register 4."]
pub mod core_1_region_pms_constrain_4;
#[doc = "core1 region permission register 5.\n\nRead-write, reset value `0`. Fields: [`R`](core_1_region_pms_constrain_5::R), [`W`](core_1_region_pms_constrain_5::W)."]
pub type CORE_1_REGION_PMS_CONSTRAIN_5 =
    crate::Reg<core_1_region_pms_constrain_5::CORE_1_REGION_PMS_CONSTRAIN_5_SPEC>;
#[doc = "core1 region permission register 5."]
pub mod core_1_region_pms_constrain_5;
#[doc = "core1 region permission register 6.\n\nRead-write, reset value `0`. Fields: [`R`](core_1_region_pms_constrain_6::R), [`W`](core_1_region_pms_constrain_6::W)."]
pub type CORE_1_REGION_PMS_CONSTRAIN_6 =
    crate::Reg<core_1_region_pms_constrain_6::CORE_1_REGION_PMS_CONSTRAIN_6_SPEC>;
#[doc = "core1 region permission register 6."]
pub mod core_1_region_pms_constrain_6;
#[doc = "core1 region permission register 7.\n\nRead-write, reset value `0`. Fields: [`R`](core_1_region_pms_constrain_7::R), [`W`](core_1_region_pms_constrain_7::W)."]
pub type CORE_1_REGION_PMS_CONSTRAIN_7 =
    crate::Reg<core_1_region_pms_constrain_7::CORE_1_REGION_PMS_CONSTRAIN_7_SPEC>;
#[doc = "core1 region permission register 7."]
pub mod core_1_region_pms_constrain_7;
#[doc = "core1 region permission register 8.\n\nRead-write, reset value `0`. Fields: [`R`](core_1_region_pms_constrain_8::R), [`W`](core_1_region_pms_constrain_8::W)."]
pub type CORE_1_REGION_PMS_CONSTRAIN_8 =
    crate::Reg<core_1_region_pms_constrain_8::CORE_1_REGION_PMS_CONSTRAIN_8_SPEC>;
#[doc = "core1 region permission register 8."]
pub mod core_1_region_pms_constrain_8;
#[doc = "core1 region permission register 9.\n\nRead-write, reset value `0`. Fields: [`R`](core_1_region_pms_constrain_9::R), [`W`](core_1_region_pms_constrain_9::W)."]
pub type CORE_1_REGION_PMS_CONSTRAIN_9 =
    crate::Reg<core_1_region_pms_constrain_9::CORE_1_REGION_PMS_CONSTRAIN_9_SPEC>;
#[doc = "core1 region permission register 9."]
pub mod core_1_region_pms_constrain_9;
#[doc = "core1 region permission register 10.\n\nRead-write, reset value `0`. Fields: [`R`](core_1_region_pms_constrain_10::R), [`W`](core_1_region_pms_constrain_10::W)."]
pub type CORE_1_REGION_PMS_CONSTRAIN_10 =
    crate::Reg<core_1_region_pms_constrain_10::CORE_1_REGION_PMS_CONSTRAIN_10_SPEC>;
#[doc = "core1 region permission register 10."]
pub mod core_1_region_pms_constrain_10;
#[doc = "core1 region permission register 11.\n\nRead-write, reset value `0`. Fields: [`R`](core_1_region_pms_constrain_11::R), [`W`](core_1_region_pms_constrain_11::W)."]
pub type CORE_1_REGION_PMS_CONSTRAIN_11 =
    crate::Reg<core_1_region_pms_constrain_11::CORE_1_REGION_PMS_CONSTRAIN_11_SPEC>;
#[doc = "core1 region permission register 11."]
pub mod core_1_region_pms_constrain_11;
#[doc = "core1 region permission register 12.\n\nRead-write, reset value `0`. Fields: [`R`](core_1_region_pms_constrain_12::R), [`W`](core_1_region_pms_constrain_12::W)."]
pub type CORE_1_REGION_PMS_CONSTRAIN_12 =
    crate::Reg<core_1_region_pms_constrain_12::CORE_1_REGION_PMS_CONSTRAIN_12_SPEC>;
#[doc = "core1 region permission register 12."]
pub mod core_1_region_pms_constrain_12;
#[doc = "core1 region permission register 13.\n\nRead-write, reset value `0`. Fields: [`R`](core_1_region_pms_constrain_13::R), [`W`](core_1_region_pms_constrain_13::W)."]
pub type CORE_1_REGION_PMS_CONSTRAIN_13 =
    crate::Reg<core_1_region_pms_constrain_13::CORE_1_REGION_PMS_CONSTRAIN_13_SPEC>;
#[doc = "core1 region permission register 13."]
pub mod core_1_region_pms_constrain_13;
#[doc = "core1 region permission register 14.\n\nRead-write, reset value `0`. Fields: [`R`](core_1_region_pms_constrain_14::R), [`W`](core_1_region_pms_constrain_14::W)."]
pub type CORE_1_REGION_PMS_CONSTRAIN_14 =
    crate::Reg<core_1_region_pms_constrain_14::CORE_1_REGION_PMS_CONSTRAIN_14_SPEC>;
#[doc = "core1 region permission register 14."]
pub mod core_1_region_pms_constrain_14;
#[doc = "core1 permission report register 0.\n\nRead-write, reset value `0`. Fields: [`R`](core_1_pif_pms_monitor_0::R), [`W`](core_1_pif_pms_monitor_0::W)."]
pub type CORE_1_PIF_PMS_MONITOR_0 =
    crate::Reg<core_1_pif_pms_monitor_0::CORE_1_PIF_PMS_MONITOR_0_SPEC>;
#[doc = "core1 permission report register 0."]
pub mod core_1_pif_pms_monitor_0;
#[doc = "core1 permission report register 1.\n\nRead-write, reset value `0x03`. Fields: [`R`](core_1_pif_pms_monitor_1::R), [`W`](core_1_pif_pms_monitor_1::W)."]
pub type CORE_1_PIF_PMS_MONITOR_1 =
    crate::Reg<core_1_pif_pms_monitor_1::CORE_1_PIF_PMS_MONITOR_1_SPEC>;
#[doc = "core1 permission report register 1."]
pub mod core_1_pif_pms_monitor_1;
#[doc = "core1 permission report register 2.\n\nRead-only, reset value `0`. Fields: [`R`](core_1_pif_pms_monitor_2::R)."]
pub type CORE_1_PIF_PMS_MONITOR_2 =
    crate::Reg<core_1_pif_pms_monitor_2::CORE_1_PIF_PMS_MONITOR_2_SPEC>;
#[doc = "core1 permission report register 2."]
pub mod core_1_pif_pms_monitor_2;
#[doc = "core1 permission report register 3.\n\nRead-only, reset value `0`. Fields: [`R`](core_1_pif_pms_monitor_3::R)."]
pub type CORE_1_PIF_PMS_MONITOR_3 =
    crate::Reg<core_1_pif_pms_monitor_3::CORE_1_PIF_PMS_MONITOR_3_SPEC>;
#[doc = "core1 permission report register 3."]
pub mod core_1_pif_pms_monitor_3;
#[doc = "core1 permission report register 4.\n\nRead-write, reset value `0x03`. Fields: [`R`](core_1_pif_pms_monitor_4::R), [`W`](core_1_pif_pms_monitor_4::W)."]
pub type CORE_1_PIF_PMS_MONITOR_4 =
    crate::Reg<core_1_pif_pms_monitor_4::CORE_1_PIF_PMS_MONITOR_4_SPEC>;
#[doc = "core1 permission report register 4."]
pub mod core_1_pif_pms_monitor_4;
#[doc = "core1 permission report register 5.\n\nRead-only, reset value `0`. Fields: [`R`](core_1_pif_pms_monitor_5::R)."]
pub type CORE_1_PIF_PMS_MONITOR_5 =
    crate::Reg<core_1_pif_pms_monitor_5::CORE_1_PIF_PMS_MONITOR_5_SPEC>;
#[doc = "core1 permission report register 5."]
pub mod core_1_pif_pms_monitor_5;
#[doc = "core1 permission report register 6.\n\nRead-only, reset value `0`. Fields: [`R`](core_1_pif_pms_monitor_6::R)."]
pub type CORE_1_PIF_PMS_MONITOR_6 =
    crate::Reg<core_1_pif_pms_monitor_6::CORE_1_PIF_PMS_MONITOR_6_SPEC>;
#[doc = "core1 permission report register 6."]
pub mod core_1_pif_pms_monitor_6;
#[doc = "core1 vecbase override configuration register 0\n\nRead-write, reset value `0`. Fields: [`R`](core_1_vecbase_override_lock::R), [`W`](core_1_vecbase_override_lock::W)."]
pub type CORE_1_VECBASE_OVERRIDE_LOCK =
    crate::Reg<core_1_vecbase_override_lock::CORE_1_VECBASE_OVERRIDE_LOCK_SPEC>;
#[doc = "core1 vecbase override configuration register 0"]
pub mod core_1_vecbase_override_lock;
#[doc = "core1 vecbase override configuration register 0\n\nRead-write, reset value `0x01`. Fields: [`R`](core_1_vecbase_override_0::R), [`W`](core_1_vecbase_override_0::W)."]
pub type CORE_1_VECBASE_OVERRIDE_0 =
    crate::Reg<core_1_vecbase_override_0::CORE_1_VECBASE_OVERRIDE_0_SPEC>;
#[doc = "core1 vecbase override configuration register 0"]
pub mod core_1_vecbase_override_0;
#[doc = "core1 vecbase override configuration register 1\n\nRead-write, reset value `0`. Fields: [`R`](core_1_vecbase_override_1::R), [`W`](core_1_vecbase_override_1::W)."]
pub type CORE_1_VECBASE_OVERRIDE_1 =
    crate::Reg<core_1_vecbase_override_1::CORE_1_VECBASE_OVERRIDE_1_SPEC>;
#[doc = "core1 vecbase override configuration register 1"]
pub mod core_1_vecbase_override_1;
#[doc = "core1 vecbase override configuration register 1\n\nRead-write, reset value `0`. Fields: [`R`](core_1_vecbase_override_2::R), [`W`](core_1_vecbase_override_2::W)."]
pub type CORE_1_VECBASE_OVERRIDE_2 =
    crate::Reg<core_1_vecbase_override_2::CORE_1_VECBASE_OVERRIDE_2_SPEC>;
#[doc = "core1 vecbase override configuration register 1"]
pub mod core_1_vecbase_override_2;
#[doc = "core1 toomanyexception override configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](core_1_toomanyexceptions_m_override_0::R), [`W`](core_1_toomanyexceptions_m_override_0::W)."]
pub type CORE_1_TOOMANYEXCEPTIONS_M_OVERRIDE_0 =
    crate::Reg<core_1_toomanyexceptions_m_override_0::CORE_1_TOOMANYEXCEPTIONS_M_OVERRIDE_0_SPEC>;
#[doc = "core1 toomanyexception override configuration register 0."]
pub mod core_1_toomanyexceptions_m_override_0;
#[doc = "core1 toomanyexception override configuration register 1.\n\nRead-write, reset value `0x01`. Fields: [`R`](core_1_toomanyexceptions_m_override_1::R), [`W`](core_1_toomanyexceptions_m_override_1::W)."]
pub type CORE_1_TOOMANYEXCEPTIONS_M_OVERRIDE_1 =
    crate::Reg<core_1_toomanyexceptions_m_override_1::CORE_1_TOOMANYEXCEPTIONS_M_OVERRIDE_1_SPEC>;
#[doc = "core1 toomanyexception override configuration register 1."]
pub mod core_1_toomanyexceptions_m_override_1;
#[doc = "BackUp access peripherals permission configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](backup_bus_pms_constrain_0::R), [`W`](backup_bus_pms_constrain_0::W)."]
pub type BACKUP_BUS_PMS_CONSTRAIN_0 =
    crate::Reg<backup_bus_pms_constrain_0::BACKUP_BUS_PMS_CONSTRAIN_0_SPEC>;
#[doc = "BackUp access peripherals permission configuration register 0."]
pub mod backup_bus_pms_constrain_0;
#[doc = "BackUp access peripherals permission configuration register 1.\n\nRead-write, reset value `0xff33_cfff`. Fields: [`R`](backup_bus_pms_constrain_1::R), [`W`](backup_bus_pms_constrain_1::W)."]
pub type BACKUP_BUS_PMS_CONSTRAIN_1 =
    crate::Reg<backup_bus_pms_constrain_1::BACKUP_BUS_PMS_CONSTRAIN_1_SPEC>;
#[doc = "BackUp access peripherals permission configuration register 1."]
pub mod backup_bus_pms_constrain_1;
#[doc = "BackUp access peripherals permission configuration register 2.\n\nRead-write, reset value `0xffcf_fff3`. Fields: [`R`](backup_bus_pms_constrain_2::R), [`W`](backup_bus_pms_constrain_2::W)."]
pub type BACKUP_BUS_PMS_CONSTRAIN_2 =
    crate::Reg<backup_bus_pms_constrain_2::BACKUP_BUS_PMS_CONSTRAIN_2_SPEC>;
#[doc = "BackUp access peripherals permission configuration register 2."]
pub mod backup_bus_pms_constrain_2;
#[doc = "BackUp access peripherals permission configuration register 3.\n\nRead-write, reset value `0x3cc3_ffff`. Fields: [`R`](backup_bus_pms_constrain_3::R), [`W`](backup_bus_pms_constrain_3::W)."]
pub type BACKUP_BUS_PMS_CONSTRAIN_3 =
    crate::Reg<backup_bus_pms_constrain_3::BACKUP_BUS_PMS_CONSTRAIN_3_SPEC>;
#[doc = "BackUp access peripherals permission configuration register 3."]
pub mod backup_bus_pms_constrain_3;
#[doc = "BackUp access peripherals permission configuration register 4.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](backup_bus_pms_constrain_4::R), [`W`](backup_bus_pms_constrain_4::W)."]
pub type BACKUP_BUS_PMS_CONSTRAIN_4 =
    crate::Reg<backup_bus_pms_constrain_4::BACKUP_BUS_PMS_CONSTRAIN_4_SPEC>;
#[doc = "BackUp access peripherals permission configuration register 4."]
pub mod backup_bus_pms_constrain_4;
#[doc = "BackUp access peripherals permission configuration register 5.\n\nRead-write, reset value `0x07ff`. Fields: [`R`](backup_bus_pms_constrain_5::R), [`W`](backup_bus_pms_constrain_5::W)."]
pub type BACKUP_BUS_PMS_CONSTRAIN_5 =
    crate::Reg<backup_bus_pms_constrain_5::BACKUP_BUS_PMS_CONSTRAIN_5_SPEC>;
#[doc = "BackUp access peripherals permission configuration register 5."]
pub mod backup_bus_pms_constrain_5;
#[doc = "BackUp access peripherals permission configuration register 6.\n\nRead-write, reset value `0x3f`. Fields: [`R`](backup_bus_pms_constrain_6::R), [`W`](backup_bus_pms_constrain_6::W)."]
pub type BACKUP_BUS_PMS_CONSTRAIN_6 =
    crate::Reg<backup_bus_pms_constrain_6::BACKUP_BUS_PMS_CONSTRAIN_6_SPEC>;
#[doc = "BackUp access peripherals permission configuration register 6."]
pub mod backup_bus_pms_constrain_6;
#[doc = "BackUp permission report register 0.\n\nRead-write, reset value `0`. Fields: [`R`](backup_bus_pms_monitor_0::R), [`W`](backup_bus_pms_monitor_0::W)."]
pub type BACKUP_BUS_PMS_MONITOR_0 =
    crate::Reg<backup_bus_pms_monitor_0::BACKUP_BUS_PMS_MONITOR_0_SPEC>;
#[doc = "BackUp permission report register 0."]
pub mod backup_bus_pms_monitor_0;
#[doc = "BackUp permission report register 1.\n\nRead-write, reset value `0x03`. Fields: [`R`](backup_bus_pms_monitor_1::R), [`W`](backup_bus_pms_monitor_1::W)."]
pub type BACKUP_BUS_PMS_MONITOR_1 =
    crate::Reg<backup_bus_pms_monitor_1::BACKUP_BUS_PMS_MONITOR_1_SPEC>;
#[doc = "BackUp permission report register 1."]
pub mod backup_bus_pms_monitor_1;
#[doc = "BackUp permission report register 2.\n\nRead-only, reset value `0`. Fields: [`R`](backup_bus_pms_monitor_2::R)."]
pub type BACKUP_BUS_PMS_MONITOR_2 =
    crate::Reg<backup_bus_pms_monitor_2::BACKUP_BUS_PMS_MONITOR_2_SPEC>;
#[doc = "BackUp permission report register 2."]
pub mod backup_bus_pms_monitor_2;
#[doc = "BackUp permission report register 3.\n\nRead-only, reset value `0`. Fields: [`R`](backup_bus_pms_monitor_3::R)."]
pub type BACKUP_BUS_PMS_MONITOR_3 =
    crate::Reg<backup_bus_pms_monitor_3::BACKUP_BUS_PMS_MONITOR_3_SPEC>;
#[doc = "BackUp permission report register 3."]
pub mod backup_bus_pms_monitor_3;
#[doc = "EDMA boundary lock register.\n\nRead-write, reset value `0`. Fields: [`R`](edma_boundary_lock::R), [`W`](edma_boundary_lock::W)."]
pub type EDMA_BOUNDARY_LOCK = crate::Reg<edma_boundary_lock::EDMA_BOUNDARY_LOCK_SPEC>;
#[doc = "EDMA boundary lock register."]
pub mod edma_boundary_lock;
#[doc = "EDMA boundary 0 configuration\n\nRead-write, reset value `0`. Fields: [`R`](edma_boundary_0::R), [`W`](edma_boundary_0::W)."]
pub type EDMA_BOUNDARY_0 = crate::Reg<edma_boundary_0::EDMA_BOUNDARY_0_SPEC>;
#[doc = "EDMA boundary 0 configuration"]
pub mod edma_boundary_0;
#[doc = "EDMA boundary 1 configuration\n\nRead-write, reset value `0x2000`. Fields: [`R`](edma_boundary_1::R), [`W`](edma_boundary_1::W)."]
pub type EDMA_BOUNDARY_1 = crate::Reg<edma_boundary_1::EDMA_BOUNDARY_1_SPEC>;
#[doc = "EDMA boundary 1 configuration"]
pub mod edma_boundary_1;
#[doc = "EDMA boundary 2 configuration\n\nRead-write, reset value `0x2000`. Fields: [`R`](edma_boundary_2::R), [`W`](edma_boundary_2::W)."]
pub type EDMA_BOUNDARY_2 = crate::Reg<edma_boundary_2::EDMA_BOUNDARY_2_SPEC>;
#[doc = "EDMA boundary 2 configuration"]
pub mod edma_boundary_2;
#[doc = "EDMA-SPI2 permission lock register.\n\nRead-write, reset value `0`. Fields: [`R`](edma_pms_spi2_lock::R), [`W`](edma_pms_spi2_lock::W)."]
pub type EDMA_PMS_SPI2_LOCK = crate::Reg<edma_pms_spi2_lock::EDMA_PMS_SPI2_LOCK_SPEC>;
#[doc = "EDMA-SPI2 permission lock register."]
pub mod edma_pms_spi2_lock;
#[doc = "EDMA-SPI2 permission control register.\n\nRead-write, reset value `0x0f`. Fields: [`R`](edma_pms_spi2::R), [`W`](edma_pms_spi2::W)."]
pub type EDMA_PMS_SPI2 = crate::Reg<edma_pms_spi2::EDMA_PMS_SPI2_SPEC>;
#[doc = "EDMA-SPI2 permission control register."]
pub mod edma_pms_spi2;
#[doc = "EDMA-SPI3 permission lock register.\n\nRead-write, reset value `0`. Fields: [`R`](edma_pms_spi3_lock::R), [`W`](edma_pms_spi3_lock::W)."]
pub type EDMA_PMS_SPI3_LOCK = crate::Reg<edma_pms_spi3_lock::EDMA_PMS_SPI3_LOCK_SPEC>;
#[doc = "EDMA-SPI3 permission lock register."]
pub mod edma_pms_spi3_lock;
#[doc = "EDMA-SPI3 permission control register.\n\nRead-write, reset value `0x0f`. Fields: [`R`](edma_pms_spi3::R), [`W`](edma_pms_spi3::W)."]
pub type EDMA_PMS_SPI3 = crate::Reg<edma_pms_spi3::EDMA_PMS_SPI3_SPEC>;
#[doc = "EDMA-SPI3 permission control register."]
pub mod edma_pms_spi3;
#[doc = "EDMA-UHCI0 permission lock register.\n\nRead-write, reset value `0`. Fields: [`R`](edma_pms_uhci0_lock::R), [`W`](edma_pms_uhci0_lock::W)."]
pub type EDMA_PMS_UHCI0_LOCK = crate::Reg<edma_pms_uhci0_lock::EDMA_PMS_UHCI0_LOCK_SPEC>;
#[doc = "EDMA-UHCI0 permission lock register."]
pub mod edma_pms_uhci0_lock;
#[doc = "EDMA-UHCI0 permission control register.\n\nRead-write, reset value `0x0f`. Fields: [`R`](edma_pms_uhci0::R), [`W`](edma_pms_uhci0::W)."]
pub type EDMA_PMS_UHCI0 = crate::Reg<edma_pms_uhci0::EDMA_PMS_UHCI0_SPEC>;
#[doc = "EDMA-UHCI0 permission control register."]
pub mod edma_pms_uhci0;
#[doc = "EDMA-I2S0 permission lock register.\n\nRead-write, reset value `0`. Fields: [`R`](edma_pms_i2s0_lock::R), [`W`](edma_pms_i2s0_lock::W)."]
pub type EDMA_PMS_I2S0_LOCK = crate::Reg<edma_pms_i2s0_lock::EDMA_PMS_I2S0_LOCK_SPEC>;
#[doc = "EDMA-I2S0 permission lock register."]
pub mod edma_pms_i2s0_lock;
#[doc = "EDMA-I2S0 permission control register.\n\nRead-write, reset value `0x0f`. Fields: [`R`](edma_pms_i2s0::R), [`W`](edma_pms_i2s0::W)."]
pub type EDMA_PMS_I2S0 = crate::Reg<edma_pms_i2s0::EDMA_PMS_I2S0_SPEC>;
#[doc = "EDMA-I2S0 permission control register."]
pub mod edma_pms_i2s0;
#[doc = "EDMA-I2S1 permission lock register.\n\nRead-write, reset value `0`. Fields: [`R`](edma_pms_i2s1_lock::R), [`W`](edma_pms_i2s1_lock::W)."]
pub type EDMA_PMS_I2S1_LOCK = crate::Reg<edma_pms_i2s1_lock::EDMA_PMS_I2S1_LOCK_SPEC>;
#[doc = "EDMA-I2S1 permission lock register."]
pub mod edma_pms_i2s1_lock;
#[doc = "EDMA-I2S1 permission control register.\n\nRead-write, reset value `0x0f`. Fields: [`R`](edma_pms_i2s1::R), [`W`](edma_pms_i2s1::W)."]
pub type EDMA_PMS_I2S1 = crate::Reg<edma_pms_i2s1::EDMA_PMS_I2S1_SPEC>;
#[doc = "EDMA-I2S1 permission control register."]
pub mod edma_pms_i2s1;
#[doc = "EDMA-LCD/CAM permission lock register.\n\nRead-write, reset value `0`. Fields: [`R`](edma_pms_lcd_cam_lock::R), [`W`](edma_pms_lcd_cam_lock::W)."]
pub type EDMA_PMS_LCD_CAM_LOCK = crate::Reg<edma_pms_lcd_cam_lock::EDMA_PMS_LCD_CAM_LOCK_SPEC>;
#[doc = "EDMA-LCD/CAM permission lock register."]
pub mod edma_pms_lcd_cam_lock;
#[doc = "EDMA-LCD/CAM permission control register.\n\nRead-write, reset value `0x0f`. Fields: [`R`](edma_pms_lcd_cam::R), [`W`](edma_pms_lcd_cam::W)."]
pub type EDMA_PMS_LCD_CAM = crate::Reg<edma_pms_lcd_cam::EDMA_PMS_LCD_CAM_SPEC>;
#[doc = "EDMA-LCD/CAM permission control register."]
pub mod edma_pms_lcd_cam;
#[doc = "EDMA-AES permission lock register.\n\nRead-write, reset value `0`. Fields: [`R`](edma_pms_aes_lock::R), [`W`](edma_pms_aes_lock::W)."]
pub type EDMA_PMS_AES_LOCK = crate::Reg<edma_pms_aes_lock::EDMA_PMS_AES_LOCK_SPEC>;
#[doc = "EDMA-AES permission lock register."]
pub mod edma_pms_aes_lock;
#[doc = "EDMA-AES permission control register.\n\nRead-write, reset value `0x0f`. Fields: [`R`](edma_pms_aes::R), [`W`](edma_pms_aes::W)."]
pub type EDMA_PMS_AES = crate::Reg<edma_pms_aes::EDMA_PMS_AES_SPEC>;
#[doc = "EDMA-AES permission control register."]
pub mod edma_pms_aes;
#[doc = "EDMA-SHA permission lock register.\n\nRead-write, reset value `0`. Fields: [`R`](edma_pms_sha_lock::R), [`W`](edma_pms_sha_lock::W)."]
pub type EDMA_PMS_SHA_LOCK = crate::Reg<edma_pms_sha_lock::EDMA_PMS_SHA_LOCK_SPEC>;
#[doc = "EDMA-SHA permission lock register."]
pub mod edma_pms_sha_lock;
#[doc = "EDMA-SHA permission control register.\n\nRead-write, reset value `0x0f`. Fields: [`R`](edma_pms_sha::R), [`W`](edma_pms_sha::W)."]
pub type EDMA_PMS_SHA = crate::Reg<edma_pms_sha::EDMA_PMS_SHA_SPEC>;
#[doc = "EDMA-SHA permission control register."]
pub mod edma_pms_sha;
#[doc = "EDMA-ADC/DAC permission lock register.\n\nRead-write, reset value `0`. Fields: [`R`](edma_pms_adc_dac_lock::R), [`W`](edma_pms_adc_dac_lock::W)."]
pub type EDMA_PMS_ADC_DAC_LOCK = crate::Reg<edma_pms_adc_dac_lock::EDMA_PMS_ADC_DAC_LOCK_SPEC>;
#[doc = "EDMA-ADC/DAC permission lock register."]
pub mod edma_pms_adc_dac_lock;
#[doc = "EDMA-ADC/DAC permission control register.\n\nRead-write, reset value `0x0f`. Fields: [`R`](edma_pms_adc_dac::R), [`W`](edma_pms_adc_dac::W)."]
pub type EDMA_PMS_ADC_DAC = crate::Reg<edma_pms_adc_dac::EDMA_PMS_ADC_DAC_SPEC>;
#[doc = "EDMA-ADC/DAC permission control register."]
pub mod edma_pms_adc_dac;
#[doc = "EDMA-RMT permission lock register.\n\nRead-write, reset value `0`. Fields: [`R`](edma_pms_rmt_lock::R), [`W`](edma_pms_rmt_lock::W)."]
pub type EDMA_PMS_RMT_LOCK = crate::Reg<edma_pms_rmt_lock::EDMA_PMS_RMT_LOCK_SPEC>;
#[doc = "EDMA-RMT permission lock register."]
pub mod edma_pms_rmt_lock;
#[doc = "EDMA-RMT permission control register.\n\nRead-write, reset value `0x0f`. Fields: [`R`](edma_pms_rmt::R), [`W`](edma_pms_rmt::W)."]
pub type EDMA_PMS_RMT = crate::Reg<edma_pms_rmt::EDMA_PMS_RMT_SPEC>;
#[doc = "EDMA-RMT permission control register."]
pub mod edma_pms_rmt;
#[doc = "Sensitive module clock gate configuration register.\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Sensitive module clock gate configuration register."]
pub mod clock_gate;
#[doc = "RTC coprocessor permission register.\n\nRead-write, reset value `0`. Fields: [`R`](rtc_pms::R), [`W`](rtc_pms::W)."]
pub type RTC_PMS = crate::Reg<rtc_pms::RTC_PMS_SPEC>;
#[doc = "RTC coprocessor permission register."]
pub mod rtc_pms;
pub use crate::aes::{date, DATE};
