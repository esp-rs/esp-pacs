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
    #[doc = "0x00 - dsi bridge clk control register"]
    #[inline(always)]
    pub const fn clk_en(self) -> CLK_EN {
        unsafe { <CLK_EN>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - dsi bridge en register"]
    #[inline(always)]
    pub const fn en(self) -> EN {
        unsafe { <EN>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - dsi bridge dma burst len register"]
    #[inline(always)]
    pub const fn dma_req_cfg(self) -> DMA_REQ_CFG {
        unsafe { <DMA_REQ_CFG>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - dsi bridge raw number control register"]
    #[inline(always)]
    pub const fn raw_num_cfg(self) -> RAW_NUM_CFG {
        unsafe { <RAW_NUM_CFG>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - dsi bridge credit register"]
    #[inline(always)]
    pub const fn raw_buf_credit_ctl(self) -> RAW_BUF_CREDIT_CTL {
        unsafe { <RAW_BUF_CREDIT_CTL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - dsi bridge raw buffer depth register"]
    #[inline(always)]
    pub const fn fifo_flow_status(self) -> FIFO_FLOW_STATUS {
        unsafe { <FIFO_FLOW_STATUS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - dsi bridge dpi type control register"]
    #[inline(always)]
    pub const fn pixel_type(self) -> PIXEL_TYPE {
        unsafe { <PIXEL_TYPE>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - dsi bridge dma block interval control register"]
    #[inline(always)]
    pub const fn dma_block_interval(self) -> DMA_BLOCK_INTERVAL {
        unsafe { <DMA_BLOCK_INTERVAL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - dsi bridge dma req interval control register"]
    #[inline(always)]
    pub const fn dma_req_interval(self) -> DMA_REQ_INTERVAL {
        unsafe { <DMA_REQ_INTERVAL>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - dsi bridge dpi signal control register"]
    #[inline(always)]
    pub const fn dpi_lcd_ctl(self) -> DPI_LCD_CTL {
        unsafe { <DPI_LCD_CTL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - dsi bridge dpi reserved data register"]
    #[inline(always)]
    pub const fn dpi_rsv_dpi_data(self) -> DPI_RSV_DPI_DATA {
        unsafe { <DPI_RSV_DPI_DATA>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x30 - dsi bridge dpi v config register 0"]
    #[inline(always)]
    pub const fn dpi_v_cfg0(self) -> DPI_V_CFG0 {
        unsafe { <DPI_V_CFG0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - dsi bridge dpi v config register 1"]
    #[inline(always)]
    pub const fn dpi_v_cfg1(self) -> DPI_V_CFG1 {
        unsafe { <DPI_V_CFG1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - dsi bridge dpi h config register 0"]
    #[inline(always)]
    pub const fn dpi_h_cfg0(self) -> DPI_H_CFG0 {
        unsafe { <DPI_H_CFG0>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - dsi bridge dpi h config register 1"]
    #[inline(always)]
    pub const fn dpi_h_cfg1(self) -> DPI_H_CFG1 {
        unsafe { <DPI_H_CFG1>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - dsi_bridge dpi misc config register"]
    #[inline(always)]
    pub const fn dpi_misc_config(self) -> DPI_MISC_CONFIG {
        unsafe { <DPI_MISC_CONFIG>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - dsi_bridge dpi config update register"]
    #[inline(always)]
    pub const fn dpi_config_update(self) -> DPI_CONFIG_UPDATE {
        unsafe { <DPI_CONFIG_UPDATE>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x50 - dsi_bridge interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - dsi_bridge interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - dsi_bridge raw interrupt register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - dsi_bridge masked interrupt register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - dsi_bridge host bist control register"]
    #[inline(always)]
    pub const fn host_bist_ctl(self) -> HOST_BIST_CTL {
        unsafe { <HOST_BIST_CTL>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - dsi_bridge host trigger reverse control register"]
    #[inline(always)]
    pub const fn host_trigger_rev(self) -> HOST_TRIGGER_REV {
        unsafe { <HOST_TRIGGER_REV>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - dsi_bridge block raw number control register"]
    #[inline(always)]
    pub const fn blk_raw_num_cfg(self) -> BLK_RAW_NUM_CFG {
        unsafe { <BLK_RAW_NUM_CFG>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - dsi_bridge dam frame interval control register"]
    #[inline(always)]
    pub const fn dma_frame_interval(self) -> DMA_FRAME_INTERVAL {
        unsafe { <DMA_FRAME_INTERVAL>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - dsi_bridge mem aux control register"]
    #[inline(always)]
    pub const fn mem_aux_ctrl(self) -> MEM_AUX_CTRL {
        unsafe { <MEM_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - dsi_bridge rdn eco cs register"]
    #[inline(always)]
    pub const fn rdn_eco_cs(self) -> RDN_ECO_CS {
        unsafe { <RDN_ECO_CS>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - dsi_bridge rdn eco all low register"]
    #[inline(always)]
    pub const fn rdn_eco_low(self) -> RDN_ECO_LOW {
        unsafe { <RDN_ECO_LOW>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - dsi_bridge rdn eco all high register"]
    #[inline(always)]
    pub const fn rdn_eco_high(self) -> RDN_ECO_HIGH {
        unsafe { <RDN_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - dsi_bridge host control register"]
    #[inline(always)]
    pub const fn host_ctrl(self) -> HOST_CTRL {
        unsafe { <HOST_CTRL>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - dsi_bridge mem force on control register"]
    #[inline(always)]
    pub const fn mem_clk_ctrl(self) -> MEM_CLK_CTRL {
        unsafe { <MEM_CLK_CTRL>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - dsi_bridge dma flow controller register"]
    #[inline(always)]
    pub const fn dma_flow_ctrl(self) -> DMA_FLOW_CTRL {
        unsafe { <DMA_FLOW_CTRL>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - dsi_bridge buffer empty threshold register"]
    #[inline(always)]
    pub const fn raw_buf_almost_empty_thrd(self) -> RAW_BUF_ALMOST_EMPTY_THRD {
        unsafe { <RAW_BUF_ALMOST_EMPTY_THRD>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - dsi_bridge yuv format config register"]
    #[inline(always)]
    pub const fn yuv_cfg(self) -> YUV_CFG {
        unsafe { <YUV_CFG>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - dsi phy lp_loopback test ctrl"]
    #[inline(always)]
    pub const fn phy_lp_loopback_ctrl(self) -> PHY_LP_LOOPBACK_CTRL {
        unsafe { <PHY_LP_LOOPBACK_CTRL>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - dsi phy hp_loopback test ctrl"]
    #[inline(always)]
    pub const fn phy_hs_loopback_ctrl(self) -> PHY_HS_LOOPBACK_CTRL {
        unsafe { <PHY_HS_LOOPBACK_CTRL>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - loopback test cnt"]
    #[inline(always)]
    pub const fn phy_loopback_cnt(self) -> PHY_LOOPBACK_CNT {
        unsafe { <PHY_LOOPBACK_CNT>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0x100 - version control register"]
    #[inline(always)]
    pub const fn ver_date(self) -> VER_DATE {
        unsafe { <VER_DATE>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x100 - "]
    #[inline(always)]
    pub const fn dsi_brg_ver_date(self) -> DSI_BRG_VER_DATE {
        unsafe { <DSI_BRG_VER_DATE>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
}
#[doc = "dsi bridge clk control register\n\nRead-write, reset value `0`. Fields: [`R`](clk_en::R), [`W`](clk_en::W)."]
pub type CLK_EN = crate::Reg<clk_en::CLK_EN_SPEC>;
#[doc = "dsi bridge clk control register"]
pub mod clk_en;
#[doc = "dsi bridge en register\n\nRead-write, reset value `0`. Fields: [`R`](en::R), [`W`](en::W)."]
pub type EN = crate::Reg<en::EN_SPEC>;
#[doc = "dsi bridge en register"]
pub mod en;
#[doc = "dsi bridge dma burst len register\n\nRead-write, reset value `0x80`. Fields: [`R`](dma_req_cfg::R), [`W`](dma_req_cfg::W)."]
pub type DMA_REQ_CFG = crate::Reg<dma_req_cfg::DMA_REQ_CFG_SPEC>;
#[doc = "dsi bridge dma burst len register"]
pub mod dma_req_cfg;
#[doc = "dsi bridge raw number control register\n\nRead-write, reset value `0x0003_8400`. Fields: [`R`](raw_num_cfg::R), [`W`](raw_num_cfg::W)."]
pub type RAW_NUM_CFG = crate::Reg<raw_num_cfg::RAW_NUM_CFG_SPEC>;
#[doc = "dsi bridge raw number control register"]
pub mod raw_num_cfg;
#[doc = "dsi bridge credit register\n\nRead-write, reset value `0x0320_0400`. Fields: [`R`](raw_buf_credit_ctl::R), [`W`](raw_buf_credit_ctl::W)."]
pub type RAW_BUF_CREDIT_CTL = crate::Reg<raw_buf_credit_ctl::RAW_BUF_CREDIT_CTL_SPEC>;
#[doc = "dsi bridge credit register"]
pub mod raw_buf_credit_ctl;
#[doc = "dsi bridge raw buffer depth register\n\nRead-only, reset value `0`. Fields: [`R`](fifo_flow_status::R)."]
pub type FIFO_FLOW_STATUS = crate::Reg<fifo_flow_status::FIFO_FLOW_STATUS_SPEC>;
#[doc = "dsi bridge raw buffer depth register"]
pub mod fifo_flow_status;
#[doc = "dsi bridge dpi type control register\n\nRead-write, reset value `0`. Fields: [`R`](pixel_type::R), [`W`](pixel_type::W)."]
pub type PIXEL_TYPE = crate::Reg<pixel_type::PIXEL_TYPE_SPEC>;
#[doc = "dsi bridge dpi type control register"]
pub mod pixel_type;
#[doc = "dsi bridge dma block interval control register\n\nRead-write, reset value `0x3000_2409`. Fields: [`R`](dma_block_interval::R), [`W`](dma_block_interval::W)."]
pub type DMA_BLOCK_INTERVAL = crate::Reg<dma_block_interval::DMA_BLOCK_INTERVAL_SPEC>;
#[doc = "dsi bridge dma block interval control register"]
pub mod dma_block_interval;
#[doc = "dsi bridge dma req interval control register\n\nRead-write, reset value `0x01`. Fields: [`R`](dma_req_interval::R), [`W`](dma_req_interval::W)."]
pub type DMA_REQ_INTERVAL = crate::Reg<dma_req_interval::DMA_REQ_INTERVAL_SPEC>;
#[doc = "dsi bridge dma req interval control register"]
pub mod dma_req_interval;
#[doc = "dsi bridge dpi signal control register\n\nRead-write, reset value `0`. Fields: [`R`](dpi_lcd_ctl::R), [`W`](dpi_lcd_ctl::W)."]
pub type DPI_LCD_CTL = crate::Reg<dpi_lcd_ctl::DPI_LCD_CTL_SPEC>;
#[doc = "dsi bridge dpi signal control register"]
pub mod dpi_lcd_ctl;
#[doc = "dsi bridge dpi reserved data register\n\nRead-write, reset value `0x3fff`. Fields: [`R`](dpi_rsv_dpi_data::R), [`W`](dpi_rsv_dpi_data::W)."]
pub type DPI_RSV_DPI_DATA = crate::Reg<dpi_rsv_dpi_data::DPI_RSV_DPI_DATA_SPEC>;
#[doc = "dsi bridge dpi reserved data register"]
pub mod dpi_rsv_dpi_data;
#[doc = "dsi bridge dpi v config register 0\n\nRead-write, reset value `0x01e0_020d`. Fields: [`R`](dpi_v_cfg0::R), [`W`](dpi_v_cfg0::W)."]
pub type DPI_V_CFG0 = crate::Reg<dpi_v_cfg0::DPI_V_CFG0_SPEC>;
#[doc = "dsi bridge dpi v config register 0"]
pub mod dpi_v_cfg0;
#[doc = "dsi bridge dpi v config register 1\n\nRead-write, reset value `0x0002_0021`. Fields: [`R`](dpi_v_cfg1::R), [`W`](dpi_v_cfg1::W)."]
pub type DPI_V_CFG1 = crate::Reg<dpi_v_cfg1::DPI_V_CFG1_SPEC>;
#[doc = "dsi bridge dpi v config register 1"]
pub mod dpi_v_cfg1;
#[doc = "dsi bridge dpi h config register 0\n\nRead-write, reset value `0x0280_0320`. Fields: [`R`](dpi_h_cfg0::R), [`W`](dpi_h_cfg0::W)."]
pub type DPI_H_CFG0 = crate::Reg<dpi_h_cfg0::DPI_H_CFG0_SPEC>;
#[doc = "dsi bridge dpi h config register 0"]
pub mod dpi_h_cfg0;
#[doc = "dsi bridge dpi h config register 1\n\nRead-write, reset value `0x0060_0030`. Fields: [`R`](dpi_h_cfg1::R), [`W`](dpi_h_cfg1::W)."]
pub type DPI_H_CFG1 = crate::Reg<dpi_h_cfg1::DPI_H_CFG1_SPEC>;
#[doc = "dsi bridge dpi h config register 1"]
pub mod dpi_h_cfg1;
#[doc = "dsi_bridge dpi misc config register\n\nRead-write, reset value `0x19d0`. Fields: [`R`](dpi_misc_config::R), [`W`](dpi_misc_config::W)."]
pub type DPI_MISC_CONFIG = crate::Reg<dpi_misc_config::DPI_MISC_CONFIG_SPEC>;
#[doc = "dsi_bridge dpi misc config register"]
pub mod dpi_misc_config;
#[doc = "dsi_bridge dpi config update register\n\nWrite-only, reset value `0`. Fields: [`W`](dpi_config_update::W)."]
pub type DPI_CONFIG_UPDATE = crate::Reg<dpi_config_update::DPI_CONFIG_UPDATE_SPEC>;
#[doc = "dsi_bridge dpi config update register"]
pub mod dpi_config_update;
#[doc = "dsi_bridge interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "dsi_bridge interrupt enable register"]
pub mod int_ena;
#[doc = "dsi_bridge interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "dsi_bridge interrupt clear register"]
pub mod int_clr;
#[doc = "dsi_bridge raw interrupt register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "dsi_bridge raw interrupt register"]
pub mod int_raw;
#[doc = "dsi_bridge masked interrupt register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "dsi_bridge masked interrupt register"]
pub mod int_st;
#[doc = "dsi_bridge host bist control register\n\nRead-write, reset value `0`. Fields: [`R`](host_bist_ctl::R), [`W`](host_bist_ctl::W)."]
pub type HOST_BIST_CTL = crate::Reg<host_bist_ctl::HOST_BIST_CTL_SPEC>;
#[doc = "dsi_bridge host bist control register"]
pub mod host_bist_ctl;
#[doc = "dsi_bridge host trigger reverse control register\n\nRead-write, reset value `0`. Fields: [`R`](host_trigger_rev::R), [`W`](host_trigger_rev::W)."]
pub type HOST_TRIGGER_REV = crate::Reg<host_trigger_rev::HOST_TRIGGER_REV_SPEC>;
#[doc = "dsi_bridge host trigger reverse control register"]
pub mod host_trigger_rev;
#[doc = "dsi_bridge block raw number control register\n\nRead-write, reset value `0x0003_8400`. Fields: [`R`](blk_raw_num_cfg::R), [`W`](blk_raw_num_cfg::W)."]
pub type BLK_RAW_NUM_CFG = crate::Reg<blk_raw_num_cfg::BLK_RAW_NUM_CFG_SPEC>;
#[doc = "dsi_bridge block raw number control register"]
pub mod blk_raw_num_cfg;
#[doc = "dsi_bridge dam frame interval control register\n\nRead-write, reset value `0x2000_2409`. Fields: [`R`](dma_frame_interval::R), [`W`](dma_frame_interval::W)."]
pub type DMA_FRAME_INTERVAL = crate::Reg<dma_frame_interval::DMA_FRAME_INTERVAL_SPEC>;
#[doc = "dsi_bridge dam frame interval control register"]
pub mod dma_frame_interval;
#[doc = "dsi_bridge mem aux control register\n\nRead-write, reset value `0x1320`. Fields: [`R`](mem_aux_ctrl::R), [`W`](mem_aux_ctrl::W)."]
pub type MEM_AUX_CTRL = crate::Reg<mem_aux_ctrl::MEM_AUX_CTRL_SPEC>;
#[doc = "dsi_bridge mem aux control register"]
pub mod mem_aux_ctrl;
#[doc = "dsi_bridge rdn eco cs register\n\nRead-write, reset value `0`. Fields: [`R`](rdn_eco_cs::R), [`W`](rdn_eco_cs::W)."]
pub type RDN_ECO_CS = crate::Reg<rdn_eco_cs::RDN_ECO_CS_SPEC>;
#[doc = "dsi_bridge rdn eco cs register"]
pub mod rdn_eco_cs;
#[doc = "dsi_bridge rdn eco all low register\n\nRead-write, reset value `0`. Fields: [`R`](rdn_eco_low::R), [`W`](rdn_eco_low::W)."]
pub type RDN_ECO_LOW = crate::Reg<rdn_eco_low::RDN_ECO_LOW_SPEC>;
#[doc = "dsi_bridge rdn eco all low register"]
pub mod rdn_eco_low;
#[doc = "dsi_bridge rdn eco all high register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](rdn_eco_high::R), [`W`](rdn_eco_high::W)."]
pub type RDN_ECO_HIGH = crate::Reg<rdn_eco_high::RDN_ECO_HIGH_SPEC>;
#[doc = "dsi_bridge rdn eco all high register"]
pub mod rdn_eco_high;
#[doc = "dsi_bridge host control register\n\nRead-write, reset value `0x01`. Fields: [`R`](host_ctrl::R), [`W`](host_ctrl::W)."]
pub type HOST_CTRL = crate::Reg<host_ctrl::HOST_CTRL_SPEC>;
#[doc = "dsi_bridge host control register"]
pub mod host_ctrl;
#[doc = "dsi_bridge mem force on control register\n\nRead-write, reset value `0`. Fields: [`R`](mem_clk_ctrl::R), [`W`](mem_clk_ctrl::W)."]
pub type MEM_CLK_CTRL = crate::Reg<mem_clk_ctrl::MEM_CLK_CTRL_SPEC>;
#[doc = "dsi_bridge mem force on control register"]
pub mod mem_clk_ctrl;
#[doc = "dsi_bridge dma flow controller register\n\nRead-write, reset value `0x11`. Fields: [`R`](dma_flow_ctrl::R), [`W`](dma_flow_ctrl::W)."]
pub type DMA_FLOW_CTRL = crate::Reg<dma_flow_ctrl::DMA_FLOW_CTRL_SPEC>;
#[doc = "dsi_bridge dma flow controller register"]
pub mod dma_flow_ctrl;
#[doc = "dsi_bridge buffer empty threshold register\n\nRead-write, reset value `0x0200`. Fields: [`R`](raw_buf_almost_empty_thrd::R), [`W`](raw_buf_almost_empty_thrd::W)."]
pub type RAW_BUF_ALMOST_EMPTY_THRD =
    crate::Reg<raw_buf_almost_empty_thrd::RAW_BUF_ALMOST_EMPTY_THRD_SPEC>;
#[doc = "dsi_bridge buffer empty threshold register"]
pub mod raw_buf_almost_empty_thrd;
#[doc = "dsi_bridge yuv format config register\n\nRead-write, reset value `0`. Fields: [`R`](yuv_cfg::R), [`W`](yuv_cfg::W)."]
pub type YUV_CFG = crate::Reg<yuv_cfg::YUV_CFG_SPEC>;
#[doc = "dsi_bridge yuv format config register"]
pub mod yuv_cfg;
#[doc = "dsi phy lp_loopback test ctrl\n\nRead-write, reset value `0`. Fields: [`R`](phy_lp_loopback_ctrl::R), [`W`](phy_lp_loopback_ctrl::W)."]
pub type PHY_LP_LOOPBACK_CTRL = crate::Reg<phy_lp_loopback_ctrl::PHY_LP_LOOPBACK_CTRL_SPEC>;
#[doc = "dsi phy lp_loopback test ctrl"]
pub mod phy_lp_loopback_ctrl;
#[doc = "dsi phy hp_loopback test ctrl\n\nRead-write, reset value `0x0200`. Fields: [`R`](phy_hs_loopback_ctrl::R), [`W`](phy_hs_loopback_ctrl::W)."]
pub type PHY_HS_LOOPBACK_CTRL = crate::Reg<phy_hs_loopback_ctrl::PHY_HS_LOOPBACK_CTRL_SPEC>;
#[doc = "dsi phy hp_loopback test ctrl"]
pub mod phy_hs_loopback_ctrl;
#[doc = "loopback test cnt\n\nRead-write, reset value `0x0040_0040`. Fields: [`R`](phy_loopback_cnt::R), [`W`](phy_loopback_cnt::W)."]
pub type PHY_LOOPBACK_CNT = crate::Reg<phy_loopback_cnt::PHY_LOOPBACK_CNT_SPEC>;
#[doc = "loopback test cnt"]
pub mod phy_loopback_cnt;
#[doc = "version control register\n\nRead-write, reset value `0x2025_0109`. Fields: [`R`](ver_date::R), [`W`](ver_date::W)."]
pub type VER_DATE = crate::Reg<ver_date::VER_DATE_SPEC>;
#[doc = "version control register"]
pub mod ver_date;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dsi_brg_ver_date::R), [`W`](dsi_brg_ver_date::W)."]
pub type DSI_BRG_VER_DATE = crate::Reg<dsi_brg_ver_date::DSI_BRG_VER_DATE_SPEC>;
#[doc = ""]
pub mod dsi_brg_ver_date;
