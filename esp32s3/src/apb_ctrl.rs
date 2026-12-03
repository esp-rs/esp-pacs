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
    #[doc = "0x00 - ******* Description ***********"]
    #[inline(always)]
    pub const fn sysclk_conf(self) -> SYSCLK_CONF {
        unsafe { <SYSCLK_CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - ******* Description ***********"]
    #[inline(always)]
    pub const fn tick_conf(self) -> TICK_CONF {
        unsafe { <TICK_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - ******* Description ***********"]
    #[inline(always)]
    pub const fn clk_out_en(self) -> CLK_OUT_EN {
        unsafe { <CLK_OUT_EN>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - ******* Description ***********"]
    #[inline(always)]
    pub const fn wifi_bb_cfg(self) -> WIFI_BB_CFG {
        unsafe { <WIFI_BB_CFG>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - ******* Description ***********"]
    #[inline(always)]
    pub const fn wifi_bb_cfg_2(self) -> WIFI_BB_CFG_2 {
        unsafe { <WIFI_BB_CFG_2>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - ******* Description ***********"]
    #[inline(always)]
    pub const fn wifi_clk_en(self) -> WIFI_CLK_EN {
        unsafe { <WIFI_CLK_EN>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - ******* Description ***********"]
    #[inline(always)]
    pub const fn wifi_rst_en(self) -> WIFI_RST_EN {
        unsafe { <WIFI_RST_EN>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - ******* Description ***********"]
    #[inline(always)]
    pub const fn host_inf_sel(self) -> HOST_INF_SEL {
        unsafe { <HOST_INF_SEL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - ******* Description ***********"]
    #[inline(always)]
    pub const fn ext_mem_pms_lock(self) -> EXT_MEM_PMS_LOCK {
        unsafe { <EXT_MEM_PMS_LOCK>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - ******* Description ***********"]
    #[inline(always)]
    pub const fn ext_mem_writeback_bypass(self) -> EXT_MEM_WRITEBACK_BYPASS {
        unsafe { <EXT_MEM_WRITEBACK_BYPASS>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - ******* Description ***********"]
    #[inline(always)]
    pub const fn flash_ace0_attr(self) -> FLASH_ACE0_ATTR {
        unsafe { <FLASH_ACE0_ATTR>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - ******* Description ***********"]
    #[inline(always)]
    pub const fn flash_ace1_attr(self) -> FLASH_ACE1_ATTR {
        unsafe { <FLASH_ACE1_ATTR>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - ******* Description ***********"]
    #[inline(always)]
    pub const fn flash_ace2_attr(self) -> FLASH_ACE2_ATTR {
        unsafe { <FLASH_ACE2_ATTR>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - ******* Description ***********"]
    #[inline(always)]
    pub const fn flash_ace3_attr(self) -> FLASH_ACE3_ATTR {
        unsafe { <FLASH_ACE3_ATTR>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - ******* Description ***********"]
    #[inline(always)]
    pub const fn flash_ace0_addr(self) -> FLASH_ACE0_ADDR {
        unsafe { <FLASH_ACE0_ADDR>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - ******* Description ***********"]
    #[inline(always)]
    pub const fn flash_ace1_addr(self) -> FLASH_ACE1_ADDR {
        unsafe { <FLASH_ACE1_ADDR>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - ******* Description ***********"]
    #[inline(always)]
    pub const fn flash_ace2_addr(self) -> FLASH_ACE2_ADDR {
        unsafe { <FLASH_ACE2_ADDR>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - ******* Description ***********"]
    #[inline(always)]
    pub const fn flash_ace3_addr(self) -> FLASH_ACE3_ADDR {
        unsafe { <FLASH_ACE3_ADDR>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - ******* Description ***********"]
    #[inline(always)]
    pub const fn flash_ace0_size(self) -> FLASH_ACE0_SIZE {
        unsafe { <FLASH_ACE0_SIZE>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - ******* Description ***********"]
    #[inline(always)]
    pub const fn flash_ace1_size(self) -> FLASH_ACE1_SIZE {
        unsafe { <FLASH_ACE1_SIZE>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - ******* Description ***********"]
    #[inline(always)]
    pub const fn flash_ace2_size(self) -> FLASH_ACE2_SIZE {
        unsafe { <FLASH_ACE2_SIZE>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - ******* Description ***********"]
    #[inline(always)]
    pub const fn flash_ace3_size(self) -> FLASH_ACE3_SIZE {
        unsafe { <FLASH_ACE3_SIZE>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - ******* Description ***********"]
    #[inline(always)]
    pub const fn sram_ace0_attr(self) -> SRAM_ACE0_ATTR {
        unsafe { <SRAM_ACE0_ATTR>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - ******* Description ***********"]
    #[inline(always)]
    pub const fn sram_ace1_attr(self) -> SRAM_ACE1_ATTR {
        unsafe { <SRAM_ACE1_ATTR>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - ******* Description ***********"]
    #[inline(always)]
    pub const fn sram_ace2_attr(self) -> SRAM_ACE2_ATTR {
        unsafe { <SRAM_ACE2_ATTR>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - ******* Description ***********"]
    #[inline(always)]
    pub const fn sram_ace3_attr(self) -> SRAM_ACE3_ATTR {
        unsafe { <SRAM_ACE3_ATTR>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - ******* Description ***********"]
    #[inline(always)]
    pub const fn sram_ace0_addr(self) -> SRAM_ACE0_ADDR {
        unsafe { <SRAM_ACE0_ADDR>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - ******* Description ***********"]
    #[inline(always)]
    pub const fn sram_ace1_addr(self) -> SRAM_ACE1_ADDR {
        unsafe { <SRAM_ACE1_ADDR>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - ******* Description ***********"]
    #[inline(always)]
    pub const fn sram_ace2_addr(self) -> SRAM_ACE2_ADDR {
        unsafe { <SRAM_ACE2_ADDR>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - ******* Description ***********"]
    #[inline(always)]
    pub const fn sram_ace3_addr(self) -> SRAM_ACE3_ADDR {
        unsafe { <SRAM_ACE3_ADDR>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - ******* Description ***********"]
    #[inline(always)]
    pub const fn sram_ace0_size(self) -> SRAM_ACE0_SIZE {
        unsafe { <SRAM_ACE0_SIZE>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - ******* Description ***********"]
    #[inline(always)]
    pub const fn sram_ace1_size(self) -> SRAM_ACE1_SIZE {
        unsafe { <SRAM_ACE1_SIZE>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - ******* Description ***********"]
    #[inline(always)]
    pub const fn sram_ace2_size(self) -> SRAM_ACE2_SIZE {
        unsafe { <SRAM_ACE2_SIZE>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - ******* Description ***********"]
    #[inline(always)]
    pub const fn sram_ace3_size(self) -> SRAM_ACE3_SIZE {
        unsafe { <SRAM_ACE3_SIZE>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - ******* Description ***********"]
    #[inline(always)]
    pub const fn spi_mem_pms_ctrl(self) -> SPI_MEM_PMS_CTRL {
        unsafe { <SPI_MEM_PMS_CTRL>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - ******* Description ***********"]
    #[inline(always)]
    pub const fn spi_mem_reject_addr(self) -> SPI_MEM_REJECT_ADDR {
        unsafe { <SPI_MEM_REJECT_ADDR>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - ******* Description ***********"]
    #[inline(always)]
    pub const fn sdio_ctrl(self) -> SDIO_CTRL {
        unsafe { <SDIO_CTRL>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - ******* Description ***********"]
    #[inline(always)]
    pub const fn redcy_sig0(self) -> REDCY_SIG0 {
        unsafe { <REDCY_SIG0>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - ******* Description ***********"]
    #[inline(always)]
    pub const fn redcy_sig1(self) -> REDCY_SIG1 {
        unsafe { <REDCY_SIG1>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - ******* Description ***********"]
    #[inline(always)]
    pub const fn front_end_mem_pd(self) -> FRONT_END_MEM_PD {
        unsafe { <FRONT_END_MEM_PD>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - ******* Description ***********"]
    #[inline(always)]
    pub const fn spi_mem_ecc_ctrl(self) -> SPI_MEM_ECC_CTRL {
        unsafe { <SPI_MEM_ECC_CTRL>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa8 - ******* Description ***********"]
    #[inline(always)]
    pub const fn clkgate_force_on(self) -> CLKGATE_FORCE_ON {
        unsafe { <CLKGATE_FORCE_ON>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - ******* Description ***********"]
    #[inline(always)]
    pub const fn mem_power_down(self) -> MEM_POWER_DOWN {
        unsafe { <MEM_POWER_DOWN>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - ******* Description ***********"]
    #[inline(always)]
    pub const fn mem_power_up(self) -> MEM_POWER_UP {
        unsafe { <MEM_POWER_UP>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - ******* Description ***********"]
    #[inline(always)]
    pub const fn retention_ctrl(self) -> RETENTION_CTRL {
        unsafe { <RETENTION_CTRL>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - ******* Description ***********"]
    #[inline(always)]
    pub const fn retention_ctrl1(self) -> RETENTION_CTRL1 {
        unsafe { <RETENTION_CTRL1>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - ******* Description ***********"]
    #[inline(always)]
    pub const fn retention_ctrl2(self) -> RETENTION_CTRL2 {
        unsafe { <RETENTION_CTRL2>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - ******* Description ***********"]
    #[inline(always)]
    pub const fn retention_ctrl3(self) -> RETENTION_CTRL3 {
        unsafe { <RETENTION_CTRL3>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - ******* Description ***********"]
    #[inline(always)]
    pub const fn retention_ctrl4(self) -> RETENTION_CTRL4 {
        unsafe { <RETENTION_CTRL4>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - ******* Description ***********"]
    #[inline(always)]
    pub const fn retention_ctrl5(self) -> RETENTION_CTRL5 {
        unsafe { <RETENTION_CTRL5>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0x3fc - ******* Description ***********"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "******* Description ***********\n\nRead-write, reset value `0x01`. Fields: [`R`](sysclk_conf::R), [`W`](sysclk_conf::W)."]
pub type SYSCLK_CONF = crate::Reg<sysclk_conf::SYSCLK_CONF_SPEC>;
#[doc = "******* Description ***********"]
pub mod sysclk_conf;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x0001_0727`. Fields: [`R`](tick_conf::R), [`W`](tick_conf::W)."]
pub type TICK_CONF = crate::Reg<tick_conf::TICK_CONF_SPEC>;
#[doc = "******* Description ***********"]
pub mod tick_conf;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x07ff`. Fields: [`R`](clk_out_en::R), [`W`](clk_out_en::W)."]
pub type CLK_OUT_EN = crate::Reg<clk_out_en::CLK_OUT_EN_SPEC>;
#[doc = "******* Description ***********"]
pub mod clk_out_en;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](wifi_bb_cfg::R), [`W`](wifi_bb_cfg::W)."]
pub type WIFI_BB_CFG = crate::Reg<wifi_bb_cfg::WIFI_BB_CFG_SPEC>;
#[doc = "******* Description ***********"]
pub mod wifi_bb_cfg;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](wifi_bb_cfg_2::R), [`W`](wifi_bb_cfg_2::W)."]
pub type WIFI_BB_CFG_2 = crate::Reg<wifi_bb_cfg_2::WIFI_BB_CFG_2_SPEC>;
#[doc = "******* Description ***********"]
pub mod wifi_bb_cfg_2;
#[doc = "******* Description ***********\n\nRead-write, reset value `0xfffc_e030`. Fields: [`R`](wifi_clk_en::R), [`W`](wifi_clk_en::W)."]
pub type WIFI_CLK_EN = crate::Reg<wifi_clk_en::WIFI_CLK_EN_SPEC>;
#[doc = "******* Description ***********"]
pub mod wifi_clk_en;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](wifi_rst_en::R), [`W`](wifi_rst_en::W)."]
pub type WIFI_RST_EN = crate::Reg<wifi_rst_en::WIFI_RST_EN_SPEC>;
#[doc = "******* Description ***********"]
pub mod wifi_rst_en;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](host_inf_sel::R), [`W`](host_inf_sel::W)."]
pub type HOST_INF_SEL = crate::Reg<host_inf_sel::HOST_INF_SEL_SPEC>;
#[doc = "******* Description ***********"]
pub mod host_inf_sel;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](ext_mem_pms_lock::R), [`W`](ext_mem_pms_lock::W)."]
pub type EXT_MEM_PMS_LOCK = crate::Reg<ext_mem_pms_lock::EXT_MEM_PMS_LOCK_SPEC>;
#[doc = "******* Description ***********"]
pub mod ext_mem_pms_lock;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](ext_mem_writeback_bypass::R), [`W`](ext_mem_writeback_bypass::W)."]
pub type EXT_MEM_WRITEBACK_BYPASS =
    crate::Reg<ext_mem_writeback_bypass::EXT_MEM_WRITEBACK_BYPASS_SPEC>;
#[doc = "******* Description ***********"]
pub mod ext_mem_writeback_bypass;
#[doc = "******* Description ***********\n\nRead-write, reset value `0xff`. Fields: [`R`](flash_ace0_attr::R), [`W`](flash_ace0_attr::W)."]
pub type FLASH_ACE0_ATTR = crate::Reg<flash_ace0_attr::FLASH_ACE0_ATTR_SPEC>;
#[doc = "******* Description ***********"]
pub mod flash_ace0_attr;
pub use flash_ace0_attr as flash_ace1_attr;
pub use flash_ace0_attr as flash_ace2_attr;
pub use flash_ace0_attr as flash_ace3_attr;
pub use FLASH_ACE0_ATTR as FLASH_ACE1_ATTR;
pub use FLASH_ACE0_ATTR as FLASH_ACE2_ATTR;
pub use FLASH_ACE0_ATTR as FLASH_ACE3_ATTR;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](flash_ace0_addr::R), [`W`](flash_ace0_addr::W)."]
pub type FLASH_ACE0_ADDR = crate::Reg<flash_ace0_addr::FLASH_ACE0_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod flash_ace0_addr;
pub use flash_ace0_addr as flash_ace1_addr;
pub use flash_ace0_addr as flash_ace2_addr;
pub use flash_ace0_addr as flash_ace3_addr;
pub use FLASH_ACE0_ADDR as FLASH_ACE1_ADDR;
pub use FLASH_ACE0_ADDR as FLASH_ACE2_ADDR;
pub use FLASH_ACE0_ADDR as FLASH_ACE3_ADDR;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x1000`. Fields: [`R`](flash_ace0_size::R), [`W`](flash_ace0_size::W)."]
pub type FLASH_ACE0_SIZE = crate::Reg<flash_ace0_size::FLASH_ACE0_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod flash_ace0_size;
pub use flash_ace0_size as flash_ace1_size;
pub use flash_ace0_size as flash_ace2_size;
pub use flash_ace0_size as flash_ace3_size;
pub use FLASH_ACE0_SIZE as FLASH_ACE1_SIZE;
pub use FLASH_ACE0_SIZE as FLASH_ACE2_SIZE;
pub use FLASH_ACE0_SIZE as FLASH_ACE3_SIZE;
#[doc = "******* Description ***********\n\nRead-write, reset value `0xff`. Fields: [`R`](sram_ace0_attr::R), [`W`](sram_ace0_attr::W)."]
pub type SRAM_ACE0_ATTR = crate::Reg<sram_ace0_attr::SRAM_ACE0_ATTR_SPEC>;
#[doc = "******* Description ***********"]
pub mod sram_ace0_attr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0xff`. Fields: [`R`](sram_ace1_attr::R), [`W`](sram_ace1_attr::W)."]
pub type SRAM_ACE1_ATTR = crate::Reg<sram_ace1_attr::SRAM_ACE1_ATTR_SPEC>;
#[doc = "******* Description ***********"]
pub mod sram_ace1_attr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0xff`. Fields: [`R`](sram_ace2_attr::R), [`W`](sram_ace2_attr::W)."]
pub type SRAM_ACE2_ATTR = crate::Reg<sram_ace2_attr::SRAM_ACE2_ATTR_SPEC>;
#[doc = "******* Description ***********"]
pub mod sram_ace2_attr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0xff`. Fields: [`R`](sram_ace3_attr::R), [`W`](sram_ace3_attr::W)."]
pub type SRAM_ACE3_ATTR = crate::Reg<sram_ace3_attr::SRAM_ACE3_ATTR_SPEC>;
#[doc = "******* Description ***********"]
pub mod sram_ace3_attr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](sram_ace0_addr::R), [`W`](sram_ace0_addr::W)."]
pub type SRAM_ACE0_ADDR = crate::Reg<sram_ace0_addr::SRAM_ACE0_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod sram_ace0_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x1000_0000`. Fields: [`R`](sram_ace1_addr::R), [`W`](sram_ace1_addr::W)."]
pub type SRAM_ACE1_ADDR = crate::Reg<sram_ace1_addr::SRAM_ACE1_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod sram_ace1_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x2000_0000`. Fields: [`R`](sram_ace2_addr::R), [`W`](sram_ace2_addr::W)."]
pub type SRAM_ACE2_ADDR = crate::Reg<sram_ace2_addr::SRAM_ACE2_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod sram_ace2_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x3000_0000`. Fields: [`R`](sram_ace3_addr::R), [`W`](sram_ace3_addr::W)."]
pub type SRAM_ACE3_ADDR = crate::Reg<sram_ace3_addr::SRAM_ACE3_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod sram_ace3_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x1000`. Fields: [`R`](sram_ace0_size::R), [`W`](sram_ace0_size::W)."]
pub type SRAM_ACE0_SIZE = crate::Reg<sram_ace0_size::SRAM_ACE0_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod sram_ace0_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x1000`. Fields: [`R`](sram_ace1_size::R), [`W`](sram_ace1_size::W)."]
pub type SRAM_ACE1_SIZE = crate::Reg<sram_ace1_size::SRAM_ACE1_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod sram_ace1_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x1000`. Fields: [`R`](sram_ace2_size::R), [`W`](sram_ace2_size::W)."]
pub type SRAM_ACE2_SIZE = crate::Reg<sram_ace2_size::SRAM_ACE2_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod sram_ace2_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x1000`. Fields: [`R`](sram_ace3_size::R), [`W`](sram_ace3_size::W)."]
pub type SRAM_ACE3_SIZE = crate::Reg<sram_ace3_size::SRAM_ACE3_SIZE_SPEC>;
#[doc = "******* Description ***********"]
pub mod sram_ace3_size;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](spi_mem_pms_ctrl::R), [`W`](spi_mem_pms_ctrl::W)."]
pub type SPI_MEM_PMS_CTRL = crate::Reg<spi_mem_pms_ctrl::SPI_MEM_PMS_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod spi_mem_pms_ctrl;
#[doc = "******* Description ***********\n\nRead-only, reset value `0`. Fields: [`R`](spi_mem_reject_addr::R)."]
pub type SPI_MEM_REJECT_ADDR = crate::Reg<spi_mem_reject_addr::SPI_MEM_REJECT_ADDR_SPEC>;
#[doc = "******* Description ***********"]
pub mod spi_mem_reject_addr;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](sdio_ctrl::R), [`W`](sdio_ctrl::W)."]
pub type SDIO_CTRL = crate::Reg<sdio_ctrl::SDIO_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod sdio_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](redcy_sig0::R), [`W`](redcy_sig0::W)."]
pub type REDCY_SIG0 = crate::Reg<redcy_sig0::REDCY_SIG0_SPEC>;
#[doc = "******* Description ***********"]
pub mod redcy_sig0;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](redcy_sig1::R), [`W`](redcy_sig1::W)."]
pub type REDCY_SIG1 = crate::Reg<redcy_sig1::REDCY_SIG1_SPEC>;
#[doc = "******* Description ***********"]
pub mod redcy_sig1;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x55`. Fields: [`R`](front_end_mem_pd::R), [`W`](front_end_mem_pd::W)."]
pub type FRONT_END_MEM_PD = crate::Reg<front_end_mem_pd::FRONT_END_MEM_PD_SPEC>;
#[doc = "******* Description ***********"]
pub mod front_end_mem_pd;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x0020_0000`. Fields: [`R`](spi_mem_ecc_ctrl::R), [`W`](spi_mem_ecc_ctrl::W)."]
pub type SPI_MEM_ECC_CTRL = crate::Reg<spi_mem_ecc_ctrl::SPI_MEM_ECC_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod spi_mem_ecc_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x3fff`. Fields: [`R`](clkgate_force_on::R), [`W`](clkgate_force_on::W)."]
pub type CLKGATE_FORCE_ON = crate::Reg<clkgate_force_on::CLKGATE_FORCE_ON_SPEC>;
#[doc = "******* Description ***********"]
pub mod clkgate_force_on;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](mem_power_down::R), [`W`](mem_power_down::W)."]
pub type MEM_POWER_DOWN = crate::Reg<mem_power_down::MEM_POWER_DOWN_SPEC>;
#[doc = "******* Description ***********"]
pub mod mem_power_down;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x3fff`. Fields: [`R`](mem_power_up::R), [`W`](mem_power_up::W)."]
pub type MEM_POWER_UP = crate::Reg<mem_power_up::MEM_POWER_UP_SPEC>;
#[doc = "******* Description ***********"]
pub mod mem_power_up;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](retention_ctrl::R), [`W`](retention_ctrl::W)."]
pub type RETENTION_CTRL = crate::Reg<retention_ctrl::RETENTION_CTRL_SPEC>;
#[doc = "******* Description ***********"]
pub mod retention_ctrl;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](retention_ctrl1::R), [`W`](retention_ctrl1::W)."]
pub type RETENTION_CTRL1 = crate::Reg<retention_ctrl1::RETENTION_CTRL1_SPEC>;
#[doc = "******* Description ***********"]
pub mod retention_ctrl1;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x001f_eff0`. Fields: [`R`](retention_ctrl2::R), [`W`](retention_ctrl2::W)."]
pub type RETENTION_CTRL2 = crate::Reg<retention_ctrl2::RETENTION_CTRL2_SPEC>;
#[doc = "******* Description ***********"]
pub mod retention_ctrl2;
#[doc = "******* Description ***********\n\nRead-write, reset value `0x003f_fff0`. Fields: [`R`](retention_ctrl3::R), [`W`](retention_ctrl3::W)."]
pub type RETENTION_CTRL3 = crate::Reg<retention_ctrl3::RETENTION_CTRL3_SPEC>;
#[doc = "******* Description ***********"]
pub mod retention_ctrl3;
#[doc = "******* Description ***********\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](retention_ctrl4::R), [`W`](retention_ctrl4::W)."]
pub type RETENTION_CTRL4 = crate::Reg<retention_ctrl4::RETENTION_CTRL4_SPEC>;
#[doc = "******* Description ***********"]
pub mod retention_ctrl4;
#[doc = "******* Description ***********\n\nRead-write, reset value `0`. Fields: [`R`](retention_ctrl5::R), [`W`](retention_ctrl5::W)."]
pub type RETENTION_CTRL5 = crate::Reg<retention_ctrl5::RETENTION_CTRL5_SPEC>;
#[doc = "******* Description ***********"]
pub mod retention_ctrl5;
pub use crate::aes::{date, DATE};
