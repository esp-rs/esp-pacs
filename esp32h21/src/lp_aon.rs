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
    pub const fn store0(self) -> STORE0 {
        unsafe { <STORE0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - need_des"]
    #[inline(always)]
    pub const fn store1(self) -> STORE1 {
        unsafe { <STORE1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need_des"]
    #[inline(always)]
    pub const fn store2(self) -> STORE2 {
        unsafe { <STORE2>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - need_des"]
    #[inline(always)]
    pub const fn store3(self) -> STORE3 {
        unsafe { <STORE3>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - need_des"]
    #[inline(always)]
    pub const fn store4(self) -> STORE4 {
        unsafe { <STORE4>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - need_des"]
    #[inline(always)]
    pub const fn store5(self) -> STORE5 {
        unsafe { <STORE5>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - need_des"]
    #[inline(always)]
    pub const fn store6(self) -> STORE6 {
        unsafe { <STORE6>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - need_des"]
    #[inline(always)]
    pub const fn store7(self) -> STORE7 {
        unsafe { <STORE7>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need_des"]
    #[inline(always)]
    pub const fn store8(self) -> STORE8 {
        unsafe { <STORE8>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - need_des"]
    #[inline(always)]
    pub const fn store9(self) -> STORE9 {
        unsafe { <STORE9>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - need_des"]
    #[inline(always)]
    pub const fn gpio_mux(self) -> GPIO_MUX {
        unsafe { <GPIO_MUX>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - need_des"]
    #[inline(always)]
    pub const fn gpio_hold0(self) -> GPIO_HOLD0 {
        unsafe { <GPIO_HOLD0>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - need_des"]
    #[inline(always)]
    pub const fn gpio_hold1(self) -> GPIO_HOLD1 {
        unsafe { <GPIO_HOLD1>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - need_des"]
    #[inline(always)]
    pub const fn sys_cfg(self) -> SYS_CFG {
        unsafe { <SYS_CFG>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - need_des"]
    #[inline(always)]
    pub const fn cpucore0_cfg(self) -> CPUCORE0_CFG {
        unsafe { <CPUCORE0_CFG>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - need_des"]
    #[inline(always)]
    pub const fn io_mux(self) -> IO_MUX {
        unsafe { <IO_MUX>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - need_des"]
    #[inline(always)]
    pub const fn ext_wakeup_cntl(self) -> EXT_WAKEUP_CNTL {
        unsafe { <EXT_WAKEUP_CNTL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - need_des"]
    #[inline(always)]
    pub const fn usb(self) -> USB {
        unsafe { <USB>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - need_des"]
    #[inline(always)]
    pub const fn lpbus(self) -> LPBUS {
        unsafe { <LPBUS>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - need_des"]
    #[inline(always)]
    pub const fn sdio_active(self) -> SDIO_ACTIVE {
        unsafe { <SDIO_ACTIVE>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - need_des"]
    #[inline(always)]
    pub const fn lpcore(self) -> LPCORE {
        unsafe { <LPCORE>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - need_des"]
    #[inline(always)]
    pub const fn sar_cct(self) -> SAR_CCT {
        unsafe { <SAR_CCT>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - need_des"]
    #[inline(always)]
    pub const fn jtag_sel(self) -> JTAG_SEL {
        unsafe { <JTAG_SEL>::from_ptr(self.ptr.wrapping_add(88).cast()) }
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
    #[doc = "0x3fc - need_des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](store0::R), [`W`](store0::W)."]
pub type STORE0 = crate::Reg<store0::STORE0_SPEC>;
#[doc = "need_des"]
pub mod store0;
pub use store0 as store1;
pub use store0 as store2;
pub use store0 as store3;
pub use store0 as store4;
pub use store0 as store5;
pub use store0 as store6;
pub use store0 as store7;
pub use store0 as store8;
pub use store0 as store9;
pub use STORE0 as STORE1;
pub use STORE0 as STORE2;
pub use STORE0 as STORE3;
pub use STORE0 as STORE4;
pub use STORE0 as STORE5;
pub use STORE0 as STORE6;
pub use STORE0 as STORE7;
pub use STORE0 as STORE8;
pub use STORE0 as STORE9;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](gpio_mux::R), [`W`](gpio_mux::W)."]
pub type GPIO_MUX = crate::Reg<gpio_mux::GPIO_MUX_SPEC>;
#[doc = "need_des"]
pub mod gpio_mux;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](gpio_hold0::R), [`W`](gpio_hold0::W)."]
pub type GPIO_HOLD0 = crate::Reg<gpio_hold0::GPIO_HOLD0_SPEC>;
#[doc = "need_des"]
pub mod gpio_hold0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](gpio_hold1::R), [`W`](gpio_hold1::W)."]
pub type GPIO_HOLD1 = crate::Reg<gpio_hold1::GPIO_HOLD1_SPEC>;
#[doc = "need_des"]
pub mod gpio_hold1;
#[doc = "need_des\n\nRead-write, reset value `0x07`. Fields: [`R`](sys_cfg::R), [`W`](sys_cfg::W)."]
pub type SYS_CFG = crate::Reg<sys_cfg::SYS_CFG_SPEC>;
#[doc = "need_des"]
pub mod sys_cfg;
#[doc = "need_des\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](cpucore0_cfg::R), [`W`](cpucore0_cfg::W)."]
pub type CPUCORE0_CFG = crate::Reg<cpucore0_cfg::CPUCORE0_CFG_SPEC>;
#[doc = "need_des"]
pub mod cpucore0_cfg;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](io_mux::R), [`W`](io_mux::W)."]
pub type IO_MUX = crate::Reg<io_mux::IO_MUX_SPEC>;
#[doc = "need_des"]
pub mod io_mux;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](ext_wakeup_cntl::R), [`W`](ext_wakeup_cntl::W)."]
pub type EXT_WAKEUP_CNTL = crate::Reg<ext_wakeup_cntl::EXT_WAKEUP_CNTL_SPEC>;
#[doc = "need_des"]
pub mod ext_wakeup_cntl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](usb::R), [`W`](usb::W)."]
pub type USB = crate::Reg<usb::USB_SPEC>;
#[doc = "need_des"]
pub mod usb;
#[doc = "need_des\n\nRead-write, reset value `0x0228_0000`. Fields: [`R`](lpbus::R), [`W`](lpbus::W)."]
pub type LPBUS = crate::Reg<lpbus::LPBUS_SPEC>;
#[doc = "need_des"]
pub mod lpbus;
#[doc = "need_des\n\nRead-write, reset value `0x0280_0000`. Fields: [`R`](sdio_active::R), [`W`](sdio_active::W)."]
pub type SDIO_ACTIVE = crate::Reg<sdio_active::SDIO_ACTIVE_SPEC>;
#[doc = "need_des"]
pub mod sdio_active;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lpcore::R), [`W`](lpcore::W)."]
pub type LPCORE = crate::Reg<lpcore::LPCORE_SPEC>;
#[doc = "need_des"]
pub mod lpcore;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](sar_cct::R), [`W`](sar_cct::W)."]
pub type SAR_CCT = crate::Reg<sar_cct::SAR_CCT_SPEC>;
#[doc = "need_des"]
pub mod sar_cct;
#[doc = "need_des\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](jtag_sel::R), [`W`](jtag_sel::W)."]
pub type JTAG_SEL = crate::Reg<jtag_sel::JTAG_SEL_SPEC>;
#[doc = "need_des"]
pub mod jtag_sel;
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
pub use crate::dma::{date, DATE};
