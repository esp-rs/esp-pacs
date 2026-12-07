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
    #[doc = "0x00 - SENSITIVE_ROM_TABLE_LOCK_REG"]
    #[inline(always)]
    pub const fn rom_table_lock(self) -> ROM_TABLE_LOCK {
        unsafe { <ROM_TABLE_LOCK>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - SENSITIVE_ROM_TABLE_REG"]
    #[inline(always)]
    pub const fn rom_table(self) -> ROM_TABLE {
        unsafe { <ROM_TABLE>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - SENSITIVE_PRIVILEGE_MODE_SEL_LOCK_REG"]
    #[inline(always)]
    pub const fn privilege_mode_sel_lock(self) -> PRIVILEGE_MODE_SEL_LOCK {
        unsafe { <PRIVILEGE_MODE_SEL_LOCK>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - SENSITIVE_PRIVILEGE_MODE_SEL_REG"]
    #[inline(always)]
    pub const fn privilege_mode_sel(self) -> PRIVILEGE_MODE_SEL {
        unsafe { <PRIVILEGE_MODE_SEL>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - SENSITIVE_APB_PERIPHERAL_ACCESS_0_REG"]
    #[inline(always)]
    pub const fn apb_peripheral_access_0(self) -> APB_PERIPHERAL_ACCESS_0 {
        unsafe { <APB_PERIPHERAL_ACCESS_0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - SENSITIVE_APB_PERIPHERAL_ACCESS_1_REG"]
    #[inline(always)]
    pub const fn apb_peripheral_access_1(self) -> APB_PERIPHERAL_ACCESS_1 {
        unsafe { <APB_PERIPHERAL_ACCESS_1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - SENSITIVE_INTERNAL_SRAM_USAGE_0_REG"]
    #[inline(always)]
    pub const fn internal_sram_usage_0(self) -> INTERNAL_SRAM_USAGE_0 {
        unsafe { <INTERNAL_SRAM_USAGE_0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - SENSITIVE_INTERNAL_SRAM_USAGE_1_REG"]
    #[inline(always)]
    pub const fn internal_sram_usage_1(self) -> INTERNAL_SRAM_USAGE_1 {
        unsafe { <INTERNAL_SRAM_USAGE_1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - SENSITIVE_INTERNAL_SRAM_USAGE_3_REG"]
    #[inline(always)]
    pub const fn internal_sram_usage_3(self) -> INTERNAL_SRAM_USAGE_3 {
        unsafe { <INTERNAL_SRAM_USAGE_3>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - SENSITIVE_INTERNAL_SRAM_USAGE_4_REG"]
    #[inline(always)]
    pub const fn internal_sram_usage_4(self) -> INTERNAL_SRAM_USAGE_4 {
        unsafe { <INTERNAL_SRAM_USAGE_4>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - SENSITIVE_CACHE_TAG_ACCESS_0_REG"]
    #[inline(always)]
    pub const fn cache_tag_access_0(self) -> CACHE_TAG_ACCESS_0 {
        unsafe { <CACHE_TAG_ACCESS_0>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - SENSITIVE_CACHE_TAG_ACCESS_1_REG"]
    #[inline(always)]
    pub const fn cache_tag_access_1(self) -> CACHE_TAG_ACCESS_1 {
        unsafe { <CACHE_TAG_ACCESS_1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - SENSITIVE_CACHE_MMU_ACCESS_0_REG"]
    #[inline(always)]
    pub const fn cache_mmu_access_0(self) -> CACHE_MMU_ACCESS_0 {
        unsafe { <CACHE_MMU_ACCESS_0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - SENSITIVE_CACHE_MMU_ACCESS_1_REG"]
    #[inline(always)]
    pub const fn cache_mmu_access_1(self) -> CACHE_MMU_ACCESS_1 {
        unsafe { <CACHE_MMU_ACCESS_1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38..0x80 - Cluster DMA_APBPERI%s, containing DMA_APBPERI*_PMS_CONSTRAIN_0, DMA_APBPERI*_PMS_CONSTRAIN_1"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of cluster in the array. `n == 0` corresponds to `DMA_APBPERI_SPI2` cluster.</div>"]
    #[inline(always)]
    pub const fn dma_apbperi(self, n: usize) -> DMA_APBPERI {
        #[allow(clippy::no_effect)]
        [(); 9][n];
        unsafe { <DMA_APBPERI>::from_ptr(self.ptr.wrapping_add(56 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x38..0x80 - Cluster DMA_APBPERI%s, containing DMA_APBPERI*_PMS_CONSTRAIN_0, DMA_APBPERI*_PMS_CONSTRAIN_1"]
    #[inline(always)]
    pub fn dma_apbperi_iter(self) -> crate::ArrayIter<DMA_APBPERI> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(56), 8, 9) }
    }
    #[doc = "0x80 - SENSITIVE_DMA_APBPERI_PMS_MONITOR_0_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_pms_monitor_0(self) -> DMA_APBPERI_PMS_MONITOR_0 {
        unsafe { <DMA_APBPERI_PMS_MONITOR_0>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - SENSITIVE_DMA_APBPERI_PMS_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_pms_monitor_1(self) -> DMA_APBPERI_PMS_MONITOR_1 {
        unsafe { <DMA_APBPERI_PMS_MONITOR_1>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - SENSITIVE_DMA_APBPERI_PMS_MONITOR_2_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_pms_monitor_2(self) -> DMA_APBPERI_PMS_MONITOR_2 {
        unsafe { <DMA_APBPERI_PMS_MONITOR_2>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - SENSITIVE_DMA_APBPERI_PMS_MONITOR_3_REG"]
    #[inline(always)]
    pub const fn dma_apbperi_pms_monitor_3(self) -> DMA_APBPERI_PMS_MONITOR_3 {
        unsafe { <DMA_APBPERI_PMS_MONITOR_3>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_0(
        self,
    ) -> CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0 {
        unsafe {
            <CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0>::from_ptr(
                self.ptr.wrapping_add(144).cast(),
            )
        }
    }
    #[doc = "0x94 - SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_1(
        self,
    ) -> CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1 {
        unsafe {
            <CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1>::from_ptr(
                self.ptr.wrapping_add(148).cast(),
            )
        }
    }
    #[doc = "0x98 - SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_2_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_2(
        self,
    ) -> CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_2 {
        unsafe {
            <CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_2>::from_ptr(
                self.ptr.wrapping_add(152).cast(),
            )
        }
    }
    #[doc = "0x9c - SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_3_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_3(
        self,
    ) -> CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_3 {
        unsafe {
            <CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_3>::from_ptr(
                self.ptr.wrapping_add(156).cast(),
            )
        }
    }
    #[doc = "0xa0 - SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_4(
        self,
    ) -> CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4 {
        unsafe {
            <CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4>::from_ptr(
                self.ptr.wrapping_add(160).cast(),
            )
        }
    }
    #[doc = "0xa4 - SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_dma_split_line_constrain_5(
        self,
    ) -> CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5 {
        unsafe {
            <CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5>::from_ptr(
                self.ptr.wrapping_add(164).cast(),
            )
        }
    }
    #[doc = "0xa8 - SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_pms_constrain_0(self) -> CORE_X_IRAM0_PMS_CONSTRAIN_0 {
        unsafe { <CORE_X_IRAM0_PMS_CONSTRAIN_0>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_pms_constrain_1(self) -> CORE_X_IRAM0_PMS_CONSTRAIN_1 {
        unsafe { <CORE_X_IRAM0_PMS_CONSTRAIN_1>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_2_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_pms_constrain_2(self) -> CORE_X_IRAM0_PMS_CONSTRAIN_2 {
        unsafe { <CORE_X_IRAM0_PMS_CONSTRAIN_2>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_0_REG"]
    #[inline(always)]
    pub const fn core_0_iram0_pms_monitor_0(self) -> CORE_0_IRAM0_PMS_MONITOR_0 {
        unsafe { <CORE_0_IRAM0_PMS_MONITOR_0>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn core_0_iram0_pms_monitor_1(self) -> CORE_0_IRAM0_PMS_MONITOR_1 {
        unsafe { <CORE_0_IRAM0_PMS_MONITOR_1>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_2_REG"]
    #[inline(always)]
    pub const fn core_0_iram0_pms_monitor_2(self) -> CORE_0_IRAM0_PMS_MONITOR_2 {
        unsafe { <CORE_0_IRAM0_PMS_MONITOR_2>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - SENSITIVE_CORE_X_DRAM0_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn core_x_dram0_pms_constrain_0(self) -> CORE_X_DRAM0_PMS_CONSTRAIN_0 {
        unsafe { <CORE_X_DRAM0_PMS_CONSTRAIN_0>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - SENSITIVE_CORE_X_DRAM0_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn core_x_dram0_pms_constrain_1(self) -> CORE_X_DRAM0_PMS_CONSTRAIN_1 {
        unsafe { <CORE_X_DRAM0_PMS_CONSTRAIN_1>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_0_REG"]
    #[inline(always)]
    pub const fn core_0_dram0_pms_monitor_0(self) -> CORE_0_DRAM0_PMS_MONITOR_0 {
        unsafe { <CORE_0_DRAM0_PMS_MONITOR_0>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn core_0_dram0_pms_monitor_1(self) -> CORE_0_DRAM0_PMS_MONITOR_1 {
        unsafe { <CORE_0_DRAM0_PMS_MONITOR_1>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_2_REG"]
    #[inline(always)]
    pub const fn core_0_dram0_pms_monitor_2(self) -> CORE_0_DRAM0_PMS_MONITOR_2 {
        unsafe { <CORE_0_DRAM0_PMS_MONITOR_2>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_3_REG"]
    #[inline(always)]
    pub const fn core_0_dram0_pms_monitor_3(self) -> CORE_0_DRAM0_PMS_MONITOR_3 {
        unsafe { <CORE_0_DRAM0_PMS_MONITOR_3>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_0(self) -> CORE_0_PIF_PMS_CONSTRAIN_0 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_0>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_1(self) -> CORE_0_PIF_PMS_CONSTRAIN_1 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_1>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_2_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_2(self) -> CORE_0_PIF_PMS_CONSTRAIN_2 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_2>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_3_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_3(self) -> CORE_0_PIF_PMS_CONSTRAIN_3 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_3>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_4_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_4(self) -> CORE_0_PIF_PMS_CONSTRAIN_4 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_4>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_5_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_5(self) -> CORE_0_PIF_PMS_CONSTRAIN_5 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_5>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_6_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_6(self) -> CORE_0_PIF_PMS_CONSTRAIN_6 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_6>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_7_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_7(self) -> CORE_0_PIF_PMS_CONSTRAIN_7 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_7>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_8_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_8(self) -> CORE_0_PIF_PMS_CONSTRAIN_8 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_8>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_9_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_9(self) -> CORE_0_PIF_PMS_CONSTRAIN_9 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_9>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_10_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_constrain_10(self) -> CORE_0_PIF_PMS_CONSTRAIN_10 {
        unsafe { <CORE_0_PIF_PMS_CONSTRAIN_10>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - SENSITIVE_REGION_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_0(self) -> REGION_PMS_CONSTRAIN_0 {
        unsafe { <REGION_PMS_CONSTRAIN_0>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - SENSITIVE_REGION_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_1(self) -> REGION_PMS_CONSTRAIN_1 {
        unsafe { <REGION_PMS_CONSTRAIN_1>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - SENSITIVE_REGION_PMS_CONSTRAIN_2_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_2(self) -> REGION_PMS_CONSTRAIN_2 {
        unsafe { <REGION_PMS_CONSTRAIN_2>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - SENSITIVE_REGION_PMS_CONSTRAIN_3_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_3(self) -> REGION_PMS_CONSTRAIN_3 {
        unsafe { <REGION_PMS_CONSTRAIN_3>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - SENSITIVE_REGION_PMS_CONSTRAIN_4_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_4(self) -> REGION_PMS_CONSTRAIN_4 {
        unsafe { <REGION_PMS_CONSTRAIN_4>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - SENSITIVE_REGION_PMS_CONSTRAIN_5_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_5(self) -> REGION_PMS_CONSTRAIN_5 {
        unsafe { <REGION_PMS_CONSTRAIN_5>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - SENSITIVE_REGION_PMS_CONSTRAIN_6_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_6(self) -> REGION_PMS_CONSTRAIN_6 {
        unsafe { <REGION_PMS_CONSTRAIN_6>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - SENSITIVE_REGION_PMS_CONSTRAIN_7_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_7(self) -> REGION_PMS_CONSTRAIN_7 {
        unsafe { <REGION_PMS_CONSTRAIN_7>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - SENSITIVE_REGION_PMS_CONSTRAIN_8_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_8(self) -> REGION_PMS_CONSTRAIN_8 {
        unsafe { <REGION_PMS_CONSTRAIN_8>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - SENSITIVE_REGION_PMS_CONSTRAIN_9_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_9(self) -> REGION_PMS_CONSTRAIN_9 {
        unsafe { <REGION_PMS_CONSTRAIN_9>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - SENSITIVE_REGION_PMS_CONSTRAIN_10_REG"]
    #[inline(always)]
    pub const fn region_pms_constrain_10(self) -> REGION_PMS_CONSTRAIN_10 {
        unsafe { <REGION_PMS_CONSTRAIN_10>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - SENSITIVE_CORE_0_PIF_PMS_MONITOR_0_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_0(self) -> CORE_0_PIF_PMS_MONITOR_0 {
        unsafe { <CORE_0_PIF_PMS_MONITOR_0>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - SENSITIVE_CORE_0_PIF_PMS_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_1(self) -> CORE_0_PIF_PMS_MONITOR_1 {
        unsafe { <CORE_0_PIF_PMS_MONITOR_1>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - SENSITIVE_CORE_0_PIF_PMS_MONITOR_2_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_2(self) -> CORE_0_PIF_PMS_MONITOR_2 {
        unsafe { <CORE_0_PIF_PMS_MONITOR_2>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - SENSITIVE_CORE_0_PIF_PMS_MONITOR_3_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_3(self) -> CORE_0_PIF_PMS_MONITOR_3 {
        unsafe { <CORE_0_PIF_PMS_MONITOR_3>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - SENSITIVE_CORE_0_PIF_PMS_MONITOR_4_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_4(self) -> CORE_0_PIF_PMS_MONITOR_4 {
        unsafe { <CORE_0_PIF_PMS_MONITOR_4>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - SENSITIVE_CORE_0_PIF_PMS_MONITOR_5_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_5(self) -> CORE_0_PIF_PMS_MONITOR_5 {
        unsafe { <CORE_0_PIF_PMS_MONITOR_5>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - SENSITIVE_CORE_0_PIF_PMS_MONITOR_6_REG"]
    #[inline(always)]
    pub const fn core_0_pif_pms_monitor_6(self) -> CORE_0_PIF_PMS_MONITOR_6 {
        unsafe { <CORE_0_PIF_PMS_MONITOR_6>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_0(self) -> BACKUP_BUS_PMS_CONSTRAIN_0 {
        unsafe { <BACKUP_BUS_PMS_CONSTRAIN_0>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_1(self) -> BACKUP_BUS_PMS_CONSTRAIN_1 {
        unsafe { <BACKUP_BUS_PMS_CONSTRAIN_1>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_2_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_2(self) -> BACKUP_BUS_PMS_CONSTRAIN_2 {
        unsafe { <BACKUP_BUS_PMS_CONSTRAIN_2>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_3_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_3(self) -> BACKUP_BUS_PMS_CONSTRAIN_3 {
        unsafe { <BACKUP_BUS_PMS_CONSTRAIN_3>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_4_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_constrain_4(self) -> BACKUP_BUS_PMS_CONSTRAIN_4 {
        unsafe { <BACKUP_BUS_PMS_CONSTRAIN_4>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - SENSITIVE_BACKUP_BUS_PMS_MONITOR_0_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_monitor_0(self) -> BACKUP_BUS_PMS_MONITOR_0 {
        unsafe { <BACKUP_BUS_PMS_MONITOR_0>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - SENSITIVE_BACKUP_BUS_PMS_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_monitor_1(self) -> BACKUP_BUS_PMS_MONITOR_1 {
        unsafe { <BACKUP_BUS_PMS_MONITOR_1>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - SENSITIVE_BACKUP_BUS_PMS_MONITOR_2_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_monitor_2(self) -> BACKUP_BUS_PMS_MONITOR_2 {
        unsafe { <BACKUP_BUS_PMS_MONITOR_2>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - SENSITIVE_BACKUP_BUS_PMS_MONITOR_3_REG"]
    #[inline(always)]
    pub const fn backup_bus_pms_monitor_3(self) -> BACKUP_BUS_PMS_MONITOR_3 {
        unsafe { <BACKUP_BUS_PMS_MONITOR_3>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - SENSITIVE_CLOCK_GATE_REG"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0xffc - SENSITIVE_DATE_REG"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(4092).cast()) }
    }
}
#[doc = "SENSITIVE_ROM_TABLE_LOCK_REG\n\nRead-write, reset value `0`. Fields: [`R`](rom_table_lock::R), [`W`](rom_table_lock::W)."]
pub type ROM_TABLE_LOCK = crate::Reg<rom_table_lock::ROM_TABLE_LOCK_SPEC>;
#[doc = "SENSITIVE_ROM_TABLE_LOCK_REG"]
pub mod rom_table_lock;
#[doc = "SENSITIVE_ROM_TABLE_REG\n\nRead-write, reset value `0`. Fields: [`R`](rom_table::R), [`W`](rom_table::W)."]
pub type ROM_TABLE = crate::Reg<rom_table::ROM_TABLE_SPEC>;
#[doc = "SENSITIVE_ROM_TABLE_REG"]
pub mod rom_table;
#[doc = "SENSITIVE_PRIVILEGE_MODE_SEL_LOCK_REG\n\nRead-write, reset value `0`. Fields: [`R`](privilege_mode_sel_lock::R), [`W`](privilege_mode_sel_lock::W)."]
pub type PRIVILEGE_MODE_SEL_LOCK =
    crate::Reg<privilege_mode_sel_lock::PRIVILEGE_MODE_SEL_LOCK_SPEC>;
#[doc = "SENSITIVE_PRIVILEGE_MODE_SEL_LOCK_REG"]
pub mod privilege_mode_sel_lock;
#[doc = "SENSITIVE_PRIVILEGE_MODE_SEL_REG\n\nRead-write, reset value `0`. Fields: [`R`](privilege_mode_sel::R), [`W`](privilege_mode_sel::W)."]
pub type PRIVILEGE_MODE_SEL = crate::Reg<privilege_mode_sel::PRIVILEGE_MODE_SEL_SPEC>;
#[doc = "SENSITIVE_PRIVILEGE_MODE_SEL_REG"]
pub mod privilege_mode_sel;
#[doc = "SENSITIVE_APB_PERIPHERAL_ACCESS_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](apb_peripheral_access_0::R), [`W`](apb_peripheral_access_0::W)."]
pub type APB_PERIPHERAL_ACCESS_0 =
    crate::Reg<apb_peripheral_access_0::APB_PERIPHERAL_ACCESS_0_SPEC>;
#[doc = "SENSITIVE_APB_PERIPHERAL_ACCESS_0_REG"]
pub mod apb_peripheral_access_0;
#[doc = "SENSITIVE_APB_PERIPHERAL_ACCESS_1_REG\n\nRead-write, reset value `0x01`. Fields: [`R`](apb_peripheral_access_1::R), [`W`](apb_peripheral_access_1::W)."]
pub type APB_PERIPHERAL_ACCESS_1 =
    crate::Reg<apb_peripheral_access_1::APB_PERIPHERAL_ACCESS_1_SPEC>;
#[doc = "SENSITIVE_APB_PERIPHERAL_ACCESS_1_REG"]
pub mod apb_peripheral_access_1;
#[doc = "SENSITIVE_INTERNAL_SRAM_USAGE_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](internal_sram_usage_0::R), [`W`](internal_sram_usage_0::W)."]
pub type INTERNAL_SRAM_USAGE_0 = crate::Reg<internal_sram_usage_0::INTERNAL_SRAM_USAGE_0_SPEC>;
#[doc = "SENSITIVE_INTERNAL_SRAM_USAGE_0_REG"]
pub mod internal_sram_usage_0;
#[doc = "SENSITIVE_INTERNAL_SRAM_USAGE_1_REG\n\nRead-write, reset value `0x0f`. Fields: [`R`](internal_sram_usage_1::R), [`W`](internal_sram_usage_1::W)."]
pub type INTERNAL_SRAM_USAGE_1 = crate::Reg<internal_sram_usage_1::INTERNAL_SRAM_USAGE_1_SPEC>;
#[doc = "SENSITIVE_INTERNAL_SRAM_USAGE_1_REG"]
pub mod internal_sram_usage_1;
#[doc = "SENSITIVE_INTERNAL_SRAM_USAGE_3_REG\n\nRead-write, reset value `0`. Fields: [`R`](internal_sram_usage_3::R), [`W`](internal_sram_usage_3::W)."]
pub type INTERNAL_SRAM_USAGE_3 = crate::Reg<internal_sram_usage_3::INTERNAL_SRAM_USAGE_3_SPEC>;
#[doc = "SENSITIVE_INTERNAL_SRAM_USAGE_3_REG"]
pub mod internal_sram_usage_3;
#[doc = "SENSITIVE_INTERNAL_SRAM_USAGE_4_REG\n\nRead-write, reset value `0`. Fields: [`R`](internal_sram_usage_4::R), [`W`](internal_sram_usage_4::W)."]
pub type INTERNAL_SRAM_USAGE_4 = crate::Reg<internal_sram_usage_4::INTERNAL_SRAM_USAGE_4_SPEC>;
#[doc = "SENSITIVE_INTERNAL_SRAM_USAGE_4_REG"]
pub mod internal_sram_usage_4;
#[doc = "SENSITIVE_CACHE_TAG_ACCESS_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](cache_tag_access_0::R), [`W`](cache_tag_access_0::W)."]
pub type CACHE_TAG_ACCESS_0 = crate::Reg<cache_tag_access_0::CACHE_TAG_ACCESS_0_SPEC>;
#[doc = "SENSITIVE_CACHE_TAG_ACCESS_0_REG"]
pub mod cache_tag_access_0;
#[doc = "SENSITIVE_CACHE_TAG_ACCESS_1_REG\n\nRead-write, reset value `0x0f`. Fields: [`R`](cache_tag_access_1::R), [`W`](cache_tag_access_1::W)."]
pub type CACHE_TAG_ACCESS_1 = crate::Reg<cache_tag_access_1::CACHE_TAG_ACCESS_1_SPEC>;
#[doc = "SENSITIVE_CACHE_TAG_ACCESS_1_REG"]
pub mod cache_tag_access_1;
#[doc = "SENSITIVE_CACHE_MMU_ACCESS_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](cache_mmu_access_0::R), [`W`](cache_mmu_access_0::W)."]
pub type CACHE_MMU_ACCESS_0 = crate::Reg<cache_mmu_access_0::CACHE_MMU_ACCESS_0_SPEC>;
#[doc = "SENSITIVE_CACHE_MMU_ACCESS_0_REG"]
pub mod cache_mmu_access_0;
#[doc = "SENSITIVE_CACHE_MMU_ACCESS_1_REG\n\nRead-write, reset value `0x03`. Fields: [`R`](cache_mmu_access_1::R), [`W`](cache_mmu_access_1::W)."]
pub type CACHE_MMU_ACCESS_1 = crate::Reg<cache_mmu_access_1::CACHE_MMU_ACCESS_1_SPEC>;
#[doc = "SENSITIVE_CACHE_MMU_ACCESS_1_REG"]
pub mod cache_mmu_access_1;
#[doc = "Cluster DMA_APBPERI%s, containing DMA_APBPERI*_PMS_CONSTRAIN_0, DMA_APBPERI*_PMS_CONSTRAIN_1"]
pub use self::dma_apbperi::DMA_APBPERI;
#[doc = r"Cluster"]
#[doc = "Cluster DMA_APBPERI%s, containing DMA_APBPERI*_PMS_CONSTRAIN_0, DMA_APBPERI*_PMS_CONSTRAIN_1"]
pub mod dma_apbperi;
#[doc = "SENSITIVE_DMA_APBPERI_PMS_MONITOR_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](dma_apbperi_pms_monitor_0::R), [`W`](dma_apbperi_pms_monitor_0::W)."]
pub type DMA_APBPERI_PMS_MONITOR_0 =
    crate::Reg<dma_apbperi_pms_monitor_0::DMA_APBPERI_PMS_MONITOR_0_SPEC>;
#[doc = "SENSITIVE_DMA_APBPERI_PMS_MONITOR_0_REG"]
pub mod dma_apbperi_pms_monitor_0;
#[doc = "SENSITIVE_DMA_APBPERI_PMS_MONITOR_1_REG\n\nRead-write, reset value `0x03`. Fields: [`R`](dma_apbperi_pms_monitor_1::R), [`W`](dma_apbperi_pms_monitor_1::W)."]
pub type DMA_APBPERI_PMS_MONITOR_1 =
    crate::Reg<dma_apbperi_pms_monitor_1::DMA_APBPERI_PMS_MONITOR_1_SPEC>;
#[doc = "SENSITIVE_DMA_APBPERI_PMS_MONITOR_1_REG"]
pub mod dma_apbperi_pms_monitor_1;
#[doc = "SENSITIVE_DMA_APBPERI_PMS_MONITOR_2_REG\n\nRead-only, reset value `0`. Fields: [`R`](dma_apbperi_pms_monitor_2::R)."]
pub type DMA_APBPERI_PMS_MONITOR_2 =
    crate::Reg<dma_apbperi_pms_monitor_2::DMA_APBPERI_PMS_MONITOR_2_SPEC>;
#[doc = "SENSITIVE_DMA_APBPERI_PMS_MONITOR_2_REG"]
pub mod dma_apbperi_pms_monitor_2;
#[doc = "SENSITIVE_DMA_APBPERI_PMS_MONITOR_3_REG\n\nRead-only, reset value `0`. Fields: [`R`](dma_apbperi_pms_monitor_3::R)."]
pub type DMA_APBPERI_PMS_MONITOR_3 =
    crate::Reg<dma_apbperi_pms_monitor_3::DMA_APBPERI_PMS_MONITOR_3_SPEC>;
#[doc = "SENSITIVE_DMA_APBPERI_PMS_MONITOR_3_REG"]
pub mod dma_apbperi_pms_monitor_3;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_dma_split_line_constrain_0::R), [`W`](core_x_iram0_dram0_dma_split_line_constrain_0::W)."]
pub type CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0 = crate :: Reg < core_x_iram0_dram0_dma_split_line_constrain_0 :: CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0_SPEC > ;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0_REG"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_0;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1_REG\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_dma_split_line_constrain_1::R), [`W`](core_x_iram0_dram0_dma_split_line_constrain_1::W)."]
pub type CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1 = crate :: Reg < core_x_iram0_dram0_dma_split_line_constrain_1 :: CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1_SPEC > ;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1_REG"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_1;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_2_REG\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_dma_split_line_constrain_2::R), [`W`](core_x_iram0_dram0_dma_split_line_constrain_2::W)."]
pub type CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_2 = crate :: Reg < core_x_iram0_dram0_dma_split_line_constrain_2 :: CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_2_SPEC > ;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_2_REG"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_2;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_3_REG\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_dma_split_line_constrain_3::R), [`W`](core_x_iram0_dram0_dma_split_line_constrain_3::W)."]
pub type CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_3 = crate :: Reg < core_x_iram0_dram0_dma_split_line_constrain_3 :: CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_3_SPEC > ;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_3_REG"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_3;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4_REG\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_dma_split_line_constrain_4::R), [`W`](core_x_iram0_dram0_dma_split_line_constrain_4::W)."]
pub type CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4 = crate :: Reg < core_x_iram0_dram0_dma_split_line_constrain_4 :: CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4_SPEC > ;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4_REG"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_4;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_REG\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_dma_split_line_constrain_5::R), [`W`](core_x_iram0_dram0_dma_split_line_constrain_5::W)."]
pub type CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5 = crate :: Reg < core_x_iram0_dram0_dma_split_line_constrain_5 :: CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_SPEC > ;
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_REG"]
pub mod core_x_iram0_dram0_dma_split_line_constrain_5;
#[doc = "SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_pms_constrain_0::R), [`W`](core_x_iram0_pms_constrain_0::W)."]
pub type CORE_X_IRAM0_PMS_CONSTRAIN_0 =
    crate::Reg<core_x_iram0_pms_constrain_0::CORE_X_IRAM0_PMS_CONSTRAIN_0_SPEC>;
#[doc = "SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_0_REG"]
pub mod core_x_iram0_pms_constrain_0;
#[doc = "SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_1_REG\n\nRead-write, reset value `0x001c_7fff`. Fields: [`R`](core_x_iram0_pms_constrain_1::R), [`W`](core_x_iram0_pms_constrain_1::W)."]
pub type CORE_X_IRAM0_PMS_CONSTRAIN_1 =
    crate::Reg<core_x_iram0_pms_constrain_1::CORE_X_IRAM0_PMS_CONSTRAIN_1_SPEC>;
#[doc = "SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_1_REG"]
pub mod core_x_iram0_pms_constrain_1;
#[doc = "SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_2_REG\n\nRead-write, reset value `0x001c_7fff`. Fields: [`R`](core_x_iram0_pms_constrain_2::R), [`W`](core_x_iram0_pms_constrain_2::W)."]
pub type CORE_X_IRAM0_PMS_CONSTRAIN_2 =
    crate::Reg<core_x_iram0_pms_constrain_2::CORE_X_IRAM0_PMS_CONSTRAIN_2_SPEC>;
#[doc = "SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_2_REG"]
pub mod core_x_iram0_pms_constrain_2;
#[doc = "SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](core_0_iram0_pms_monitor_0::R), [`W`](core_0_iram0_pms_monitor_0::W)."]
pub type CORE_0_IRAM0_PMS_MONITOR_0 =
    crate::Reg<core_0_iram0_pms_monitor_0::CORE_0_IRAM0_PMS_MONITOR_0_SPEC>;
#[doc = "SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_0_REG"]
pub mod core_0_iram0_pms_monitor_0;
#[doc = "SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_1_REG\n\nRead-write, reset value `0x03`. Fields: [`R`](core_0_iram0_pms_monitor_1::R), [`W`](core_0_iram0_pms_monitor_1::W)."]
pub type CORE_0_IRAM0_PMS_MONITOR_1 =
    crate::Reg<core_0_iram0_pms_monitor_1::CORE_0_IRAM0_PMS_MONITOR_1_SPEC>;
#[doc = "SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_1_REG"]
pub mod core_0_iram0_pms_monitor_1;
#[doc = "SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_2_REG\n\nRead-only, reset value `0`. Fields: [`R`](core_0_iram0_pms_monitor_2::R)."]
pub type CORE_0_IRAM0_PMS_MONITOR_2 =
    crate::Reg<core_0_iram0_pms_monitor_2::CORE_0_IRAM0_PMS_MONITOR_2_SPEC>;
#[doc = "SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_2_REG"]
pub mod core_0_iram0_pms_monitor_2;
#[doc = "SENSITIVE_CORE_X_DRAM0_PMS_CONSTRAIN_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](core_x_dram0_pms_constrain_0::R), [`W`](core_x_dram0_pms_constrain_0::W)."]
pub type CORE_X_DRAM0_PMS_CONSTRAIN_0 =
    crate::Reg<core_x_dram0_pms_constrain_0::CORE_X_DRAM0_PMS_CONSTRAIN_0_SPEC>;
#[doc = "SENSITIVE_CORE_X_DRAM0_PMS_CONSTRAIN_0_REG"]
pub mod core_x_dram0_pms_constrain_0;
#[doc = "SENSITIVE_CORE_X_DRAM0_PMS_CONSTRAIN_1_REG\n\nRead-write, reset value `0x0f0f_f0ff`. Fields: [`R`](core_x_dram0_pms_constrain_1::R), [`W`](core_x_dram0_pms_constrain_1::W)."]
pub type CORE_X_DRAM0_PMS_CONSTRAIN_1 =
    crate::Reg<core_x_dram0_pms_constrain_1::CORE_X_DRAM0_PMS_CONSTRAIN_1_SPEC>;
#[doc = "SENSITIVE_CORE_X_DRAM0_PMS_CONSTRAIN_1_REG"]
pub mod core_x_dram0_pms_constrain_1;
#[doc = "SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](core_0_dram0_pms_monitor_0::R), [`W`](core_0_dram0_pms_monitor_0::W)."]
pub type CORE_0_DRAM0_PMS_MONITOR_0 =
    crate::Reg<core_0_dram0_pms_monitor_0::CORE_0_DRAM0_PMS_MONITOR_0_SPEC>;
#[doc = "SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_0_REG"]
pub mod core_0_dram0_pms_monitor_0;
#[doc = "SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_1_REG\n\nRead-write, reset value `0x03`. Fields: [`R`](core_0_dram0_pms_monitor_1::R), [`W`](core_0_dram0_pms_monitor_1::W)."]
pub type CORE_0_DRAM0_PMS_MONITOR_1 =
    crate::Reg<core_0_dram0_pms_monitor_1::CORE_0_DRAM0_PMS_MONITOR_1_SPEC>;
#[doc = "SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_1_REG"]
pub mod core_0_dram0_pms_monitor_1;
#[doc = "SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_2_REG\n\nRead-only, reset value `0`. Fields: [`R`](core_0_dram0_pms_monitor_2::R)."]
pub type CORE_0_DRAM0_PMS_MONITOR_2 =
    crate::Reg<core_0_dram0_pms_monitor_2::CORE_0_DRAM0_PMS_MONITOR_2_SPEC>;
#[doc = "SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_2_REG"]
pub mod core_0_dram0_pms_monitor_2;
#[doc = "SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_3_REG\n\nRead-only, reset value `0`. Fields: [`R`](core_0_dram0_pms_monitor_3::R)."]
pub type CORE_0_DRAM0_PMS_MONITOR_3 =
    crate::Reg<core_0_dram0_pms_monitor_3::CORE_0_DRAM0_PMS_MONITOR_3_SPEC>;
#[doc = "SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_3_REG"]
pub mod core_0_dram0_pms_monitor_3;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](core_0_pif_pms_constrain_0::R), [`W`](core_0_pif_pms_constrain_0::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_0 =
    crate::Reg<core_0_pif_pms_constrain_0::CORE_0_PIF_PMS_CONSTRAIN_0_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_0_REG"]
pub mod core_0_pif_pms_constrain_0;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_1_REG\n\nRead-write, reset value `0xcf0f_ffff`. Fields: [`R`](core_0_pif_pms_constrain_1::R), [`W`](core_0_pif_pms_constrain_1::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_1 =
    crate::Reg<core_0_pif_pms_constrain_1::CORE_0_PIF_PMS_CONSTRAIN_1_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_1_REG"]
pub mod core_0_pif_pms_constrain_1;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_2_REG\n\nRead-write, reset value `0xfcc3_0cf3`. Fields: [`R`](core_0_pif_pms_constrain_2::R), [`W`](core_0_pif_pms_constrain_2::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_2 =
    crate::Reg<core_0_pif_pms_constrain_2::CORE_0_PIF_PMS_CONSTRAIN_2_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_2_REG"]
pub mod core_0_pif_pms_constrain_2;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_3_REG\n\nRead-write, reset value `0x3cc0_cc33`. Fields: [`R`](core_0_pif_pms_constrain_3::R), [`W`](core_0_pif_pms_constrain_3::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_3 =
    crate::Reg<core_0_pif_pms_constrain_3::CORE_0_PIF_PMS_CONSTRAIN_3_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_3_REG"]
pub mod core_0_pif_pms_constrain_3;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_4_REG\n\nRead-write, reset value `0xffff_f3fc`. Fields: [`R`](core_0_pif_pms_constrain_4::R), [`W`](core_0_pif_pms_constrain_4::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_4 =
    crate::Reg<core_0_pif_pms_constrain_4::CORE_0_PIF_PMS_CONSTRAIN_4_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_4_REG"]
pub mod core_0_pif_pms_constrain_4;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_5_REG\n\nRead-write, reset value `0xcf0f_ffff`. Fields: [`R`](core_0_pif_pms_constrain_5::R), [`W`](core_0_pif_pms_constrain_5::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_5 =
    crate::Reg<core_0_pif_pms_constrain_5::CORE_0_PIF_PMS_CONSTRAIN_5_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_5_REG"]
pub mod core_0_pif_pms_constrain_5;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_6_REG\n\nRead-write, reset value `0xfcc3_0cf3`. Fields: [`R`](core_0_pif_pms_constrain_6::R), [`W`](core_0_pif_pms_constrain_6::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_6 =
    crate::Reg<core_0_pif_pms_constrain_6::CORE_0_PIF_PMS_CONSTRAIN_6_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_6_REG"]
pub mod core_0_pif_pms_constrain_6;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_7_REG\n\nRead-write, reset value `0x3cc0_cc33`. Fields: [`R`](core_0_pif_pms_constrain_7::R), [`W`](core_0_pif_pms_constrain_7::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_7 =
    crate::Reg<core_0_pif_pms_constrain_7::CORE_0_PIF_PMS_CONSTRAIN_7_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_7_REG"]
pub mod core_0_pif_pms_constrain_7;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_8_REG\n\nRead-write, reset value `0xffff_f3fc`. Fields: [`R`](core_0_pif_pms_constrain_8::R), [`W`](core_0_pif_pms_constrain_8::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_8 =
    crate::Reg<core_0_pif_pms_constrain_8::CORE_0_PIF_PMS_CONSTRAIN_8_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_8_REG"]
pub mod core_0_pif_pms_constrain_8;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_9_REG\n\nRead-write, reset value `0x003f_ffff`. Fields: [`R`](core_0_pif_pms_constrain_9::R), [`W`](core_0_pif_pms_constrain_9::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_9 =
    crate::Reg<core_0_pif_pms_constrain_9::CORE_0_PIF_PMS_CONSTRAIN_9_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_9_REG"]
pub mod core_0_pif_pms_constrain_9;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_10_REG\n\nRead-write, reset value `0x0fff`. Fields: [`R`](core_0_pif_pms_constrain_10::R), [`W`](core_0_pif_pms_constrain_10::W)."]
pub type CORE_0_PIF_PMS_CONSTRAIN_10 =
    crate::Reg<core_0_pif_pms_constrain_10::CORE_0_PIF_PMS_CONSTRAIN_10_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_10_REG"]
pub mod core_0_pif_pms_constrain_10;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](region_pms_constrain_0::R), [`W`](region_pms_constrain_0::W)."]
pub type REGION_PMS_CONSTRAIN_0 = crate::Reg<region_pms_constrain_0::REGION_PMS_CONSTRAIN_0_SPEC>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_0_REG"]
pub mod region_pms_constrain_0;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_1_REG\n\nRead-write, reset value `0x3fff`. Fields: [`R`](region_pms_constrain_1::R), [`W`](region_pms_constrain_1::W)."]
pub type REGION_PMS_CONSTRAIN_1 = crate::Reg<region_pms_constrain_1::REGION_PMS_CONSTRAIN_1_SPEC>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_1_REG"]
pub mod region_pms_constrain_1;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_2_REG\n\nRead-write, reset value `0x3fff`. Fields: [`R`](region_pms_constrain_2::R), [`W`](region_pms_constrain_2::W)."]
pub type REGION_PMS_CONSTRAIN_2 = crate::Reg<region_pms_constrain_2::REGION_PMS_CONSTRAIN_2_SPEC>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_2_REG"]
pub mod region_pms_constrain_2;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_3_REG\n\nRead-write, reset value `0`. Fields: [`R`](region_pms_constrain_3::R), [`W`](region_pms_constrain_3::W)."]
pub type REGION_PMS_CONSTRAIN_3 = crate::Reg<region_pms_constrain_3::REGION_PMS_CONSTRAIN_3_SPEC>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_3_REG"]
pub mod region_pms_constrain_3;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_4_REG\n\nRead-write, reset value `0`. Fields: [`R`](region_pms_constrain_4::R), [`W`](region_pms_constrain_4::W)."]
pub type REGION_PMS_CONSTRAIN_4 = crate::Reg<region_pms_constrain_4::REGION_PMS_CONSTRAIN_4_SPEC>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_4_REG"]
pub mod region_pms_constrain_4;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_5_REG\n\nRead-write, reset value `0`. Fields: [`R`](region_pms_constrain_5::R), [`W`](region_pms_constrain_5::W)."]
pub type REGION_PMS_CONSTRAIN_5 = crate::Reg<region_pms_constrain_5::REGION_PMS_CONSTRAIN_5_SPEC>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_5_REG"]
pub mod region_pms_constrain_5;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_6_REG\n\nRead-write, reset value `0`. Fields: [`R`](region_pms_constrain_6::R), [`W`](region_pms_constrain_6::W)."]
pub type REGION_PMS_CONSTRAIN_6 = crate::Reg<region_pms_constrain_6::REGION_PMS_CONSTRAIN_6_SPEC>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_6_REG"]
pub mod region_pms_constrain_6;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_7_REG\n\nRead-write, reset value `0`. Fields: [`R`](region_pms_constrain_7::R), [`W`](region_pms_constrain_7::W)."]
pub type REGION_PMS_CONSTRAIN_7 = crate::Reg<region_pms_constrain_7::REGION_PMS_CONSTRAIN_7_SPEC>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_7_REG"]
pub mod region_pms_constrain_7;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_8_REG\n\nRead-write, reset value `0`. Fields: [`R`](region_pms_constrain_8::R), [`W`](region_pms_constrain_8::W)."]
pub type REGION_PMS_CONSTRAIN_8 = crate::Reg<region_pms_constrain_8::REGION_PMS_CONSTRAIN_8_SPEC>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_8_REG"]
pub mod region_pms_constrain_8;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_9_REG\n\nRead-write, reset value `0`. Fields: [`R`](region_pms_constrain_9::R), [`W`](region_pms_constrain_9::W)."]
pub type REGION_PMS_CONSTRAIN_9 = crate::Reg<region_pms_constrain_9::REGION_PMS_CONSTRAIN_9_SPEC>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_9_REG"]
pub mod region_pms_constrain_9;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_10_REG\n\nRead-write, reset value `0`. Fields: [`R`](region_pms_constrain_10::R), [`W`](region_pms_constrain_10::W)."]
pub type REGION_PMS_CONSTRAIN_10 =
    crate::Reg<region_pms_constrain_10::REGION_PMS_CONSTRAIN_10_SPEC>;
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_10_REG"]
pub mod region_pms_constrain_10;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](core_0_pif_pms_monitor_0::R), [`W`](core_0_pif_pms_monitor_0::W)."]
pub type CORE_0_PIF_PMS_MONITOR_0 =
    crate::Reg<core_0_pif_pms_monitor_0::CORE_0_PIF_PMS_MONITOR_0_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_0_REG"]
pub mod core_0_pif_pms_monitor_0;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_1_REG\n\nRead-write, reset value `0x03`. Fields: [`R`](core_0_pif_pms_monitor_1::R), [`W`](core_0_pif_pms_monitor_1::W)."]
pub type CORE_0_PIF_PMS_MONITOR_1 =
    crate::Reg<core_0_pif_pms_monitor_1::CORE_0_PIF_PMS_MONITOR_1_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_1_REG"]
pub mod core_0_pif_pms_monitor_1;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_2_REG\n\nRead-only, reset value `0`. Fields: [`R`](core_0_pif_pms_monitor_2::R)."]
pub type CORE_0_PIF_PMS_MONITOR_2 =
    crate::Reg<core_0_pif_pms_monitor_2::CORE_0_PIF_PMS_MONITOR_2_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_2_REG"]
pub mod core_0_pif_pms_monitor_2;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_3_REG\n\nRead-only, reset value `0`. Fields: [`R`](core_0_pif_pms_monitor_3::R)."]
pub type CORE_0_PIF_PMS_MONITOR_3 =
    crate::Reg<core_0_pif_pms_monitor_3::CORE_0_PIF_PMS_MONITOR_3_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_3_REG"]
pub mod core_0_pif_pms_monitor_3;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_4_REG\n\nRead-write, reset value `0x03`. Fields: [`R`](core_0_pif_pms_monitor_4::R), [`W`](core_0_pif_pms_monitor_4::W)."]
pub type CORE_0_PIF_PMS_MONITOR_4 =
    crate::Reg<core_0_pif_pms_monitor_4::CORE_0_PIF_PMS_MONITOR_4_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_4_REG"]
pub mod core_0_pif_pms_monitor_4;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_5_REG\n\nRead-only, reset value `0`. Fields: [`R`](core_0_pif_pms_monitor_5::R)."]
pub type CORE_0_PIF_PMS_MONITOR_5 =
    crate::Reg<core_0_pif_pms_monitor_5::CORE_0_PIF_PMS_MONITOR_5_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_5_REG"]
pub mod core_0_pif_pms_monitor_5;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_6_REG\n\nRead-only, reset value `0`. Fields: [`R`](core_0_pif_pms_monitor_6::R)."]
pub type CORE_0_PIF_PMS_MONITOR_6 =
    crate::Reg<core_0_pif_pms_monitor_6::CORE_0_PIF_PMS_MONITOR_6_SPEC>;
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_6_REG"]
pub mod core_0_pif_pms_monitor_6;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](backup_bus_pms_constrain_0::R), [`W`](backup_bus_pms_constrain_0::W)."]
pub type BACKUP_BUS_PMS_CONSTRAIN_0 =
    crate::Reg<backup_bus_pms_constrain_0::BACKUP_BUS_PMS_CONSTRAIN_0_SPEC>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_0_REG"]
pub mod backup_bus_pms_constrain_0;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_1_REG\n\nRead-write, reset value `0xcf0f_ffff`. Fields: [`R`](backup_bus_pms_constrain_1::R), [`W`](backup_bus_pms_constrain_1::W)."]
pub type BACKUP_BUS_PMS_CONSTRAIN_1 =
    crate::Reg<backup_bus_pms_constrain_1::BACKUP_BUS_PMS_CONSTRAIN_1_SPEC>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_1_REG"]
pub mod backup_bus_pms_constrain_1;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_2_REG\n\nRead-write, reset value `0xfcc3_0cf3`. Fields: [`R`](backup_bus_pms_constrain_2::R), [`W`](backup_bus_pms_constrain_2::W)."]
pub type BACKUP_BUS_PMS_CONSTRAIN_2 =
    crate::Reg<backup_bus_pms_constrain_2::BACKUP_BUS_PMS_CONSTRAIN_2_SPEC>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_2_REG"]
pub mod backup_bus_pms_constrain_2;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_3_REG\n\nRead-write, reset value `0x3cc0_cc33`. Fields: [`R`](backup_bus_pms_constrain_3::R), [`W`](backup_bus_pms_constrain_3::W)."]
pub type BACKUP_BUS_PMS_CONSTRAIN_3 =
    crate::Reg<backup_bus_pms_constrain_3::BACKUP_BUS_PMS_CONSTRAIN_3_SPEC>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_3_REG"]
pub mod backup_bus_pms_constrain_3;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_4_REG\n\nRead-write, reset value `0xf3fc`. Fields: [`R`](backup_bus_pms_constrain_4::R), [`W`](backup_bus_pms_constrain_4::W)."]
pub type BACKUP_BUS_PMS_CONSTRAIN_4 =
    crate::Reg<backup_bus_pms_constrain_4::BACKUP_BUS_PMS_CONSTRAIN_4_SPEC>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_4_REG"]
pub mod backup_bus_pms_constrain_4;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_MONITOR_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](backup_bus_pms_monitor_0::R), [`W`](backup_bus_pms_monitor_0::W)."]
pub type BACKUP_BUS_PMS_MONITOR_0 =
    crate::Reg<backup_bus_pms_monitor_0::BACKUP_BUS_PMS_MONITOR_0_SPEC>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_MONITOR_0_REG"]
pub mod backup_bus_pms_monitor_0;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_MONITOR_1_REG\n\nRead-write, reset value `0x03`. Fields: [`R`](backup_bus_pms_monitor_1::R), [`W`](backup_bus_pms_monitor_1::W)."]
pub type BACKUP_BUS_PMS_MONITOR_1 =
    crate::Reg<backup_bus_pms_monitor_1::BACKUP_BUS_PMS_MONITOR_1_SPEC>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_MONITOR_1_REG"]
pub mod backup_bus_pms_monitor_1;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_MONITOR_2_REG\n\nRead-only, reset value `0`. Fields: [`R`](backup_bus_pms_monitor_2::R)."]
pub type BACKUP_BUS_PMS_MONITOR_2 =
    crate::Reg<backup_bus_pms_monitor_2::BACKUP_BUS_PMS_MONITOR_2_SPEC>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_MONITOR_2_REG"]
pub mod backup_bus_pms_monitor_2;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_MONITOR_3_REG\n\nRead-only, reset value `0`. Fields: [`R`](backup_bus_pms_monitor_3::R)."]
pub type BACKUP_BUS_PMS_MONITOR_3 =
    crate::Reg<backup_bus_pms_monitor_3::BACKUP_BUS_PMS_MONITOR_3_SPEC>;
#[doc = "SENSITIVE_BACKUP_BUS_PMS_MONITOR_3_REG"]
pub mod backup_bus_pms_monitor_3;
#[doc = "SENSITIVE_CLOCK_GATE_REG\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "SENSITIVE_CLOCK_GATE_REG"]
pub mod clock_gate;
pub use crate::aes::{date, DATE};
