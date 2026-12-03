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
    pub const fn sysclk_conf(self) -> SYSCLK_CONF {
        unsafe { <SYSCLK_CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn tick_conf(self) -> TICK_CONF {
        unsafe { <TICK_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn clk_out_en(self) -> CLK_OUT_EN {
        unsafe { <CLK_OUT_EN>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn host_inf_sel(self) -> HOST_INF_SEL {
        unsafe { <HOST_INF_SEL>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn ext_mem_pms_lock(self) -> EXT_MEM_PMS_LOCK {
        unsafe { <EXT_MEM_PMS_LOCK>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn flash_ace0_attr(self) -> FLASH_ACE0_ATTR {
        unsafe { <FLASH_ACE0_ATTR>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn flash_ace1_attr(self) -> FLASH_ACE1_ATTR {
        unsafe { <FLASH_ACE1_ATTR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn flash_ace2_attr(self) -> FLASH_ACE2_ATTR {
        unsafe { <FLASH_ACE2_ATTR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn flash_ace3_attr(self) -> FLASH_ACE3_ATTR {
        unsafe { <FLASH_ACE3_ATTR>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn flash_ace0_addr(self) -> FLASH_ACE0_ADDR {
        unsafe { <FLASH_ACE0_ADDR>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn flash_ace1_addr(self) -> FLASH_ACE1_ADDR {
        unsafe { <FLASH_ACE1_ADDR>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn flash_ace2_addr(self) -> FLASH_ACE2_ADDR {
        unsafe { <FLASH_ACE2_ADDR>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - "]
    #[inline(always)]
    pub const fn flash_ace3_addr(self) -> FLASH_ACE3_ADDR {
        unsafe { <FLASH_ACE3_ADDR>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn flash_ace0_size(self) -> FLASH_ACE0_SIZE {
        unsafe { <FLASH_ACE0_SIZE>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn flash_ace1_size(self) -> FLASH_ACE1_SIZE {
        unsafe { <FLASH_ACE1_SIZE>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn flash_ace2_size(self) -> FLASH_ACE2_SIZE {
        unsafe { <FLASH_ACE2_SIZE>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn flash_ace3_size(self) -> FLASH_ACE3_SIZE {
        unsafe { <FLASH_ACE3_SIZE>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn sram_ace0_attr(self) -> SRAM_ACE0_ATTR {
        unsafe { <SRAM_ACE0_ATTR>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn sram_ace1_attr(self) -> SRAM_ACE1_ATTR {
        unsafe { <SRAM_ACE1_ATTR>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn sram_ace2_attr(self) -> SRAM_ACE2_ATTR {
        unsafe { <SRAM_ACE2_ATTR>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn sram_ace3_attr(self) -> SRAM_ACE3_ATTR {
        unsafe { <SRAM_ACE3_ATTR>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - "]
    #[inline(always)]
    pub const fn sram_ace0_addr(self) -> SRAM_ACE0_ADDR {
        unsafe { <SRAM_ACE0_ADDR>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - "]
    #[inline(always)]
    pub const fn sram_ace1_addr(self) -> SRAM_ACE1_ADDR {
        unsafe { <SRAM_ACE1_ADDR>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - "]
    #[inline(always)]
    pub const fn sram_ace2_addr(self) -> SRAM_ACE2_ADDR {
        unsafe { <SRAM_ACE2_ADDR>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - "]
    #[inline(always)]
    pub const fn sram_ace3_addr(self) -> SRAM_ACE3_ADDR {
        unsafe { <SRAM_ACE3_ADDR>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - "]
    #[inline(always)]
    pub const fn sram_ace0_size(self) -> SRAM_ACE0_SIZE {
        unsafe { <SRAM_ACE0_SIZE>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - "]
    #[inline(always)]
    pub const fn sram_ace1_size(self) -> SRAM_ACE1_SIZE {
        unsafe { <SRAM_ACE1_SIZE>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - "]
    #[inline(always)]
    pub const fn sram_ace2_size(self) -> SRAM_ACE2_SIZE {
        unsafe { <SRAM_ACE2_SIZE>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - "]
    #[inline(always)]
    pub const fn sram_ace3_size(self) -> SRAM_ACE3_SIZE {
        unsafe { <SRAM_ACE3_SIZE>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - "]
    #[inline(always)]
    pub const fn spi_mem_pms_ctrl(self) -> SPI_MEM_PMS_CTRL {
        unsafe { <SPI_MEM_PMS_CTRL>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - "]
    #[inline(always)]
    pub const fn spi_mem_reject_addr(self) -> SPI_MEM_REJECT_ADDR {
        unsafe { <SPI_MEM_REJECT_ADDR>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - "]
    #[inline(always)]
    pub const fn sdio_ctrl(self) -> SDIO_CTRL {
        unsafe { <SDIO_CTRL>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - "]
    #[inline(always)]
    pub const fn redcy_sig0(self) -> REDCY_SIG0 {
        unsafe { <REDCY_SIG0>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - "]
    #[inline(always)]
    pub const fn redcy_sig1(self) -> REDCY_SIG1 {
        unsafe { <REDCY_SIG1>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - "]
    #[inline(always)]
    pub const fn wifi_bb_cfg(self) -> WIFI_BB_CFG {
        unsafe { <WIFI_BB_CFG>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - "]
    #[inline(always)]
    pub const fn wifi_bb_cfg_2(self) -> WIFI_BB_CFG_2 {
        unsafe { <WIFI_BB_CFG_2>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - "]
    #[inline(always)]
    pub const fn wifi_clk_en(self) -> WIFI_CLK_EN {
        unsafe { <WIFI_CLK_EN>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - "]
    #[inline(always)]
    pub const fn wifi_rst_en(self) -> WIFI_RST_EN {
        unsafe { <WIFI_RST_EN>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - "]
    #[inline(always)]
    pub const fn front_end_mem_pd(self) -> FRONT_END_MEM_PD {
        unsafe { <FRONT_END_MEM_PD>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x3fc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](sysclk_conf::R), [`W`](sysclk_conf::W)."]
pub type SYSCLK_CONF = crate::Reg<sysclk_conf::SYSCLK_CONF_SPEC>;
#[doc = ""]
pub mod sysclk_conf;
#[doc = "Read-write, reset value `0x0001_0727`. Fields: [`R`](tick_conf::R), [`W`](tick_conf::W)."]
pub type TICK_CONF = crate::Reg<tick_conf::TICK_CONF_SPEC>;
#[doc = ""]
pub mod tick_conf;
#[doc = "Read-write, reset value `0x07ff`. Fields: [`R`](clk_out_en::R), [`W`](clk_out_en::W)."]
pub type CLK_OUT_EN = crate::Reg<clk_out_en::CLK_OUT_EN_SPEC>;
#[doc = ""]
pub mod clk_out_en;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_inf_sel::R), [`W`](host_inf_sel::W)."]
pub type HOST_INF_SEL = crate::Reg<host_inf_sel::HOST_INF_SEL_SPEC>;
#[doc = ""]
pub mod host_inf_sel;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ext_mem_pms_lock::R), [`W`](ext_mem_pms_lock::W)."]
pub type EXT_MEM_PMS_LOCK = crate::Reg<ext_mem_pms_lock::EXT_MEM_PMS_LOCK_SPEC>;
#[doc = ""]
pub mod ext_mem_pms_lock;
#[doc = "Read-write, reset value `0x07`. Fields: [`R`](flash_ace0_attr::R), [`W`](flash_ace0_attr::W)."]
pub type FLASH_ACE0_ATTR = crate::Reg<flash_ace0_attr::FLASH_ACE0_ATTR_SPEC>;
#[doc = ""]
pub mod flash_ace0_attr;
pub use flash_ace0_attr as flash_ace1_attr;
pub use flash_ace0_attr as flash_ace2_attr;
pub use flash_ace0_attr as flash_ace3_attr;
pub use FLASH_ACE0_ATTR as FLASH_ACE1_ATTR;
pub use FLASH_ACE0_ATTR as FLASH_ACE2_ATTR;
pub use FLASH_ACE0_ATTR as FLASH_ACE3_ATTR;
#[doc = "Read-write, reset value `0`. Fields: [`R`](flash_ace0_addr::R), [`W`](flash_ace0_addr::W)."]
pub type FLASH_ACE0_ADDR = crate::Reg<flash_ace0_addr::FLASH_ACE0_ADDR_SPEC>;
#[doc = ""]
pub mod flash_ace0_addr;
pub use flash_ace0_addr as flash_ace1_addr;
pub use flash_ace0_addr as flash_ace2_addr;
pub use flash_ace0_addr as flash_ace3_addr;
pub use FLASH_ACE0_ADDR as FLASH_ACE1_ADDR;
pub use FLASH_ACE0_ADDR as FLASH_ACE2_ADDR;
pub use FLASH_ACE0_ADDR as FLASH_ACE3_ADDR;
#[doc = "Read-write, reset value `0x1000`. Fields: [`R`](flash_ace0_size::R), [`W`](flash_ace0_size::W)."]
pub type FLASH_ACE0_SIZE = crate::Reg<flash_ace0_size::FLASH_ACE0_SIZE_SPEC>;
#[doc = ""]
pub mod flash_ace0_size;
pub use flash_ace0_size as flash_ace1_size;
pub use flash_ace0_size as flash_ace2_size;
pub use flash_ace0_size as flash_ace3_size;
pub use FLASH_ACE0_SIZE as FLASH_ACE1_SIZE;
pub use FLASH_ACE0_SIZE as FLASH_ACE2_SIZE;
pub use FLASH_ACE0_SIZE as FLASH_ACE3_SIZE;
#[doc = "Read-write, reset value `0x07`. Fields: [`R`](sram_ace0_attr::R), [`W`](sram_ace0_attr::W)."]
pub type SRAM_ACE0_ATTR = crate::Reg<sram_ace0_attr::SRAM_ACE0_ATTR_SPEC>;
#[doc = ""]
pub mod sram_ace0_attr;
#[doc = "Read-write, reset value `0x07`. Fields: [`R`](sram_ace1_attr::R), [`W`](sram_ace1_attr::W)."]
pub type SRAM_ACE1_ATTR = crate::Reg<sram_ace1_attr::SRAM_ACE1_ATTR_SPEC>;
#[doc = ""]
pub mod sram_ace1_attr;
#[doc = "Read-write, reset value `0x07`. Fields: [`R`](sram_ace2_attr::R), [`W`](sram_ace2_attr::W)."]
pub type SRAM_ACE2_ATTR = crate::Reg<sram_ace2_attr::SRAM_ACE2_ATTR_SPEC>;
#[doc = ""]
pub mod sram_ace2_attr;
#[doc = "Read-write, reset value `0x07`. Fields: [`R`](sram_ace3_attr::R), [`W`](sram_ace3_attr::W)."]
pub type SRAM_ACE3_ATTR = crate::Reg<sram_ace3_attr::SRAM_ACE3_ATTR_SPEC>;
#[doc = ""]
pub mod sram_ace3_attr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sram_ace0_addr::R), [`W`](sram_ace0_addr::W)."]
pub type SRAM_ACE0_ADDR = crate::Reg<sram_ace0_addr::SRAM_ACE0_ADDR_SPEC>;
#[doc = ""]
pub mod sram_ace0_addr;
#[doc = "Read-write, reset value `0x1000_0000`. Fields: [`R`](sram_ace1_addr::R), [`W`](sram_ace1_addr::W)."]
pub type SRAM_ACE1_ADDR = crate::Reg<sram_ace1_addr::SRAM_ACE1_ADDR_SPEC>;
#[doc = ""]
pub mod sram_ace1_addr;
#[doc = "Read-write, reset value `0x2000_0000`. Fields: [`R`](sram_ace2_addr::R), [`W`](sram_ace2_addr::W)."]
pub type SRAM_ACE2_ADDR = crate::Reg<sram_ace2_addr::SRAM_ACE2_ADDR_SPEC>;
#[doc = ""]
pub mod sram_ace2_addr;
#[doc = "Read-write, reset value `0x3000_0000`. Fields: [`R`](sram_ace3_addr::R), [`W`](sram_ace3_addr::W)."]
pub type SRAM_ACE3_ADDR = crate::Reg<sram_ace3_addr::SRAM_ACE3_ADDR_SPEC>;
#[doc = ""]
pub mod sram_ace3_addr;
#[doc = "Read-write, reset value `0x1000`. Fields: [`R`](sram_ace0_size::R), [`W`](sram_ace0_size::W)."]
pub type SRAM_ACE0_SIZE = crate::Reg<sram_ace0_size::SRAM_ACE0_SIZE_SPEC>;
#[doc = ""]
pub mod sram_ace0_size;
#[doc = "Read-write, reset value `0x1000`. Fields: [`R`](sram_ace1_size::R), [`W`](sram_ace1_size::W)."]
pub type SRAM_ACE1_SIZE = crate::Reg<sram_ace1_size::SRAM_ACE1_SIZE_SPEC>;
#[doc = ""]
pub mod sram_ace1_size;
#[doc = "Read-write, reset value `0x1000`. Fields: [`R`](sram_ace2_size::R), [`W`](sram_ace2_size::W)."]
pub type SRAM_ACE2_SIZE = crate::Reg<sram_ace2_size::SRAM_ACE2_SIZE_SPEC>;
#[doc = ""]
pub mod sram_ace2_size;
#[doc = "Read-write, reset value `0x1000`. Fields: [`R`](sram_ace3_size::R), [`W`](sram_ace3_size::W)."]
pub type SRAM_ACE3_SIZE = crate::Reg<sram_ace3_size::SRAM_ACE3_SIZE_SPEC>;
#[doc = ""]
pub mod sram_ace3_size;
#[doc = "Read-write, reset value `0`. Fields: [`R`](spi_mem_pms_ctrl::R), [`W`](spi_mem_pms_ctrl::W)."]
pub type SPI_MEM_PMS_CTRL = crate::Reg<spi_mem_pms_ctrl::SPI_MEM_PMS_CTRL_SPEC>;
#[doc = ""]
pub mod spi_mem_pms_ctrl;
#[doc = "Read-only, reset value `0`. Fields: [`R`](spi_mem_reject_addr::R)."]
pub type SPI_MEM_REJECT_ADDR = crate::Reg<spi_mem_reject_addr::SPI_MEM_REJECT_ADDR_SPEC>;
#[doc = ""]
pub mod spi_mem_reject_addr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sdio_ctrl::R), [`W`](sdio_ctrl::W)."]
pub type SDIO_CTRL = crate::Reg<sdio_ctrl::SDIO_CTRL_SPEC>;
#[doc = ""]
pub mod sdio_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](redcy_sig0::R), [`W`](redcy_sig0::W)."]
pub type REDCY_SIG0 = crate::Reg<redcy_sig0::REDCY_SIG0_SPEC>;
#[doc = ""]
pub mod redcy_sig0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](redcy_sig1::R), [`W`](redcy_sig1::W)."]
pub type REDCY_SIG1 = crate::Reg<redcy_sig1::REDCY_SIG1_SPEC>;
#[doc = ""]
pub mod redcy_sig1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](wifi_bb_cfg::R), [`W`](wifi_bb_cfg::W)."]
pub type WIFI_BB_CFG = crate::Reg<wifi_bb_cfg::WIFI_BB_CFG_SPEC>;
#[doc = ""]
pub mod wifi_bb_cfg;
#[doc = "Read-write, reset value `0`. Fields: [`R`](wifi_bb_cfg_2::R), [`W`](wifi_bb_cfg_2::W)."]
pub type WIFI_BB_CFG_2 = crate::Reg<wifi_bb_cfg_2::WIFI_BB_CFG_2_SPEC>;
#[doc = ""]
pub mod wifi_bb_cfg_2;
#[doc = "Read-write, reset value `0xfffc_e030`. Fields: [`R`](wifi_clk_en::R), [`W`](wifi_clk_en::W)."]
pub type WIFI_CLK_EN = crate::Reg<wifi_clk_en::WIFI_CLK_EN_SPEC>;
#[doc = ""]
pub mod wifi_clk_en;
#[doc = "Read-write, reset value `0xfffc_e030`. Fields: [`R`](wifi_rst_en::R), [`W`](wifi_rst_en::W)."]
pub type WIFI_RST_EN = crate::Reg<wifi_rst_en::WIFI_RST_EN_SPEC>;
#[doc = ""]
pub mod wifi_rst_en;
#[doc = "Read-write, reset value `0x15`. Fields: [`R`](front_end_mem_pd::R), [`W`](front_end_mem_pd::W)."]
pub type FRONT_END_MEM_PD = crate::Reg<front_end_mem_pd::FRONT_END_MEM_PD_SPEC>;
#[doc = ""]
pub mod front_end_mem_pd;
pub use crate::aes::{date, DATE};
