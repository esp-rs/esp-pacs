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
    #[doc = "0x00 - store the software massege0 in always-on field"]
    #[inline(always)]
    pub const fn store0(self) -> STORE0 {
        unsafe { <STORE0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - store the software massege1 in always-on field"]
    #[inline(always)]
    pub const fn store1(self) -> STORE1 {
        unsafe { <STORE1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - store the software massege2 in always-on field"]
    #[inline(always)]
    pub const fn store2(self) -> STORE2 {
        unsafe { <STORE2>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - store the software massege3 in always-on field"]
    #[inline(always)]
    pub const fn store3(self) -> STORE3 {
        unsafe { <STORE3>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - store the software massege4 in always-on field"]
    #[inline(always)]
    pub const fn store4(self) -> STORE4 {
        unsafe { <STORE4>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - store the software massege5 in always-on field"]
    #[inline(always)]
    pub const fn store5(self) -> STORE5 {
        unsafe { <STORE5>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - store the software massege6 in always-on field"]
    #[inline(always)]
    pub const fn store6(self) -> STORE6 {
        unsafe { <STORE6>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - store the software massege7 in always-on field"]
    #[inline(always)]
    pub const fn store7(self) -> STORE7 {
        unsafe { <STORE7>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - store the software massege8 in always-on field"]
    #[inline(always)]
    pub const fn store8(self) -> STORE8 {
        unsafe { <STORE8>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - store the software massege9 in always-on field"]
    #[inline(always)]
    pub const fn store9(self) -> STORE9 {
        unsafe { <STORE9>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - select the lp io controlled by hp iomux or lp iomux"]
    #[inline(always)]
    pub const fn gpio_mux(self) -> GPIO_MUX {
        unsafe { <GPIO_MUX>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - configure all io hold"]
    #[inline(always)]
    pub const fn gpio_hold0(self) -> GPIO_HOLD0 {
        unsafe { <GPIO_HOLD0>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - reserved"]
    #[inline(always)]
    pub const fn gpio_hold1(self) -> GPIO_HOLD1 {
        unsafe { <GPIO_HOLD1>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - configure system register"]
    #[inline(always)]
    pub const fn sys_cfg(self) -> SYS_CFG {
        unsafe { <SYS_CFG>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - configure core reset register"]
    #[inline(always)]
    pub const fn cpucore_cfg(self) -> CPUCORE_CFG {
        unsafe { <CPUCORE_CFG>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - configure hp iomux reset bypass"]
    #[inline(always)]
    pub const fn io_mux(self) -> IO_MUX {
        unsafe { <IO_MUX>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - configure alwayson external io wakeup"]
    #[inline(always)]
    pub const fn ext_wakeup_cntl(self) -> EXT_WAKEUP_CNTL {
        unsafe { <EXT_WAKEUP_CNTL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - configure alwayson external io wakeup"]
    #[inline(always)]
    pub const fn ext_wakeup_cntl1(self) -> EXT_WAKEUP_CNTL1 {
        unsafe { <EXT_WAKEUP_CNTL1>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - configure usb reset bypass"]
    #[inline(always)]
    pub const fn usb(self) -> USB {
        unsafe { <USB>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Select lp memory bus"]
    #[inline(always)]
    pub const fn lpbus(self) -> LPBUS {
        unsafe { <LPBUS>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - configure sdio act dnum"]
    #[inline(always)]
    pub const fn sdio_active(self) -> SDIO_ACTIVE {
        unsafe { <SDIO_ACTIVE>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - configure sar cct"]
    #[inline(always)]
    pub const fn sar_cct(self) -> SAR_CCT {
        unsafe { <SAR_CCT>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - configure modem sync bridge"]
    #[inline(always)]
    pub const fn modem_bus(self) -> MODEM_BUS {
        unsafe { <MODEM_BUS>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x60 - configure lp memory power status"]
    #[inline(always)]
    pub const fn spram_ctrl(self) -> SPRAM_CTRL {
        unsafe { <SPRAM_CTRL>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - configure memory in lp system power status"]
    #[inline(always)]
    pub const fn sprf_ctrl(self) -> SPRF_CTRL {
        unsafe { <SPRF_CTRL>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - reserved"]
    #[inline(always)]
    pub const fn debug_sel0(self) -> DEBUG_SEL0 {
        unsafe { <DEBUG_SEL0>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - need des"]
    #[inline(always)]
    pub const fn debug_sel1(self) -> DEBUG_SEL1 {
        unsafe { <DEBUG_SEL1>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - configure regdma always on register"]
    #[inline(always)]
    pub const fn backup_dma_cfg0(self) -> BACKUP_DMA_CFG0 {
        unsafe { <BACKUP_DMA_CFG0>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - configure regdma always on register"]
    #[inline(always)]
    pub const fn backup_dma_cfg1(self) -> BACKUP_DMA_CFG1 {
        unsafe { <BACKUP_DMA_CFG1>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - configure regdma always on register"]
    #[inline(always)]
    pub const fn backup_dma_cfg2(self) -> BACKUP_DMA_CFG2 {
        unsafe { <BACKUP_DMA_CFG2>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - configure rmemory power in lp system register"]
    #[inline(always)]
    pub const fn mem_ctrl(self) -> MEM_CTRL {
        unsafe { <MEM_CTRL>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - configure rmemory power in lp system register"]
    #[inline(always)]
    pub const fn hp_mem_ctrl(self) -> HP_MEM_CTRL {
        unsafe { <HP_MEM_CTRL>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - need_des"]
    #[inline(always)]
    pub const fn io_ldo_cfg(self) -> IO_LDO_CFG {
        unsafe { <IO_LDO_CFG>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - need des"]
    #[inline(always)]
    pub const fn usb_phy_sel(self) -> USB_PHY_SEL {
        unsafe { <USB_PHY_SEL>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x98 - HP memory usage configuration register"]
    #[inline(always)]
    pub const fn sram_usage_conf(self) -> SRAM_USAGE_CONF {
        unsafe { <SRAM_USAGE_CONF>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x19c - PUF mem control config register"]
    #[inline(always)]
    pub const fn puf_conf(self) -> PUF_CONF {
        unsafe { <PUF_CONF>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x3fc - reserved"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "store the software massege0 in always-on field\n\nRead-write, reset value `0`. Fields: [`R`](store0::R), [`W`](store0::W)."]
pub type STORE0 = crate::Reg<store0::STORE0_SPEC>;
#[doc = "store the software massege0 in always-on field"]
pub mod store0;
#[doc = "store the software massege1 in always-on field\n\nRead-write, reset value `0`. Fields: [`R`](store1::R), [`W`](store1::W)."]
pub type STORE1 = crate::Reg<store1::STORE1_SPEC>;
#[doc = "store the software massege1 in always-on field"]
pub mod store1;
#[doc = "store the software massege2 in always-on field\n\nRead-write, reset value `0`. Fields: [`R`](store2::R), [`W`](store2::W)."]
pub type STORE2 = crate::Reg<store2::STORE2_SPEC>;
#[doc = "store the software massege2 in always-on field"]
pub mod store2;
#[doc = "store the software massege3 in always-on field\n\nRead-write, reset value `0`. Fields: [`R`](store3::R), [`W`](store3::W)."]
pub type STORE3 = crate::Reg<store3::STORE3_SPEC>;
#[doc = "store the software massege3 in always-on field"]
pub mod store3;
#[doc = "store the software massege4 in always-on field\n\nRead-write, reset value `0`. Fields: [`R`](store4::R), [`W`](store4::W)."]
pub type STORE4 = crate::Reg<store4::STORE4_SPEC>;
#[doc = "store the software massege4 in always-on field"]
pub mod store4;
#[doc = "store the software massege5 in always-on field\n\nRead-write, reset value `0`. Fields: [`R`](store5::R), [`W`](store5::W)."]
pub type STORE5 = crate::Reg<store5::STORE5_SPEC>;
#[doc = "store the software massege5 in always-on field"]
pub mod store5;
#[doc = "store the software massege6 in always-on field\n\nRead-write, reset value `0`. Fields: [`R`](store6::R), [`W`](store6::W)."]
pub type STORE6 = crate::Reg<store6::STORE6_SPEC>;
#[doc = "store the software massege6 in always-on field"]
pub mod store6;
#[doc = "store the software massege7 in always-on field\n\nRead-write, reset value `0`. Fields: [`R`](store7::R), [`W`](store7::W)."]
pub type STORE7 = crate::Reg<store7::STORE7_SPEC>;
#[doc = "store the software massege7 in always-on field"]
pub mod store7;
#[doc = "store the software massege8 in always-on field\n\nRead-write, reset value `0`. Fields: [`R`](store8::R), [`W`](store8::W)."]
pub type STORE8 = crate::Reg<store8::STORE8_SPEC>;
#[doc = "store the software massege8 in always-on field"]
pub mod store8;
#[doc = "store the software massege9 in always-on field\n\nRead-write, reset value `0`. Fields: [`R`](store9::R), [`W`](store9::W)."]
pub type STORE9 = crate::Reg<store9::STORE9_SPEC>;
#[doc = "store the software massege9 in always-on field"]
pub mod store9;
#[doc = "select the lp io controlled by hp iomux or lp iomux\n\nRead-write, reset value `0`. Fields: [`R`](gpio_mux::R), [`W`](gpio_mux::W)."]
pub type GPIO_MUX = crate::Reg<gpio_mux::GPIO_MUX_SPEC>;
#[doc = "select the lp io controlled by hp iomux or lp iomux"]
pub mod gpio_mux;
#[doc = "configure all io hold\n\nRead-write, reset value `0`. Fields: [`R`](gpio_hold0::R), [`W`](gpio_hold0::W)."]
pub type GPIO_HOLD0 = crate::Reg<gpio_hold0::GPIO_HOLD0_SPEC>;
#[doc = "configure all io hold"]
pub mod gpio_hold0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](gpio_hold1::R), [`W`](gpio_hold1::W)."]
pub type GPIO_HOLD1 = crate::Reg<gpio_hold1::GPIO_HOLD1_SPEC>;
#[doc = "reserved"]
pub mod gpio_hold1;
#[doc = "configure system register\n\nRead-write, reset value `0xff`. Fields: [`R`](sys_cfg::R), [`W`](sys_cfg::W)."]
pub type SYS_CFG = crate::Reg<sys_cfg::SYS_CFG_SPEC>;
#[doc = "configure system register"]
pub mod sys_cfg;
#[doc = "configure core reset register\n\nRead-write, reset value `0x0400_0400`. Fields: [`R`](cpucore_cfg::R), [`W`](cpucore_cfg::W)."]
pub type CPUCORE_CFG = crate::Reg<cpucore_cfg::CPUCORE_CFG_SPEC>;
#[doc = "configure core reset register"]
pub mod cpucore_cfg;
#[doc = "configure hp iomux reset bypass\n\nRead-write, reset value `0`. Fields: [`R`](io_mux::R), [`W`](io_mux::W)."]
pub type IO_MUX = crate::Reg<io_mux::IO_MUX_SPEC>;
#[doc = "configure hp iomux reset bypass"]
pub mod io_mux;
#[doc = "configure alwayson external io wakeup\n\nRead-write, reset value `0`. Fields: [`R`](ext_wakeup_cntl::R), [`W`](ext_wakeup_cntl::W)."]
pub type EXT_WAKEUP_CNTL = crate::Reg<ext_wakeup_cntl::EXT_WAKEUP_CNTL_SPEC>;
#[doc = "configure alwayson external io wakeup"]
pub mod ext_wakeup_cntl;
#[doc = "configure alwayson external io wakeup\n\nRead-write, reset value `0`. Fields: [`R`](ext_wakeup_cntl1::R), [`W`](ext_wakeup_cntl1::W)."]
pub type EXT_WAKEUP_CNTL1 = crate::Reg<ext_wakeup_cntl1::EXT_WAKEUP_CNTL1_SPEC>;
#[doc = "configure alwayson external io wakeup"]
pub mod ext_wakeup_cntl1;
#[doc = "configure usb reset bypass\n\nRead-write, reset value `0`. Fields: [`R`](usb::R), [`W`](usb::W)."]
pub type USB = crate::Reg<usb::USB_SPEC>;
#[doc = "configure usb reset bypass"]
pub mod usb;
#[doc = "Select lp memory bus\n\nRead-write, reset value `0xb000_0000`. Fields: [`R`](lpbus::R), [`W`](lpbus::W)."]
pub type LPBUS = crate::Reg<lpbus::LPBUS_SPEC>;
#[doc = "Select lp memory bus"]
pub mod lpbus;
#[doc = "configure sdio act dnum\n\nRead-write, reset value `0x0280_0000`. Fields: [`R`](sdio_active::R), [`W`](sdio_active::W)."]
pub type SDIO_ACTIVE = crate::Reg<sdio_active::SDIO_ACTIVE_SPEC>;
#[doc = "configure sdio act dnum"]
pub mod sdio_active;
#[doc = "configure sar cct\n\nRead-write, reset value `0`. Fields: [`R`](sar_cct::R), [`W`](sar_cct::W)."]
pub type SAR_CCT = crate::Reg<sar_cct::SAR_CCT_SPEC>;
#[doc = "configure sar cct"]
pub mod sar_cct;
#[doc = "configure modem sync bridge\n\nRead-write, reset value `0`. Fields: [`R`](modem_bus::R), [`W`](modem_bus::W)."]
pub type MODEM_BUS = crate::Reg<modem_bus::MODEM_BUS_SPEC>;
#[doc = "configure modem sync bridge"]
pub mod modem_bus;
#[doc = "configure lp memory power status\n\nRead-write, reset value `0x2850`. Fields: [`R`](spram_ctrl::R), [`W`](spram_ctrl::W)."]
pub type SPRAM_CTRL = crate::Reg<spram_ctrl::SPRAM_CTRL_SPEC>;
#[doc = "configure lp memory power status"]
pub mod spram_ctrl;
#[doc = "configure memory in lp system power status\n\nRead-write, reset value `0x2850`. Fields: [`R`](sprf_ctrl::R), [`W`](sprf_ctrl::W)."]
pub type SPRF_CTRL = crate::Reg<sprf_ctrl::SPRF_CTRL_SPEC>;
#[doc = "configure memory in lp system power status"]
pub mod sprf_ctrl;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](debug_sel0::R), [`W`](debug_sel0::W)."]
pub type DEBUG_SEL0 = crate::Reg<debug_sel0::DEBUG_SEL0_SPEC>;
#[doc = "reserved"]
pub mod debug_sel0;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](debug_sel1::R), [`W`](debug_sel1::W)."]
pub type DEBUG_SEL1 = crate::Reg<debug_sel1::DEBUG_SEL1_SPEC>;
#[doc = "need des"]
pub mod debug_sel1;
#[doc = "configure regdma always on register\n\nRead-write, reset value `0x014a`. Fields: [`R`](backup_dma_cfg0::R), [`W`](backup_dma_cfg0::W)."]
pub type BACKUP_DMA_CFG0 = crate::Reg<backup_dma_cfg0::BACKUP_DMA_CFG0_SPEC>;
#[doc = "configure regdma always on register"]
pub mod backup_dma_cfg0;
#[doc = "configure regdma always on register\n\nRead-write, reset value `0x0641_9064`. Fields: [`R`](backup_dma_cfg1::R), [`W`](backup_dma_cfg1::W)."]
pub type BACKUP_DMA_CFG1 = crate::Reg<backup_dma_cfg1::BACKUP_DMA_CFG1_SPEC>;
#[doc = "configure regdma always on register"]
pub mod backup_dma_cfg1;
#[doc = "configure regdma always on register\n\nRead-write, reset value `0`. Fields: [`R`](backup_dma_cfg2::R), [`W`](backup_dma_cfg2::W)."]
pub type BACKUP_DMA_CFG2 = crate::Reg<backup_dma_cfg2::BACKUP_DMA_CFG2_SPEC>;
#[doc = "configure regdma always on register"]
pub mod backup_dma_cfg2;
#[doc = "configure rmemory power in lp system register\n\nRead-write, reset value `0x20`. Fields: [`R`](mem_ctrl::R), [`W`](mem_ctrl::W)."]
pub type MEM_CTRL = crate::Reg<mem_ctrl::MEM_CTRL_SPEC>;
#[doc = "configure rmemory power in lp system register"]
pub mod mem_ctrl;
#[doc = "configure rmemory power in lp system register\n\nRead-write, reset value `0`. Fields: [`R`](hp_mem_ctrl::R), [`W`](hp_mem_ctrl::W)."]
pub type HP_MEM_CTRL = crate::Reg<hp_mem_ctrl::HP_MEM_CTRL_SPEC>;
#[doc = "configure rmemory power in lp system register"]
pub mod hp_mem_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](io_ldo_cfg::R), [`W`](io_ldo_cfg::W)."]
pub type IO_LDO_CFG = crate::Reg<io_ldo_cfg::IO_LDO_CFG_SPEC>;
#[doc = "need_des"]
pub mod io_ldo_cfg;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](usb_phy_sel::R), [`W`](usb_phy_sel::W)."]
pub type USB_PHY_SEL = crate::Reg<usb_phy_sel::USB_PHY_SEL_SPEC>;
#[doc = "need des"]
pub mod usb_phy_sel;
#[doc = "HP memory usage configuration register\n\nRead-write, reset value `0x02`. Fields: [`R`](sram_usage_conf::R), [`W`](sram_usage_conf::W)."]
pub type SRAM_USAGE_CONF = crate::Reg<sram_usage_conf::SRAM_USAGE_CONF_SPEC>;
#[doc = "HP memory usage configuration register"]
pub mod sram_usage_conf;
#[doc = "PUF mem control config register\n\nRead-write, reset value `0x01`. Fields: [`R`](puf_conf::R), [`W`](puf_conf::W)."]
pub type PUF_CONF = crate::Reg<puf_conf::PUF_CONF_SPEC>;
#[doc = "PUF mem control config register"]
pub mod puf_conf;
pub use crate::dma::{date, DATE};
