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
    #[doc = "0x00 - APB_CTRL_SYSCLK_CONF_REG"]
    #[inline(always)]
    pub const fn sysclk_conf(self) -> SYSCLK_CONF {
        unsafe { <SYSCLK_CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - APB_CTRL_TICK_CONF_REG"]
    #[inline(always)]
    pub const fn tick_conf(self) -> TICK_CONF {
        unsafe { <TICK_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - APB_CTRL_CLK_OUT_EN_REG"]
    #[inline(always)]
    pub const fn clk_out_en(self) -> CLK_OUT_EN {
        unsafe { <CLK_OUT_EN>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - APB_CTRL_WIFI_BB_CFG_REG"]
    #[inline(always)]
    pub const fn wifi_bb_cfg(self) -> WIFI_BB_CFG {
        unsafe { <WIFI_BB_CFG>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - APB_CTRL_WIFI_BB_CFG_2_REG"]
    #[inline(always)]
    pub const fn wifi_bb_cfg_2(self) -> WIFI_BB_CFG_2 {
        unsafe { <WIFI_BB_CFG_2>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - APB_CTRL_WIFI_CLK_EN_REG"]
    #[inline(always)]
    pub const fn wifi_clk_en(self) -> WIFI_CLK_EN {
        unsafe { <WIFI_CLK_EN>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - APB_CTRL_WIFI_RST_EN_REG"]
    #[inline(always)]
    pub const fn wifi_rst_en(self) -> WIFI_RST_EN {
        unsafe { <WIFI_RST_EN>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - APB_CTRL_HOST_INF_SEL_REG"]
    #[inline(always)]
    pub const fn host_inf_sel(self) -> HOST_INF_SEL {
        unsafe { <HOST_INF_SEL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - APB_CTRL_EXT_MEM_PMS_LOCK_REG"]
    #[inline(always)]
    pub const fn ext_mem_pms_lock(self) -> EXT_MEM_PMS_LOCK {
        unsafe { <EXT_MEM_PMS_LOCK>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x28 - APB_CTRL_FLASH_ACE0_ATTR_REG"]
    #[inline(always)]
    pub const fn flash_ace0_attr(self) -> FLASH_ACE0_ATTR {
        unsafe { <FLASH_ACE0_ATTR>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - APB_CTRL_FLASH_ACE1_ATTR_REG"]
    #[inline(always)]
    pub const fn flash_ace1_attr(self) -> FLASH_ACE1_ATTR {
        unsafe { <FLASH_ACE1_ATTR>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - APB_CTRL_FLASH_ACE2_ATTR_REG"]
    #[inline(always)]
    pub const fn flash_ace2_attr(self) -> FLASH_ACE2_ATTR {
        unsafe { <FLASH_ACE2_ATTR>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - APB_CTRL_FLASH_ACE3_ATTR_REG"]
    #[inline(always)]
    pub const fn flash_ace3_attr(self) -> FLASH_ACE3_ATTR {
        unsafe { <FLASH_ACE3_ATTR>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - APB_CTRL_FLASH_ACE0_ADDR_REG"]
    #[inline(always)]
    pub const fn flash_ace0_addr(self) -> FLASH_ACE0_ADDR {
        unsafe { <FLASH_ACE0_ADDR>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - APB_CTRL_FLASH_ACE1_ADDR_REG"]
    #[inline(always)]
    pub const fn flash_ace1_addr(self) -> FLASH_ACE1_ADDR {
        unsafe { <FLASH_ACE1_ADDR>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - APB_CTRL_FLASH_ACE2_ADDR_REG"]
    #[inline(always)]
    pub const fn flash_ace2_addr(self) -> FLASH_ACE2_ADDR {
        unsafe { <FLASH_ACE2_ADDR>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - APB_CTRL_FLASH_ACE3_ADDR_REG"]
    #[inline(always)]
    pub const fn flash_ace3_addr(self) -> FLASH_ACE3_ADDR {
        unsafe { <FLASH_ACE3_ADDR>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - APB_CTRL_FLASH_ACE0_SIZE_REG"]
    #[inline(always)]
    pub const fn flash_ace0_size(self) -> FLASH_ACE0_SIZE {
        unsafe { <FLASH_ACE0_SIZE>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - APB_CTRL_FLASH_ACE1_SIZE_REG"]
    #[inline(always)]
    pub const fn flash_ace1_size(self) -> FLASH_ACE1_SIZE {
        unsafe { <FLASH_ACE1_SIZE>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - APB_CTRL_FLASH_ACE2_SIZE_REG"]
    #[inline(always)]
    pub const fn flash_ace2_size(self) -> FLASH_ACE2_SIZE {
        unsafe { <FLASH_ACE2_SIZE>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - APB_CTRL_FLASH_ACE3_SIZE_REG"]
    #[inline(always)]
    pub const fn flash_ace3_size(self) -> FLASH_ACE3_SIZE {
        unsafe { <FLASH_ACE3_SIZE>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x88 - APB_CTRL_SPI_MEM_PMS_CTRL_REG"]
    #[inline(always)]
    pub const fn spi_mem_pms_ctrl(self) -> SPI_MEM_PMS_CTRL {
        unsafe { <SPI_MEM_PMS_CTRL>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - APB_CTRL_SPI_MEM_REJECT_ADDR_REG"]
    #[inline(always)]
    pub const fn spi_mem_reject_addr(self) -> SPI_MEM_REJECT_ADDR {
        unsafe { <SPI_MEM_REJECT_ADDR>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - APB_CTRL_SDIO_CTRL_REG"]
    #[inline(always)]
    pub const fn sdio_ctrl(self) -> SDIO_CTRL {
        unsafe { <SDIO_CTRL>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - APB_CTRL_REDCY_SIG0_REG_REG"]
    #[inline(always)]
    pub const fn redcy_sig0(self) -> REDCY_SIG0 {
        unsafe { <REDCY_SIG0>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - APB_CTRL_REDCY_SIG1_REG_REG"]
    #[inline(always)]
    pub const fn redcy_sig1(self) -> REDCY_SIG1 {
        unsafe { <REDCY_SIG1>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - APB_CTRL_FRONT_END_MEM_PD_REG"]
    #[inline(always)]
    pub const fn front_end_mem_pd(self) -> FRONT_END_MEM_PD {
        unsafe { <FRONT_END_MEM_PD>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - APB_CTRL_RETENTION_CTRL_REG"]
    #[inline(always)]
    pub const fn retention_ctrl(self) -> RETENTION_CTRL {
        unsafe { <RETENTION_CTRL>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - Memory power configuration registers"]
    #[inline(always)]
    pub const fn clkgate_force_on(self) -> CLKGATE_FORCE_ON {
        unsafe { <CLKGATE_FORCE_ON>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - Memory power configuration registers"]
    #[inline(always)]
    pub const fn mem_power_down(self) -> MEM_POWER_DOWN {
        unsafe { <MEM_POWER_DOWN>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - Memory power configuration registers"]
    #[inline(always)]
    pub const fn mem_power_up(self) -> MEM_POWER_UP {
        unsafe { <MEM_POWER_UP>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - APB_CTRL_RND_DATA_REG"]
    #[inline(always)]
    pub const fn rnd_data(self) -> RND_DATA {
        unsafe { <RND_DATA>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - APB_CTRL_PERI_BACKUP_CONFIG_REG_REG"]
    #[inline(always)]
    pub const fn peri_backup_config(self) -> PERI_BACKUP_CONFIG {
        unsafe { <PERI_BACKUP_CONFIG>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - APB_CTRL_PERI_BACKUP_APB_ADDR_REG_REG"]
    #[inline(always)]
    pub const fn peri_backup_apb_addr(self) -> PERI_BACKUP_APB_ADDR {
        unsafe { <PERI_BACKUP_APB_ADDR>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - APB_CTRL_PERI_BACKUP_MEM_ADDR_REG_REG"]
    #[inline(always)]
    pub const fn peri_backup_mem_addr(self) -> PERI_BACKUP_MEM_ADDR {
        unsafe { <PERI_BACKUP_MEM_ADDR>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - APB_CTRL_PERI_BACKUP_INT_RAW_REG"]
    #[inline(always)]
    pub const fn peri_backup_int_raw(self) -> PERI_BACKUP_INT_RAW {
        unsafe { <PERI_BACKUP_INT_RAW>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - APB_CTRL_PERI_BACKUP_INT_ST_REG"]
    #[inline(always)]
    pub const fn peri_backup_int_st(self) -> PERI_BACKUP_INT_ST {
        unsafe { <PERI_BACKUP_INT_ST>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - APB_CTRL_PERI_BACKUP_INT_ENA_REG"]
    #[inline(always)]
    pub const fn peri_backup_int_ena(self) -> PERI_BACKUP_INT_ENA {
        unsafe { <PERI_BACKUP_INT_ENA>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xd0 - APB_CTRL_PERI_BACKUP_INT_CLR_REG"]
    #[inline(always)]
    pub const fn peri_backup_int_clr(self) -> PERI_BACKUP_INT_CLR {
        unsafe { <PERI_BACKUP_INT_CLR>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0x3fc - APB_CTRL_DATE_REG"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "APB_CTRL_SYSCLK_CONF_REG\n\nRead-write, reset value `0x01`. Fields: [`R`](sysclk_conf::R), [`W`](sysclk_conf::W)."]
pub type SYSCLK_CONF = crate::Reg<sysclk_conf::SYSCLK_CONF_SPEC>;
#[doc = "APB_CTRL_SYSCLK_CONF_REG"]
pub mod sysclk_conf;
#[doc = "APB_CTRL_TICK_CONF_REG\n\nRead-write, reset value `0x0001_0727`. Fields: [`R`](tick_conf::R), [`W`](tick_conf::W)."]
pub type TICK_CONF = crate::Reg<tick_conf::TICK_CONF_SPEC>;
#[doc = "APB_CTRL_TICK_CONF_REG"]
pub mod tick_conf;
#[doc = "APB_CTRL_CLK_OUT_EN_REG\n\nRead-write, reset value `0x07ff`. Fields: [`R`](clk_out_en::R), [`W`](clk_out_en::W)."]
pub type CLK_OUT_EN = crate::Reg<clk_out_en::CLK_OUT_EN_SPEC>;
#[doc = "APB_CTRL_CLK_OUT_EN_REG"]
pub mod clk_out_en;
#[doc = "APB_CTRL_WIFI_BB_CFG_REG\n\nRead-write, reset value `0`. Fields: [`R`](wifi_bb_cfg::R), [`W`](wifi_bb_cfg::W)."]
pub type WIFI_BB_CFG = crate::Reg<wifi_bb_cfg::WIFI_BB_CFG_SPEC>;
#[doc = "APB_CTRL_WIFI_BB_CFG_REG"]
pub mod wifi_bb_cfg;
#[doc = "APB_CTRL_WIFI_BB_CFG_2_REG\n\nRead-write, reset value `0`. Fields: [`R`](wifi_bb_cfg_2::R), [`W`](wifi_bb_cfg_2::W)."]
pub type WIFI_BB_CFG_2 = crate::Reg<wifi_bb_cfg_2::WIFI_BB_CFG_2_SPEC>;
#[doc = "APB_CTRL_WIFI_BB_CFG_2_REG"]
pub mod wifi_bb_cfg_2;
#[doc = "APB_CTRL_WIFI_CLK_EN_REG\n\nRead-write, reset value `0xfffc_e030`. Fields: [`R`](wifi_clk_en::R), [`W`](wifi_clk_en::W)."]
pub type WIFI_CLK_EN = crate::Reg<wifi_clk_en::WIFI_CLK_EN_SPEC>;
#[doc = "APB_CTRL_WIFI_CLK_EN_REG"]
pub mod wifi_clk_en;
#[doc = "APB_CTRL_WIFI_RST_EN_REG\n\nRead-write, reset value `0`. Fields: [`R`](wifi_rst_en::R), [`W`](wifi_rst_en::W)."]
pub type WIFI_RST_EN = crate::Reg<wifi_rst_en::WIFI_RST_EN_SPEC>;
#[doc = "APB_CTRL_WIFI_RST_EN_REG"]
pub mod wifi_rst_en;
#[doc = "APB_CTRL_HOST_INF_SEL_REG\n\nRead-write, reset value `0`. Fields: [`R`](host_inf_sel::R), [`W`](host_inf_sel::W)."]
pub type HOST_INF_SEL = crate::Reg<host_inf_sel::HOST_INF_SEL_SPEC>;
#[doc = "APB_CTRL_HOST_INF_SEL_REG"]
pub mod host_inf_sel;
#[doc = "APB_CTRL_EXT_MEM_PMS_LOCK_REG\n\nRead-write, reset value `0`. Fields: [`R`](ext_mem_pms_lock::R), [`W`](ext_mem_pms_lock::W)."]
pub type EXT_MEM_PMS_LOCK = crate::Reg<ext_mem_pms_lock::EXT_MEM_PMS_LOCK_SPEC>;
#[doc = "APB_CTRL_EXT_MEM_PMS_LOCK_REG"]
pub mod ext_mem_pms_lock;
#[doc = "APB_CTRL_FLASH_ACE0_ATTR_REG\n\nRead-write, reset value `0x03`. Fields: [`R`](flash_ace0_attr::R), [`W`](flash_ace0_attr::W)."]
pub type FLASH_ACE0_ATTR = crate::Reg<flash_ace0_attr::FLASH_ACE0_ATTR_SPEC>;
#[doc = "APB_CTRL_FLASH_ACE0_ATTR_REG"]
pub mod flash_ace0_attr;
pub use flash_ace0_attr as flash_ace1_attr;
pub use flash_ace0_attr as flash_ace2_attr;
pub use flash_ace0_attr as flash_ace3_attr;
pub use FLASH_ACE0_ATTR as FLASH_ACE1_ATTR;
pub use FLASH_ACE0_ATTR as FLASH_ACE2_ATTR;
pub use FLASH_ACE0_ATTR as FLASH_ACE3_ATTR;
#[doc = "APB_CTRL_FLASH_ACE0_ADDR_REG\n\nRead-write, reset value `0`. Fields: [`R`](flash_ace0_addr::R), [`W`](flash_ace0_addr::W)."]
pub type FLASH_ACE0_ADDR = crate::Reg<flash_ace0_addr::FLASH_ACE0_ADDR_SPEC>;
#[doc = "APB_CTRL_FLASH_ACE0_ADDR_REG"]
pub mod flash_ace0_addr;
pub use flash_ace0_addr as flash_ace1_addr;
pub use flash_ace0_addr as flash_ace2_addr;
pub use flash_ace0_addr as flash_ace3_addr;
pub use FLASH_ACE0_ADDR as FLASH_ACE1_ADDR;
pub use FLASH_ACE0_ADDR as FLASH_ACE2_ADDR;
pub use FLASH_ACE0_ADDR as FLASH_ACE3_ADDR;
#[doc = "APB_CTRL_FLASH_ACE0_SIZE_REG\n\nRead-write, reset value `0x0400`. Fields: [`R`](flash_ace0_size::R), [`W`](flash_ace0_size::W)."]
pub type FLASH_ACE0_SIZE = crate::Reg<flash_ace0_size::FLASH_ACE0_SIZE_SPEC>;
#[doc = "APB_CTRL_FLASH_ACE0_SIZE_REG"]
pub mod flash_ace0_size;
pub use flash_ace0_size as flash_ace1_size;
pub use flash_ace0_size as flash_ace2_size;
pub use flash_ace0_size as flash_ace3_size;
pub use FLASH_ACE0_SIZE as FLASH_ACE1_SIZE;
pub use FLASH_ACE0_SIZE as FLASH_ACE2_SIZE;
pub use FLASH_ACE0_SIZE as FLASH_ACE3_SIZE;
#[doc = "APB_CTRL_SPI_MEM_PMS_CTRL_REG\n\nRead-write, reset value `0`. Fields: [`R`](spi_mem_pms_ctrl::R), [`W`](spi_mem_pms_ctrl::W)."]
pub type SPI_MEM_PMS_CTRL = crate::Reg<spi_mem_pms_ctrl::SPI_MEM_PMS_CTRL_SPEC>;
#[doc = "APB_CTRL_SPI_MEM_PMS_CTRL_REG"]
pub mod spi_mem_pms_ctrl;
#[doc = "APB_CTRL_SPI_MEM_REJECT_ADDR_REG\n\nRead-only, reset value `0`. Fields: [`R`](spi_mem_reject_addr::R)."]
pub type SPI_MEM_REJECT_ADDR = crate::Reg<spi_mem_reject_addr::SPI_MEM_REJECT_ADDR_SPEC>;
#[doc = "APB_CTRL_SPI_MEM_REJECT_ADDR_REG"]
pub mod spi_mem_reject_addr;
#[doc = "APB_CTRL_SDIO_CTRL_REG\n\nRead-write, reset value `0`. Fields: [`R`](sdio_ctrl::R), [`W`](sdio_ctrl::W)."]
pub type SDIO_CTRL = crate::Reg<sdio_ctrl::SDIO_CTRL_SPEC>;
#[doc = "APB_CTRL_SDIO_CTRL_REG"]
pub mod sdio_ctrl;
#[doc = "APB_CTRL_REDCY_SIG0_REG_REG\n\nRead-write, reset value `0`. Fields: [`R`](redcy_sig0::R), [`W`](redcy_sig0::W)."]
pub type REDCY_SIG0 = crate::Reg<redcy_sig0::REDCY_SIG0_SPEC>;
#[doc = "APB_CTRL_REDCY_SIG0_REG_REG"]
pub mod redcy_sig0;
#[doc = "APB_CTRL_REDCY_SIG1_REG_REG\n\nRead-write, reset value `0`. Fields: [`R`](redcy_sig1::R), [`W`](redcy_sig1::W)."]
pub type REDCY_SIG1 = crate::Reg<redcy_sig1::REDCY_SIG1_SPEC>;
#[doc = "APB_CTRL_REDCY_SIG1_REG_REG"]
pub mod redcy_sig1;
#[doc = "APB_CTRL_FRONT_END_MEM_PD_REG\n\nRead-write, reset value `0x55`. Fields: [`R`](front_end_mem_pd::R), [`W`](front_end_mem_pd::W)."]
pub type FRONT_END_MEM_PD = crate::Reg<front_end_mem_pd::FRONT_END_MEM_PD_SPEC>;
#[doc = "APB_CTRL_FRONT_END_MEM_PD_REG"]
pub mod front_end_mem_pd;
#[doc = "APB_CTRL_RETENTION_CTRL_REG\n\nRead-write, reset value `0`. Fields: [`R`](retention_ctrl::R), [`W`](retention_ctrl::W)."]
pub type RETENTION_CTRL = crate::Reg<retention_ctrl::RETENTION_CTRL_SPEC>;
#[doc = "APB_CTRL_RETENTION_CTRL_REG"]
pub mod retention_ctrl;
#[doc = "Memory power configuration registers\n\nRead-write, reset value `0x7f`. Fields: [`R`](clkgate_force_on::R), [`W`](clkgate_force_on::W)."]
pub type CLKGATE_FORCE_ON = crate::Reg<clkgate_force_on::CLKGATE_FORCE_ON_SPEC>;
#[doc = "Memory power configuration registers"]
pub mod clkgate_force_on;
#[doc = "Memory power configuration registers\n\nRead-write, reset value `0x7f`. Fields: [`R`](mem_power_down::R), [`W`](mem_power_down::W)."]
pub type MEM_POWER_DOWN = crate::Reg<mem_power_down::MEM_POWER_DOWN_SPEC>;
#[doc = "Memory power configuration registers"]
pub mod mem_power_down;
#[doc = "Memory power configuration registers\n\nRead-write, reset value `0x7f`. Fields: [`R`](mem_power_up::R), [`W`](mem_power_up::W)."]
pub type MEM_POWER_UP = crate::Reg<mem_power_up::MEM_POWER_UP_SPEC>;
#[doc = "Memory power configuration registers"]
pub mod mem_power_up;
#[doc = "APB_CTRL_RND_DATA_REG\n\nRead-only, reset value `0`. Fields: [`R`](rnd_data::R)."]
pub type RND_DATA = crate::Reg<rnd_data::RND_DATA_SPEC>;
#[doc = "APB_CTRL_RND_DATA_REG"]
pub mod rnd_data;
#[doc = "APB_CTRL_PERI_BACKUP_CONFIG_REG_REG\n\nRead-write, reset value `0x6480`. Fields: [`R`](peri_backup_config::R), [`W`](peri_backup_config::W)."]
pub type PERI_BACKUP_CONFIG = crate::Reg<peri_backup_config::PERI_BACKUP_CONFIG_SPEC>;
#[doc = "APB_CTRL_PERI_BACKUP_CONFIG_REG_REG"]
pub mod peri_backup_config;
#[doc = "APB_CTRL_PERI_BACKUP_APB_ADDR_REG_REG\n\nRead-write, reset value `0`. Fields: [`R`](peri_backup_apb_addr::R), [`W`](peri_backup_apb_addr::W)."]
pub type PERI_BACKUP_APB_ADDR = crate::Reg<peri_backup_apb_addr::PERI_BACKUP_APB_ADDR_SPEC>;
#[doc = "APB_CTRL_PERI_BACKUP_APB_ADDR_REG_REG"]
pub mod peri_backup_apb_addr;
#[doc = "APB_CTRL_PERI_BACKUP_MEM_ADDR_REG_REG\n\nRead-write, reset value `0`. Fields: [`R`](peri_backup_mem_addr::R), [`W`](peri_backup_mem_addr::W)."]
pub type PERI_BACKUP_MEM_ADDR = crate::Reg<peri_backup_mem_addr::PERI_BACKUP_MEM_ADDR_SPEC>;
#[doc = "APB_CTRL_PERI_BACKUP_MEM_ADDR_REG_REG"]
pub mod peri_backup_mem_addr;
#[doc = "APB_CTRL_PERI_BACKUP_INT_RAW_REG\n\nRead-only, reset value `0`. Fields: [`R`](peri_backup_int_raw::R)."]
pub type PERI_BACKUP_INT_RAW = crate::Reg<peri_backup_int_raw::PERI_BACKUP_INT_RAW_SPEC>;
#[doc = "APB_CTRL_PERI_BACKUP_INT_RAW_REG"]
pub mod peri_backup_int_raw;
#[doc = "APB_CTRL_PERI_BACKUP_INT_ST_REG\n\nRead-only, reset value `0`. Fields: [`R`](peri_backup_int_st::R)."]
pub type PERI_BACKUP_INT_ST = crate::Reg<peri_backup_int_st::PERI_BACKUP_INT_ST_SPEC>;
#[doc = "APB_CTRL_PERI_BACKUP_INT_ST_REG"]
pub mod peri_backup_int_st;
#[doc = "APB_CTRL_PERI_BACKUP_INT_ENA_REG\n\nRead-write, reset value `0`. Fields: [`R`](peri_backup_int_ena::R), [`W`](peri_backup_int_ena::W)."]
pub type PERI_BACKUP_INT_ENA = crate::Reg<peri_backup_int_ena::PERI_BACKUP_INT_ENA_SPEC>;
#[doc = "APB_CTRL_PERI_BACKUP_INT_ENA_REG"]
pub mod peri_backup_int_ena;
#[doc = "APB_CTRL_PERI_BACKUP_INT_CLR_REG\n\nWrite-only, reset value `0`. Fields: [`W`](peri_backup_int_clr::W)."]
pub type PERI_BACKUP_INT_CLR = crate::Reg<peri_backup_int_clr::PERI_BACKUP_INT_CLR_SPEC>;
#[doc = "APB_CTRL_PERI_BACKUP_INT_CLR_REG"]
pub mod peri_backup_int_clr;
#[doc = "APB_CTRL_DATE_REG\n\nRead-write, reset value `0`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "APB_CTRL_DATE_REG"]
pub mod date;
