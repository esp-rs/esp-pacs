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
    pub const fn modem_bus(self) -> MODEM_BUS {
        unsafe { <MODEM_BUS>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x60 - need_des"]
    #[inline(always)]
    pub const fn spram_ctrl(self) -> SPRAM_CTRL {
        unsafe { <SPRAM_CTRL>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - need_des"]
    #[inline(always)]
    pub const fn sprf_ctrl(self) -> SPRF_CTRL {
        unsafe { <SPRF_CTRL>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - need des"]
    #[inline(always)]
    pub const fn debug_sel0(self) -> DEBUG_SEL0 {
        unsafe { <DEBUG_SEL0>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - need des"]
    #[inline(always)]
    pub const fn debug_sel1(self) -> DEBUG_SEL1 {
        unsafe { <DEBUG_SEL1>::from_ptr(self.ptr.wrapping_add(108).cast()) }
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
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](store1::R), [`W`](store1::W)."]
pub type STORE1 = crate::Reg<store1::STORE1_SPEC>;
#[doc = "need_des"]
pub mod store1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](store2::R), [`W`](store2::W)."]
pub type STORE2 = crate::Reg<store2::STORE2_SPEC>;
#[doc = "need_des"]
pub mod store2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](store3::R), [`W`](store3::W)."]
pub type STORE3 = crate::Reg<store3::STORE3_SPEC>;
#[doc = "need_des"]
pub mod store3;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](store4::R), [`W`](store4::W)."]
pub type STORE4 = crate::Reg<store4::STORE4_SPEC>;
#[doc = "need_des"]
pub mod store4;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](store5::R), [`W`](store5::W)."]
pub type STORE5 = crate::Reg<store5::STORE5_SPEC>;
#[doc = "need_des"]
pub mod store5;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](store6::R), [`W`](store6::W)."]
pub type STORE6 = crate::Reg<store6::STORE6_SPEC>;
#[doc = "need_des"]
pub mod store6;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](store7::R), [`W`](store7::W)."]
pub type STORE7 = crate::Reg<store7::STORE7_SPEC>;
#[doc = "need_des"]
pub mod store7;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](store8::R), [`W`](store8::W)."]
pub type STORE8 = crate::Reg<store8::STORE8_SPEC>;
#[doc = "need_des"]
pub mod store8;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](store9::R), [`W`](store9::W)."]
pub type STORE9 = crate::Reg<store9::STORE9_SPEC>;
#[doc = "need_des"]
pub mod store9;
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
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](sys_cfg::R), [`W`](sys_cfg::W)."]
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
#[doc = "need_des\n\nRead-write, reset value `0x0020_0000`. Fields: [`R`](lpbus::R), [`W`](lpbus::W)."]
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
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](modem_bus::R), [`W`](modem_bus::W)."]
pub type MODEM_BUS = crate::Reg<modem_bus::MODEM_BUS_SPEC>;
#[doc = "need_des"]
pub mod modem_bus;
#[doc = "need_des\n\nRead-write, reset value `0x2070`. Fields: [`R`](spram_ctrl::R), [`W`](spram_ctrl::W)."]
pub type SPRAM_CTRL = crate::Reg<spram_ctrl::SPRAM_CTRL_SPEC>;
#[doc = "need_des"]
pub mod spram_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x2070`. Fields: [`R`](sprf_ctrl::R), [`W`](sprf_ctrl::W)."]
pub type SPRF_CTRL = crate::Reg<sprf_ctrl::SPRF_CTRL_SPEC>;
#[doc = "need_des"]
pub mod sprf_ctrl;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](debug_sel0::R), [`W`](debug_sel0::W)."]
pub type DEBUG_SEL0 = crate::Reg<debug_sel0::DEBUG_SEL0_SPEC>;
#[doc = "need des"]
pub mod debug_sel0;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](debug_sel1::R), [`W`](debug_sel1::W)."]
pub type DEBUG_SEL1 = crate::Reg<debug_sel1::DEBUG_SEL1_SPEC>;
#[doc = "need des"]
pub mod debug_sel1;
pub use crate::dma::{date, DATE};
