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
    #[doc = "0x00 - trace0 read/write control register"]
    #[inline(always)]
    pub const fn trace0_ctrl(self) -> TRACE0_CTRL {
        unsafe { <TRACE0_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - trace1 read/write control register"]
    #[inline(always)]
    pub const fn trace1_ctrl(self) -> TRACE1_CTRL {
        unsafe { <TRACE1_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - cpu_bus_mon read/write control register"]
    #[inline(always)]
    pub const fn cpu_bus_mon_ctrl(self) -> CPU_BUS_MON_CTRL {
        unsafe { <CPU_BUS_MON_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - psram_mon read/write control register"]
    #[inline(always)]
    pub const fn psram_mon_ctrl(self) -> PSRAM_MON_CTRL {
        unsafe { <PSRAM_MON_CTRL>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - tcm_mon read/write control register"]
    #[inline(always)]
    pub const fn tcm_mon_ctrl(self) -> TCM_MON_CTRL {
        unsafe { <TCM_MON_CTRL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - cache read/write control register"]
    #[inline(always)]
    pub const fn cache_ctrl(self) -> CACHE_CTRL {
        unsafe { <CACHE_CTRL>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - hp_usbotg_core read/write control register"]
    #[inline(always)]
    pub const fn hp_usbotg_core_ctrl(self) -> HP_USBOTG_CORE_CTRL {
        unsafe { <HP_USBOTG_CORE_CTRL>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - hp_regdma read/write control register"]
    #[inline(always)]
    pub const fn hp_regdma_ctrl(self) -> HP_REGDMA_CTRL {
        unsafe { <HP_REGDMA_CTRL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - hp_sdmmc read/write control register"]
    #[inline(always)]
    pub const fn hp_sdmmc_ctrl(self) -> HP_SDMMC_CTRL {
        unsafe { <HP_SDMMC_CTRL>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - hp_ahb_pdma read/write control register"]
    #[inline(always)]
    pub const fn hp_ahb_pdma_ctrl(self) -> HP_AHB_PDMA_CTRL {
        unsafe { <HP_AHB_PDMA_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - hp_jpeg read/write control register"]
    #[inline(always)]
    pub const fn hp_jpeg_ctrl(self) -> HP_JPEG_CTRL {
        unsafe { <HP_JPEG_CTRL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - hp_ppa read/write control register"]
    #[inline(always)]
    pub const fn hp_ppa_ctrl(self) -> HP_PPA_CTRL {
        unsafe { <HP_PPA_CTRL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - hp_dma2d read/write control register"]
    #[inline(always)]
    pub const fn hp_dma2d_ctrl(self) -> HP_DMA2D_CTRL {
        unsafe { <HP_DMA2D_CTRL>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - hp_axi_pdma read/write control register"]
    #[inline(always)]
    pub const fn hp_axi_pdma_ctrl(self) -> HP_AXI_PDMA_CTRL {
        unsafe { <HP_AXI_PDMA_CTRL>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - hp_gmac read/write control register"]
    #[inline(always)]
    pub const fn hp_gmac_ctrl(self) -> HP_GMAC_CTRL {
        unsafe { <HP_GMAC_CTRL>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - hp_pvt0 read/write control register"]
    #[inline(always)]
    pub const fn hp_pvt0_ctrl(self) -> HP_PVT0_CTRL {
        unsafe { <HP_PVT0_CTRL>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - hp_rmt read/write control register"]
    #[inline(always)]
    pub const fn hp_rmt_ctrl(self) -> HP_RMT_CTRL {
        unsafe { <HP_RMT_CTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - hp_bitscrambler read/write control register"]
    #[inline(always)]
    pub const fn hp_bitscrambler_ctrl(self) -> HP_BITSCRAMBLER_CTRL {
        unsafe { <HP_BITSCRAMBLER_CTRL>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - hp_asrc read/write control register"]
    #[inline(always)]
    pub const fn hp_asrc_ctrl(self) -> HP_ASRC_CTRL {
        unsafe { <HP_ASRC_CTRL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - cnnt_sys_reg read/write control register"]
    #[inline(always)]
    pub const fn cnnt_sys_reg_ctrl(self) -> CNNT_SYS_REG_CTRL {
        unsafe { <CNNT_SYS_REG_CTRL>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - hp_flash read/write control register"]
    #[inline(always)]
    pub const fn hp_flash_ctrl(self) -> HP_FLASH_CTRL {
        unsafe { <HP_FLASH_CTRL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - hp_psram read/write control register"]
    #[inline(always)]
    pub const fn hp_psram_ctrl(self) -> HP_PSRAM_CTRL {
        unsafe { <HP_PSRAM_CTRL>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - tee read/write control register"]
    #[inline(always)]
    pub const fn tee_ctrl(self) -> TEE_CTRL {
        unsafe { <TEE_CTRL>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - hp_apm read/write control register"]
    #[inline(always)]
    pub const fn hp_apm_ctrl(self) -> HP_APM_CTRL {
        unsafe { <HP_APM_CTRL>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - hp_mem_apm read/write control register"]
    #[inline(always)]
    pub const fn hp_mem_apm_ctrl(self) -> HP_MEM_APM_CTRL {
        unsafe { <HP_MEM_APM_CTRL>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - cpu_apm read/write control register"]
    #[inline(always)]
    pub const fn cpu_apm_ctrl(self) -> CPU_APM_CTRL {
        unsafe { <CPU_APM_CTRL>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - hp_peri0_pms read/write control register"]
    #[inline(always)]
    pub const fn hp_peri0_pms_ctrl(self) -> HP_PERI0_PMS_CTRL {
        unsafe { <HP_PERI0_PMS_CTRL>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - hp_key_manager read/write control register"]
    #[inline(always)]
    pub const fn hp_key_manager_ctrl(self) -> HP_KEY_MANAGER_CTRL {
        unsafe { <HP_KEY_MANAGER_CTRL>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - hp_crypto read/write control register"]
    #[inline(always)]
    pub const fn hp_crypto_ctrl(self) -> HP_CRYPTO_CTRL {
        unsafe { <HP_CRYPTO_CTRL>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - hp_axi_icm read/write control register"]
    #[inline(always)]
    pub const fn hp_axi_icm_ctrl(self) -> HP_AXI_ICM_CTRL {
        unsafe { <HP_AXI_ICM_CTRL>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - axi_perf_mon read/write control register"]
    #[inline(always)]
    pub const fn axi_perf_mon_ctrl(self) -> AXI_PERF_MON_CTRL {
        unsafe { <AXI_PERF_MON_CTRL>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x200 - HP_CPUPERI0 PMS configuration & info register"]
    #[inline(always)]
    pub const fn hp_cpuperi0_0(self) -> HP_CPUPERI0_0 {
        unsafe { <HP_CPUPERI0_0>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x204 - HP_CPUPERI0 PMS exception addr record register"]
    #[inline(always)]
    pub const fn hp_cpuperi0_1(self) -> HP_CPUPERI0_1 {
        unsafe { <HP_CPUPERI0_1>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
    #[doc = "0x208 - HP_CPUPERI1 PMS configuration & info register"]
    #[inline(always)]
    pub const fn hp_cpuperi1_0(self) -> HP_CPUPERI1_0 {
        unsafe { <HP_CPUPERI1_0>::from_ptr(self.ptr.wrapping_add(520).cast()) }
    }
    #[doc = "0x20c - HP_CPUPERI1 PMS exception addr record register"]
    #[inline(always)]
    pub const fn hp_cpuperi1_1(self) -> HP_CPUPERI1_1 {
        unsafe { <HP_CPUPERI1_1>::from_ptr(self.ptr.wrapping_add(524).cast()) }
    }
    #[doc = "0x210 - HP_PERI0 PMS configuration & info register"]
    #[inline(always)]
    pub const fn hp_peri0_0(self) -> HP_PERI0_0 {
        unsafe { <HP_PERI0_0>::from_ptr(self.ptr.wrapping_add(528).cast()) }
    }
    #[doc = "0x214 - HP_PERI0 PMS exception addr record register"]
    #[inline(always)]
    pub const fn hp_peri0_1(self) -> HP_PERI0_1 {
        unsafe { <HP_PERI0_1>::from_ptr(self.ptr.wrapping_add(532).cast()) }
    }
    #[doc = "0x300 - APM interrupt enable register"]
    #[inline(always)]
    pub const fn int_en(self) -> INT_EN {
        unsafe { <INT_EN>::from_ptr(self.ptr.wrapping_add(768).cast()) }
    }
    #[doc = "0xff0 - Clock gating register"]
    #[inline(always)]
    pub const fn bus_err_conf(self) -> BUS_ERR_CONF {
        unsafe { <BUS_ERR_CONF>::from_ptr(self.ptr.wrapping_add(4080).cast()) }
    }
    #[doc = "0xff8 - Clock gating register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(4088).cast()) }
    }
    #[doc = "0xffc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(4092).cast()) }
    }
}
#[doc = "trace0 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](trace0_ctrl::R), [`W`](trace0_ctrl::W)."]
pub type TRACE0_CTRL = crate::Reg<trace0_ctrl::TRACE0_CTRL_SPEC>;
#[doc = "trace0 read/write control register"]
pub mod trace0_ctrl;
#[doc = "trace1 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](trace1_ctrl::R), [`W`](trace1_ctrl::W)."]
pub type TRACE1_CTRL = crate::Reg<trace1_ctrl::TRACE1_CTRL_SPEC>;
#[doc = "trace1 read/write control register"]
pub mod trace1_ctrl;
#[doc = "cpu_bus_mon read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](cpu_bus_mon_ctrl::R), [`W`](cpu_bus_mon_ctrl::W)."]
pub type CPU_BUS_MON_CTRL = crate::Reg<cpu_bus_mon_ctrl::CPU_BUS_MON_CTRL_SPEC>;
#[doc = "cpu_bus_mon read/write control register"]
pub mod cpu_bus_mon_ctrl;
#[doc = "psram_mon read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](psram_mon_ctrl::R), [`W`](psram_mon_ctrl::W)."]
pub type PSRAM_MON_CTRL = crate::Reg<psram_mon_ctrl::PSRAM_MON_CTRL_SPEC>;
#[doc = "psram_mon read/write control register"]
pub mod psram_mon_ctrl;
#[doc = "tcm_mon read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](tcm_mon_ctrl::R), [`W`](tcm_mon_ctrl::W)."]
pub type TCM_MON_CTRL = crate::Reg<tcm_mon_ctrl::TCM_MON_CTRL_SPEC>;
#[doc = "tcm_mon read/write control register"]
pub mod tcm_mon_ctrl;
#[doc = "cache read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](cache_ctrl::R), [`W`](cache_ctrl::W)."]
pub type CACHE_CTRL = crate::Reg<cache_ctrl::CACHE_CTRL_SPEC>;
#[doc = "cache read/write control register"]
pub mod cache_ctrl;
#[doc = "hp_usbotg_core read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_usbotg_core_ctrl::R), [`W`](hp_usbotg_core_ctrl::W)."]
pub type HP_USBOTG_CORE_CTRL = crate::Reg<hp_usbotg_core_ctrl::HP_USBOTG_CORE_CTRL_SPEC>;
#[doc = "hp_usbotg_core read/write control register"]
pub mod hp_usbotg_core_ctrl;
#[doc = "hp_regdma read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_regdma_ctrl::R), [`W`](hp_regdma_ctrl::W)."]
pub type HP_REGDMA_CTRL = crate::Reg<hp_regdma_ctrl::HP_REGDMA_CTRL_SPEC>;
#[doc = "hp_regdma read/write control register"]
pub mod hp_regdma_ctrl;
#[doc = "hp_sdmmc read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_sdmmc_ctrl::R), [`W`](hp_sdmmc_ctrl::W)."]
pub type HP_SDMMC_CTRL = crate::Reg<hp_sdmmc_ctrl::HP_SDMMC_CTRL_SPEC>;
#[doc = "hp_sdmmc read/write control register"]
pub mod hp_sdmmc_ctrl;
#[doc = "hp_ahb_pdma read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_ahb_pdma_ctrl::R), [`W`](hp_ahb_pdma_ctrl::W)."]
pub type HP_AHB_PDMA_CTRL = crate::Reg<hp_ahb_pdma_ctrl::HP_AHB_PDMA_CTRL_SPEC>;
#[doc = "hp_ahb_pdma read/write control register"]
pub mod hp_ahb_pdma_ctrl;
#[doc = "hp_jpeg read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_jpeg_ctrl::R), [`W`](hp_jpeg_ctrl::W)."]
pub type HP_JPEG_CTRL = crate::Reg<hp_jpeg_ctrl::HP_JPEG_CTRL_SPEC>;
#[doc = "hp_jpeg read/write control register"]
pub mod hp_jpeg_ctrl;
#[doc = "hp_ppa read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_ppa_ctrl::R), [`W`](hp_ppa_ctrl::W)."]
pub type HP_PPA_CTRL = crate::Reg<hp_ppa_ctrl::HP_PPA_CTRL_SPEC>;
#[doc = "hp_ppa read/write control register"]
pub mod hp_ppa_ctrl;
#[doc = "hp_dma2d read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_dma2d_ctrl::R), [`W`](hp_dma2d_ctrl::W)."]
pub type HP_DMA2D_CTRL = crate::Reg<hp_dma2d_ctrl::HP_DMA2D_CTRL_SPEC>;
#[doc = "hp_dma2d read/write control register"]
pub mod hp_dma2d_ctrl;
#[doc = "hp_axi_pdma read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_axi_pdma_ctrl::R), [`W`](hp_axi_pdma_ctrl::W)."]
pub type HP_AXI_PDMA_CTRL = crate::Reg<hp_axi_pdma_ctrl::HP_AXI_PDMA_CTRL_SPEC>;
#[doc = "hp_axi_pdma read/write control register"]
pub mod hp_axi_pdma_ctrl;
#[doc = "hp_gmac read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_gmac_ctrl::R), [`W`](hp_gmac_ctrl::W)."]
pub type HP_GMAC_CTRL = crate::Reg<hp_gmac_ctrl::HP_GMAC_CTRL_SPEC>;
#[doc = "hp_gmac read/write control register"]
pub mod hp_gmac_ctrl;
#[doc = "hp_pvt0 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_pvt0_ctrl::R), [`W`](hp_pvt0_ctrl::W)."]
pub type HP_PVT0_CTRL = crate::Reg<hp_pvt0_ctrl::HP_PVT0_CTRL_SPEC>;
#[doc = "hp_pvt0 read/write control register"]
pub mod hp_pvt0_ctrl;
#[doc = "hp_rmt read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_rmt_ctrl::R), [`W`](hp_rmt_ctrl::W)."]
pub type HP_RMT_CTRL = crate::Reg<hp_rmt_ctrl::HP_RMT_CTRL_SPEC>;
#[doc = "hp_rmt read/write control register"]
pub mod hp_rmt_ctrl;
#[doc = "hp_bitscrambler read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_bitscrambler_ctrl::R), [`W`](hp_bitscrambler_ctrl::W)."]
pub type HP_BITSCRAMBLER_CTRL = crate::Reg<hp_bitscrambler_ctrl::HP_BITSCRAMBLER_CTRL_SPEC>;
#[doc = "hp_bitscrambler read/write control register"]
pub mod hp_bitscrambler_ctrl;
#[doc = "hp_asrc read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_asrc_ctrl::R), [`W`](hp_asrc_ctrl::W)."]
pub type HP_ASRC_CTRL = crate::Reg<hp_asrc_ctrl::HP_ASRC_CTRL_SPEC>;
#[doc = "hp_asrc read/write control register"]
pub mod hp_asrc_ctrl;
#[doc = "cnnt_sys_reg read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](cnnt_sys_reg_ctrl::R), [`W`](cnnt_sys_reg_ctrl::W)."]
pub type CNNT_SYS_REG_CTRL = crate::Reg<cnnt_sys_reg_ctrl::CNNT_SYS_REG_CTRL_SPEC>;
#[doc = "cnnt_sys_reg read/write control register"]
pub mod cnnt_sys_reg_ctrl;
#[doc = "hp_flash read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_flash_ctrl::R), [`W`](hp_flash_ctrl::W)."]
pub type HP_FLASH_CTRL = crate::Reg<hp_flash_ctrl::HP_FLASH_CTRL_SPEC>;
#[doc = "hp_flash read/write control register"]
pub mod hp_flash_ctrl;
#[doc = "hp_psram read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_psram_ctrl::R), [`W`](hp_psram_ctrl::W)."]
pub type HP_PSRAM_CTRL = crate::Reg<hp_psram_ctrl::HP_PSRAM_CTRL_SPEC>;
#[doc = "hp_psram read/write control register"]
pub mod hp_psram_ctrl;
#[doc = "tee read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](tee_ctrl::R), [`W`](tee_ctrl::W)."]
pub type TEE_CTRL = crate::Reg<tee_ctrl::TEE_CTRL_SPEC>;
#[doc = "tee read/write control register"]
pub mod tee_ctrl;
#[doc = "hp_apm read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_apm_ctrl::R), [`W`](hp_apm_ctrl::W)."]
pub type HP_APM_CTRL = crate::Reg<hp_apm_ctrl::HP_APM_CTRL_SPEC>;
#[doc = "hp_apm read/write control register"]
pub mod hp_apm_ctrl;
#[doc = "hp_mem_apm read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_mem_apm_ctrl::R), [`W`](hp_mem_apm_ctrl::W)."]
pub type HP_MEM_APM_CTRL = crate::Reg<hp_mem_apm_ctrl::HP_MEM_APM_CTRL_SPEC>;
#[doc = "hp_mem_apm read/write control register"]
pub mod hp_mem_apm_ctrl;
#[doc = "cpu_apm read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](cpu_apm_ctrl::R), [`W`](cpu_apm_ctrl::W)."]
pub type CPU_APM_CTRL = crate::Reg<cpu_apm_ctrl::CPU_APM_CTRL_SPEC>;
#[doc = "cpu_apm read/write control register"]
pub mod cpu_apm_ctrl;
#[doc = "hp_peri0_pms read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_peri0_pms_ctrl::R), [`W`](hp_peri0_pms_ctrl::W)."]
pub type HP_PERI0_PMS_CTRL = crate::Reg<hp_peri0_pms_ctrl::HP_PERI0_PMS_CTRL_SPEC>;
#[doc = "hp_peri0_pms read/write control register"]
pub mod hp_peri0_pms_ctrl;
#[doc = "hp_key_manager read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_key_manager_ctrl::R), [`W`](hp_key_manager_ctrl::W)."]
pub type HP_KEY_MANAGER_CTRL = crate::Reg<hp_key_manager_ctrl::HP_KEY_MANAGER_CTRL_SPEC>;
#[doc = "hp_key_manager read/write control register"]
pub mod hp_key_manager_ctrl;
#[doc = "hp_crypto read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_crypto_ctrl::R), [`W`](hp_crypto_ctrl::W)."]
pub type HP_CRYPTO_CTRL = crate::Reg<hp_crypto_ctrl::HP_CRYPTO_CTRL_SPEC>;
#[doc = "hp_crypto read/write control register"]
pub mod hp_crypto_ctrl;
#[doc = "hp_axi_icm read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_axi_icm_ctrl::R), [`W`](hp_axi_icm_ctrl::W)."]
pub type HP_AXI_ICM_CTRL = crate::Reg<hp_axi_icm_ctrl::HP_AXI_ICM_CTRL_SPEC>;
#[doc = "hp_axi_icm read/write control register"]
pub mod hp_axi_icm_ctrl;
#[doc = "axi_perf_mon read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](axi_perf_mon_ctrl::R), [`W`](axi_perf_mon_ctrl::W)."]
pub type AXI_PERF_MON_CTRL = crate::Reg<axi_perf_mon_ctrl::AXI_PERF_MON_CTRL_SPEC>;
#[doc = "axi_perf_mon read/write control register"]
pub mod axi_perf_mon_ctrl;
#[doc = "HP_CPUPERI0 PMS configuration & info register\n\nRead-write, reset value `0`. Fields: [`R`](hp_cpuperi0_0::R), [`W`](hp_cpuperi0_0::W)."]
pub type HP_CPUPERI0_0 = crate::Reg<hp_cpuperi0_0::HP_CPUPERI0_0_SPEC>;
#[doc = "HP_CPUPERI0 PMS configuration & info register"]
pub mod hp_cpuperi0_0;
#[doc = "HP_CPUPERI0 PMS exception addr record register\n\nRead-only, reset value `0x2000_0000`. Fields: [`R`](hp_cpuperi0_1::R)."]
pub type HP_CPUPERI0_1 = crate::Reg<hp_cpuperi0_1::HP_CPUPERI0_1_SPEC>;
#[doc = "HP_CPUPERI0 PMS exception addr record register"]
pub mod hp_cpuperi0_1;
#[doc = "HP_CPUPERI1 PMS configuration & info register\n\nRead-write, reset value `0`. Fields: [`R`](hp_cpuperi1_0::R), [`W`](hp_cpuperi1_0::W)."]
pub type HP_CPUPERI1_0 = crate::Reg<hp_cpuperi1_0::HP_CPUPERI1_0_SPEC>;
#[doc = "HP_CPUPERI1 PMS configuration & info register"]
pub mod hp_cpuperi1_0;
#[doc = "HP_CPUPERI1 PMS exception addr record register\n\nRead-only, reset value `0x2000_0000`. Fields: [`R`](hp_cpuperi1_1::R)."]
pub type HP_CPUPERI1_1 = crate::Reg<hp_cpuperi1_1::HP_CPUPERI1_1_SPEC>;
#[doc = "HP_CPUPERI1 PMS exception addr record register"]
pub mod hp_cpuperi1_1;
#[doc = "HP_PERI0 PMS configuration & info register\n\nRead-write, reset value `0`. Fields: [`R`](hp_peri0_0::R), [`W`](hp_peri0_0::W)."]
pub type HP_PERI0_0 = crate::Reg<hp_peri0_0::HP_PERI0_0_SPEC>;
#[doc = "HP_PERI0 PMS configuration & info register"]
pub mod hp_peri0_0;
#[doc = "HP_PERI0 PMS exception addr record register\n\nRead-only, reset value `0x2000_0000`. Fields: [`R`](hp_peri0_1::R)."]
pub type HP_PERI0_1 = crate::Reg<hp_peri0_1::HP_PERI0_1_SPEC>;
#[doc = "HP_PERI0 PMS exception addr record register"]
pub mod hp_peri0_1;
#[doc = "APM interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_en::R), [`W`](int_en::W)."]
pub type INT_EN = crate::Reg<int_en::INT_EN_SPEC>;
#[doc = "APM interrupt enable register"]
pub mod int_en;
#[doc = "Clock gating register\n\nRead-write, reset value `0`. Fields: [`R`](bus_err_conf::R), [`W`](bus_err_conf::W)."]
pub type BUS_ERR_CONF = crate::Reg<bus_err_conf::BUS_ERR_CONF_SPEC>;
#[doc = "Clock gating register"]
pub mod bus_err_conf;
#[doc = "Clock gating register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock gating register"]
pub mod clock_gate;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_9230`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
