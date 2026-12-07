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
    #[doc = "0x00 - NA"]
    #[inline(always)]
    pub const fn version(self) -> VERSION {
        unsafe { <VERSION>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - NA"]
    #[inline(always)]
    pub const fn pwr_up(self) -> PWR_UP {
        unsafe { <PWR_UP>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - NA"]
    #[inline(always)]
    pub const fn clkmgr_cfg(self) -> CLKMGR_CFG {
        unsafe { <CLKMGR_CFG>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - NA"]
    #[inline(always)]
    pub const fn dpi_vcid(self) -> DPI_VCID {
        unsafe { <DPI_VCID>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - NA"]
    #[inline(always)]
    pub const fn dpi_color_coding(self) -> DPI_COLOR_CODING {
        unsafe { <DPI_COLOR_CODING>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - NA"]
    #[inline(always)]
    pub const fn dpi_cfg_pol(self) -> DPI_CFG_POL {
        unsafe { <DPI_CFG_POL>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - NA"]
    #[inline(always)]
    pub const fn dpi_lp_cmd_tim(self) -> DPI_LP_CMD_TIM {
        unsafe { <DPI_LP_CMD_TIM>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - NA"]
    #[inline(always)]
    pub const fn dbi_vcid(self) -> DBI_VCID {
        unsafe { <DBI_VCID>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - NA"]
    #[inline(always)]
    pub const fn dbi_cfg(self) -> DBI_CFG {
        unsafe { <DBI_CFG>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - NA"]
    #[inline(always)]
    pub const fn dbi_partitioning_en(self) -> DBI_PARTITIONING_EN {
        unsafe { <DBI_PARTITIONING_EN>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - NA"]
    #[inline(always)]
    pub const fn dbi_cmdsize(self) -> DBI_CMDSIZE {
        unsafe { <DBI_CMDSIZE>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - NA"]
    #[inline(always)]
    pub const fn pckhdl_cfg(self) -> PCKHDL_CFG {
        unsafe { <PCKHDL_CFG>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - NA"]
    #[inline(always)]
    pub const fn gen_vcid(self) -> GEN_VCID {
        unsafe { <GEN_VCID>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - NA"]
    #[inline(always)]
    pub const fn mode_cfg(self) -> MODE_CFG {
        unsafe { <MODE_CFG>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - NA"]
    #[inline(always)]
    pub const fn vid_mode_cfg(self) -> VID_MODE_CFG {
        unsafe { <VID_MODE_CFG>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - NA"]
    #[inline(always)]
    pub const fn vid_pkt_size(self) -> VID_PKT_SIZE {
        unsafe { <VID_PKT_SIZE>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - NA"]
    #[inline(always)]
    pub const fn vid_num_chunks(self) -> VID_NUM_CHUNKS {
        unsafe { <VID_NUM_CHUNKS>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - NA"]
    #[inline(always)]
    pub const fn vid_null_size(self) -> VID_NULL_SIZE {
        unsafe { <VID_NULL_SIZE>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - NA"]
    #[inline(always)]
    pub const fn vid_hsa_time(self) -> VID_HSA_TIME {
        unsafe { <VID_HSA_TIME>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - NA"]
    #[inline(always)]
    pub const fn vid_hbp_time(self) -> VID_HBP_TIME {
        unsafe { <VID_HBP_TIME>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - NA"]
    #[inline(always)]
    pub const fn vid_hline_time(self) -> VID_HLINE_TIME {
        unsafe { <VID_HLINE_TIME>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - NA"]
    #[inline(always)]
    pub const fn vid_vsa_lines(self) -> VID_VSA_LINES {
        unsafe { <VID_VSA_LINES>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - NA"]
    #[inline(always)]
    pub const fn vid_vbp_lines(self) -> VID_VBP_LINES {
        unsafe { <VID_VBP_LINES>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - NA"]
    #[inline(always)]
    pub const fn vid_vfp_lines(self) -> VID_VFP_LINES {
        unsafe { <VID_VFP_LINES>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - NA"]
    #[inline(always)]
    pub const fn vid_vactive_lines(self) -> VID_VACTIVE_LINES {
        unsafe { <VID_VACTIVE_LINES>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - NA"]
    #[inline(always)]
    pub const fn edpi_cmd_size(self) -> EDPI_CMD_SIZE {
        unsafe { <EDPI_CMD_SIZE>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - NA"]
    #[inline(always)]
    pub const fn cmd_mode_cfg(self) -> CMD_MODE_CFG {
        unsafe { <CMD_MODE_CFG>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - NA"]
    #[inline(always)]
    pub const fn gen_hdr(self) -> GEN_HDR {
        unsafe { <GEN_HDR>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - NA"]
    #[inline(always)]
    pub const fn gen_pld_data(self) -> GEN_PLD_DATA {
        unsafe { <GEN_PLD_DATA>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - NA"]
    #[inline(always)]
    pub const fn cmd_pkt_status(self) -> CMD_PKT_STATUS {
        unsafe { <CMD_PKT_STATUS>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - NA"]
    #[inline(always)]
    pub const fn to_cnt_cfg(self) -> TO_CNT_CFG {
        unsafe { <TO_CNT_CFG>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - NA"]
    #[inline(always)]
    pub const fn hs_rd_to_cnt(self) -> HS_RD_TO_CNT {
        unsafe { <HS_RD_TO_CNT>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - NA"]
    #[inline(always)]
    pub const fn lp_rd_to_cnt(self) -> LP_RD_TO_CNT {
        unsafe { <LP_RD_TO_CNT>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - NA"]
    #[inline(always)]
    pub const fn hs_wr_to_cnt(self) -> HS_WR_TO_CNT {
        unsafe { <HS_WR_TO_CNT>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - NA"]
    #[inline(always)]
    pub const fn lp_wr_to_cnt(self) -> LP_WR_TO_CNT {
        unsafe { <LP_WR_TO_CNT>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - NA"]
    #[inline(always)]
    pub const fn bta_to_cnt(self) -> BTA_TO_CNT {
        unsafe { <BTA_TO_CNT>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - NA"]
    #[inline(always)]
    pub const fn sdf_3d(self) -> SDF_3D {
        unsafe { <SDF_3D>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - NA"]
    #[inline(always)]
    pub const fn lpclk_ctrl(self) -> LPCLK_CTRL {
        unsafe { <LPCLK_CTRL>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - NA"]
    #[inline(always)]
    pub const fn phy_tmr_lpclk_cfg(self) -> PHY_TMR_LPCLK_CFG {
        unsafe { <PHY_TMR_LPCLK_CFG>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - NA"]
    #[inline(always)]
    pub const fn phy_tmr_cfg(self) -> PHY_TMR_CFG {
        unsafe { <PHY_TMR_CFG>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - NA"]
    #[inline(always)]
    pub const fn phy_rstz(self) -> PHY_RSTZ {
        unsafe { <PHY_RSTZ>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - NA"]
    #[inline(always)]
    pub const fn phy_if_cfg(self) -> PHY_IF_CFG {
        unsafe { <PHY_IF_CFG>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - NA"]
    #[inline(always)]
    pub const fn phy_ulps_ctrl(self) -> PHY_ULPS_CTRL {
        unsafe { <PHY_ULPS_CTRL>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - NA"]
    #[inline(always)]
    pub const fn phy_tx_triggers(self) -> PHY_TX_TRIGGERS {
        unsafe { <PHY_TX_TRIGGERS>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - NA"]
    #[inline(always)]
    pub const fn phy_status(self) -> PHY_STATUS {
        unsafe { <PHY_STATUS>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - NA"]
    #[inline(always)]
    pub const fn phy_tst_ctrl0(self) -> PHY_TST_CTRL0 {
        unsafe { <PHY_TST_CTRL0>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - NA"]
    #[inline(always)]
    pub const fn phy_tst_ctrl1(self) -> PHY_TST_CTRL1 {
        unsafe { <PHY_TST_CTRL1>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - NA"]
    #[inline(always)]
    pub const fn int_st0(self) -> INT_ST0 {
        unsafe { <INT_ST0>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - NA"]
    #[inline(always)]
    pub const fn int_st1(self) -> INT_ST1 {
        unsafe { <INT_ST1>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - NA"]
    #[inline(always)]
    pub const fn int_msk0(self) -> INT_MSK0 {
        unsafe { <INT_MSK0>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - NA"]
    #[inline(always)]
    pub const fn int_msk1(self) -> INT_MSK1 {
        unsafe { <INT_MSK1>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - NA"]
    #[inline(always)]
    pub const fn phy_cal(self) -> PHY_CAL {
        unsafe { <PHY_CAL>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd8 - NA"]
    #[inline(always)]
    pub const fn int_force0(self) -> INT_FORCE0 {
        unsafe { <INT_FORCE0>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - NA"]
    #[inline(always)]
    pub const fn int_force1(self) -> INT_FORCE1 {
        unsafe { <INT_FORCE1>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xf0 - NA"]
    #[inline(always)]
    pub const fn dsc_parameter(self) -> DSC_PARAMETER {
        unsafe { <DSC_PARAMETER>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - NA"]
    #[inline(always)]
    pub const fn phy_tmr_rd_cfg(self) -> PHY_TMR_RD_CFG {
        unsafe { <PHY_TMR_RD_CFG>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0x100 - NA"]
    #[inline(always)]
    pub const fn vid_shadow_ctrl(self) -> VID_SHADOW_CTRL {
        unsafe { <VID_SHADOW_CTRL>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x10c - NA"]
    #[inline(always)]
    pub const fn dpi_vcid_act(self) -> DPI_VCID_ACT {
        unsafe { <DPI_VCID_ACT>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - NA"]
    #[inline(always)]
    pub const fn dpi_color_coding_act(self) -> DPI_COLOR_CODING_ACT {
        unsafe { <DPI_COLOR_CODING_ACT>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x118 - NA"]
    #[inline(always)]
    pub const fn dpi_lp_cmd_tim_act(self) -> DPI_LP_CMD_TIM_ACT {
        unsafe { <DPI_LP_CMD_TIM_ACT>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - NA"]
    #[inline(always)]
    pub const fn edpi_te_hw_cfg(self) -> EDPI_TE_HW_CFG {
        unsafe { <EDPI_TE_HW_CFG>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x138 - NA"]
    #[inline(always)]
    pub const fn vid_mode_cfg_act(self) -> VID_MODE_CFG_ACT {
        unsafe { <VID_MODE_CFG_ACT>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - NA"]
    #[inline(always)]
    pub const fn vid_pkt_size_act(self) -> VID_PKT_SIZE_ACT {
        unsafe { <VID_PKT_SIZE_ACT>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - NA"]
    #[inline(always)]
    pub const fn vid_num_chunks_act(self) -> VID_NUM_CHUNKS_ACT {
        unsafe { <VID_NUM_CHUNKS_ACT>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - NA"]
    #[inline(always)]
    pub const fn vid_null_size_act(self) -> VID_NULL_SIZE_ACT {
        unsafe { <VID_NULL_SIZE_ACT>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - NA"]
    #[inline(always)]
    pub const fn vid_hsa_time_act(self) -> VID_HSA_TIME_ACT {
        unsafe { <VID_HSA_TIME_ACT>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - NA"]
    #[inline(always)]
    pub const fn vid_hbp_time_act(self) -> VID_HBP_TIME_ACT {
        unsafe { <VID_HBP_TIME_ACT>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - NA"]
    #[inline(always)]
    pub const fn vid_hline_time_act(self) -> VID_HLINE_TIME_ACT {
        unsafe { <VID_HLINE_TIME_ACT>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - NA"]
    #[inline(always)]
    pub const fn vid_vsa_lines_act(self) -> VID_VSA_LINES_ACT {
        unsafe { <VID_VSA_LINES_ACT>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - NA"]
    #[inline(always)]
    pub const fn vid_vbp_lines_act(self) -> VID_VBP_LINES_ACT {
        unsafe { <VID_VBP_LINES_ACT>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - NA"]
    #[inline(always)]
    pub const fn vid_vfp_lines_act(self) -> VID_VFP_LINES_ACT {
        unsafe { <VID_VFP_LINES_ACT>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - NA"]
    #[inline(always)]
    pub const fn vid_vactive_lines_act(self) -> VID_VACTIVE_LINES_ACT {
        unsafe { <VID_VACTIVE_LINES_ACT>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x168 - NA"]
    #[inline(always)]
    pub const fn vid_pkt_status(self) -> VID_PKT_STATUS {
        unsafe { <VID_PKT_STATUS>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x190 - NA"]
    #[inline(always)]
    pub const fn sdf_3d_act(self) -> SDF_3D_ACT {
        unsafe { <SDF_3D_ACT>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
}
#[doc = "NA\n\nRead-only, reset value `0x3134_312a`. Fields: [`R`](version::R)."]
pub type VERSION = crate::Reg<version::VERSION_SPEC>;
#[doc = "NA"]
pub mod version;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](pwr_up::R), [`W`](pwr_up::W)."]
pub type PWR_UP = crate::Reg<pwr_up::PWR_UP_SPEC>;
#[doc = "NA"]
pub mod pwr_up;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](clkmgr_cfg::R), [`W`](clkmgr_cfg::W)."]
pub type CLKMGR_CFG = crate::Reg<clkmgr_cfg::CLKMGR_CFG_SPEC>;
#[doc = "NA"]
pub mod clkmgr_cfg;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dpi_vcid::R), [`W`](dpi_vcid::W)."]
pub type DPI_VCID = crate::Reg<dpi_vcid::DPI_VCID_SPEC>;
#[doc = "NA"]
pub mod dpi_vcid;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dpi_color_coding::R), [`W`](dpi_color_coding::W)."]
pub type DPI_COLOR_CODING = crate::Reg<dpi_color_coding::DPI_COLOR_CODING_SPEC>;
#[doc = "NA"]
pub mod dpi_color_coding;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dpi_cfg_pol::R), [`W`](dpi_cfg_pol::W)."]
pub type DPI_CFG_POL = crate::Reg<dpi_cfg_pol::DPI_CFG_POL_SPEC>;
#[doc = "NA"]
pub mod dpi_cfg_pol;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dpi_lp_cmd_tim::R), [`W`](dpi_lp_cmd_tim::W)."]
pub type DPI_LP_CMD_TIM = crate::Reg<dpi_lp_cmd_tim::DPI_LP_CMD_TIM_SPEC>;
#[doc = "NA"]
pub mod dpi_lp_cmd_tim;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dbi_vcid::R), [`W`](dbi_vcid::W)."]
pub type DBI_VCID = crate::Reg<dbi_vcid::DBI_VCID_SPEC>;
#[doc = "NA"]
pub mod dbi_vcid;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dbi_cfg::R), [`W`](dbi_cfg::W)."]
pub type DBI_CFG = crate::Reg<dbi_cfg::DBI_CFG_SPEC>;
#[doc = "NA"]
pub mod dbi_cfg;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dbi_partitioning_en::R), [`W`](dbi_partitioning_en::W)."]
pub type DBI_PARTITIONING_EN = crate::Reg<dbi_partitioning_en::DBI_PARTITIONING_EN_SPEC>;
#[doc = "NA"]
pub mod dbi_partitioning_en;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dbi_cmdsize::R), [`W`](dbi_cmdsize::W)."]
pub type DBI_CMDSIZE = crate::Reg<dbi_cmdsize::DBI_CMDSIZE_SPEC>;
#[doc = "NA"]
pub mod dbi_cmdsize;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](pckhdl_cfg::R), [`W`](pckhdl_cfg::W)."]
pub type PCKHDL_CFG = crate::Reg<pckhdl_cfg::PCKHDL_CFG_SPEC>;
#[doc = "NA"]
pub mod pckhdl_cfg;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](gen_vcid::R), [`W`](gen_vcid::W)."]
pub type GEN_VCID = crate::Reg<gen_vcid::GEN_VCID_SPEC>;
#[doc = "NA"]
pub mod gen_vcid;
#[doc = "NA\n\nRead-write, reset value `0x01`. Fields: [`R`](mode_cfg::R), [`W`](mode_cfg::W)."]
pub type MODE_CFG = crate::Reg<mode_cfg::MODE_CFG_SPEC>;
#[doc = "NA"]
pub mod mode_cfg;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](vid_mode_cfg::R), [`W`](vid_mode_cfg::W)."]
pub type VID_MODE_CFG = crate::Reg<vid_mode_cfg::VID_MODE_CFG_SPEC>;
#[doc = "NA"]
pub mod vid_mode_cfg;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](vid_pkt_size::R), [`W`](vid_pkt_size::W)."]
pub type VID_PKT_SIZE = crate::Reg<vid_pkt_size::VID_PKT_SIZE_SPEC>;
#[doc = "NA"]
pub mod vid_pkt_size;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](vid_num_chunks::R), [`W`](vid_num_chunks::W)."]
pub type VID_NUM_CHUNKS = crate::Reg<vid_num_chunks::VID_NUM_CHUNKS_SPEC>;
#[doc = "NA"]
pub mod vid_num_chunks;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](vid_null_size::R), [`W`](vid_null_size::W)."]
pub type VID_NULL_SIZE = crate::Reg<vid_null_size::VID_NULL_SIZE_SPEC>;
#[doc = "NA"]
pub mod vid_null_size;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](vid_hsa_time::R), [`W`](vid_hsa_time::W)."]
pub type VID_HSA_TIME = crate::Reg<vid_hsa_time::VID_HSA_TIME_SPEC>;
#[doc = "NA"]
pub mod vid_hsa_time;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](vid_hbp_time::R), [`W`](vid_hbp_time::W)."]
pub type VID_HBP_TIME = crate::Reg<vid_hbp_time::VID_HBP_TIME_SPEC>;
#[doc = "NA"]
pub mod vid_hbp_time;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](vid_hline_time::R), [`W`](vid_hline_time::W)."]
pub type VID_HLINE_TIME = crate::Reg<vid_hline_time::VID_HLINE_TIME_SPEC>;
#[doc = "NA"]
pub mod vid_hline_time;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](vid_vsa_lines::R), [`W`](vid_vsa_lines::W)."]
pub type VID_VSA_LINES = crate::Reg<vid_vsa_lines::VID_VSA_LINES_SPEC>;
#[doc = "NA"]
pub mod vid_vsa_lines;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](vid_vbp_lines::R), [`W`](vid_vbp_lines::W)."]
pub type VID_VBP_LINES = crate::Reg<vid_vbp_lines::VID_VBP_LINES_SPEC>;
#[doc = "NA"]
pub mod vid_vbp_lines;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](vid_vfp_lines::R), [`W`](vid_vfp_lines::W)."]
pub type VID_VFP_LINES = crate::Reg<vid_vfp_lines::VID_VFP_LINES_SPEC>;
#[doc = "NA"]
pub mod vid_vfp_lines;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](vid_vactive_lines::R), [`W`](vid_vactive_lines::W)."]
pub type VID_VACTIVE_LINES = crate::Reg<vid_vactive_lines::VID_VACTIVE_LINES_SPEC>;
#[doc = "NA"]
pub mod vid_vactive_lines;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](edpi_cmd_size::R), [`W`](edpi_cmd_size::W)."]
pub type EDPI_CMD_SIZE = crate::Reg<edpi_cmd_size::EDPI_CMD_SIZE_SPEC>;
#[doc = "NA"]
pub mod edpi_cmd_size;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](cmd_mode_cfg::R), [`W`](cmd_mode_cfg::W)."]
pub type CMD_MODE_CFG = crate::Reg<cmd_mode_cfg::CMD_MODE_CFG_SPEC>;
#[doc = "NA"]
pub mod cmd_mode_cfg;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](gen_hdr::R), [`W`](gen_hdr::W)."]
pub type GEN_HDR = crate::Reg<gen_hdr::GEN_HDR_SPEC>;
#[doc = "NA"]
pub mod gen_hdr;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](gen_pld_data::R), [`W`](gen_pld_data::W)."]
pub type GEN_PLD_DATA = crate::Reg<gen_pld_data::GEN_PLD_DATA_SPEC>;
#[doc = "NA"]
pub mod gen_pld_data;
#[doc = "NA\n\nRead-only, reset value `0x0005_0015`. Fields: [`R`](cmd_pkt_status::R)."]
pub type CMD_PKT_STATUS = crate::Reg<cmd_pkt_status::CMD_PKT_STATUS_SPEC>;
#[doc = "NA"]
pub mod cmd_pkt_status;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](to_cnt_cfg::R), [`W`](to_cnt_cfg::W)."]
pub type TO_CNT_CFG = crate::Reg<to_cnt_cfg::TO_CNT_CFG_SPEC>;
#[doc = "NA"]
pub mod to_cnt_cfg;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](hs_rd_to_cnt::R), [`W`](hs_rd_to_cnt::W)."]
pub type HS_RD_TO_CNT = crate::Reg<hs_rd_to_cnt::HS_RD_TO_CNT_SPEC>;
#[doc = "NA"]
pub mod hs_rd_to_cnt;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](lp_rd_to_cnt::R), [`W`](lp_rd_to_cnt::W)."]
pub type LP_RD_TO_CNT = crate::Reg<lp_rd_to_cnt::LP_RD_TO_CNT_SPEC>;
#[doc = "NA"]
pub mod lp_rd_to_cnt;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](hs_wr_to_cnt::R), [`W`](hs_wr_to_cnt::W)."]
pub type HS_WR_TO_CNT = crate::Reg<hs_wr_to_cnt::HS_WR_TO_CNT_SPEC>;
#[doc = "NA"]
pub mod hs_wr_to_cnt;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](lp_wr_to_cnt::R), [`W`](lp_wr_to_cnt::W)."]
pub type LP_WR_TO_CNT = crate::Reg<lp_wr_to_cnt::LP_WR_TO_CNT_SPEC>;
#[doc = "NA"]
pub mod lp_wr_to_cnt;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](bta_to_cnt::R), [`W`](bta_to_cnt::W)."]
pub type BTA_TO_CNT = crate::Reg<bta_to_cnt::BTA_TO_CNT_SPEC>;
#[doc = "NA"]
pub mod bta_to_cnt;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](sdf_3d::R), [`W`](sdf_3d::W)."]
pub type SDF_3D = crate::Reg<sdf_3d::SDF_3D_SPEC>;
#[doc = "NA"]
pub mod sdf_3d;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](lpclk_ctrl::R), [`W`](lpclk_ctrl::W)."]
pub type LPCLK_CTRL = crate::Reg<lpclk_ctrl::LPCLK_CTRL_SPEC>;
#[doc = "NA"]
pub mod lpclk_ctrl;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](phy_tmr_lpclk_cfg::R), [`W`](phy_tmr_lpclk_cfg::W)."]
pub type PHY_TMR_LPCLK_CFG = crate::Reg<phy_tmr_lpclk_cfg::PHY_TMR_LPCLK_CFG_SPEC>;
#[doc = "NA"]
pub mod phy_tmr_lpclk_cfg;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](phy_tmr_cfg::R), [`W`](phy_tmr_cfg::W)."]
pub type PHY_TMR_CFG = crate::Reg<phy_tmr_cfg::PHY_TMR_CFG_SPEC>;
#[doc = "NA"]
pub mod phy_tmr_cfg;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](phy_rstz::R), [`W`](phy_rstz::W)."]
pub type PHY_RSTZ = crate::Reg<phy_rstz::PHY_RSTZ_SPEC>;
#[doc = "NA"]
pub mod phy_rstz;
#[doc = "NA\n\nRead-write, reset value `0x01`. Fields: [`R`](phy_if_cfg::R), [`W`](phy_if_cfg::W)."]
pub type PHY_IF_CFG = crate::Reg<phy_if_cfg::PHY_IF_CFG_SPEC>;
#[doc = "NA"]
pub mod phy_if_cfg;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](phy_ulps_ctrl::R), [`W`](phy_ulps_ctrl::W)."]
pub type PHY_ULPS_CTRL = crate::Reg<phy_ulps_ctrl::PHY_ULPS_CTRL_SPEC>;
#[doc = "NA"]
pub mod phy_ulps_ctrl;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](phy_tx_triggers::R), [`W`](phy_tx_triggers::W)."]
pub type PHY_TX_TRIGGERS = crate::Reg<phy_tx_triggers::PHY_TX_TRIGGERS_SPEC>;
#[doc = "NA"]
pub mod phy_tx_triggers;
#[doc = "NA\n\nRead-only, reset value `0x0140`. Fields: [`R`](phy_status::R)."]
pub type PHY_STATUS = crate::Reg<phy_status::PHY_STATUS_SPEC>;
#[doc = "NA"]
pub mod phy_status;
#[doc = "NA\n\nRead-write, reset value `0x01`. Fields: [`R`](phy_tst_ctrl0::R), [`W`](phy_tst_ctrl0::W)."]
pub type PHY_TST_CTRL0 = crate::Reg<phy_tst_ctrl0::PHY_TST_CTRL0_SPEC>;
#[doc = "NA"]
pub mod phy_tst_ctrl0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](phy_tst_ctrl1::R), [`W`](phy_tst_ctrl1::W)."]
pub type PHY_TST_CTRL1 = crate::Reg<phy_tst_ctrl1::PHY_TST_CTRL1_SPEC>;
#[doc = "NA"]
pub mod phy_tst_ctrl1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](int_st0::R)."]
pub type INT_ST0 = crate::Reg<int_st0::INT_ST0_SPEC>;
#[doc = "NA"]
pub mod int_st0;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](int_st1::R)."]
pub type INT_ST1 = crate::Reg<int_st1::INT_ST1_SPEC>;
#[doc = "NA"]
pub mod int_st1;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_msk0::R), [`W`](int_msk0::W)."]
pub type INT_MSK0 = crate::Reg<int_msk0::INT_MSK0_SPEC>;
#[doc = "NA"]
pub mod int_msk0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_msk1::R), [`W`](int_msk1::W)."]
pub type INT_MSK1 = crate::Reg<int_msk1::INT_MSK1_SPEC>;
#[doc = "NA"]
pub mod int_msk1;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](phy_cal::R), [`W`](phy_cal::W)."]
pub type PHY_CAL = crate::Reg<phy_cal::PHY_CAL_SPEC>;
#[doc = "NA"]
pub mod phy_cal;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_force0::R), [`W`](int_force0::W)."]
pub type INT_FORCE0 = crate::Reg<int_force0::INT_FORCE0_SPEC>;
#[doc = "NA"]
pub mod int_force0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](int_force1::R), [`W`](int_force1::W)."]
pub type INT_FORCE1 = crate::Reg<int_force1::INT_FORCE1_SPEC>;
#[doc = "NA"]
pub mod int_force1;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dsc_parameter::R), [`W`](dsc_parameter::W)."]
pub type DSC_PARAMETER = crate::Reg<dsc_parameter::DSC_PARAMETER_SPEC>;
#[doc = "NA"]
pub mod dsc_parameter;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](phy_tmr_rd_cfg::R), [`W`](phy_tmr_rd_cfg::W)."]
pub type PHY_TMR_RD_CFG = crate::Reg<phy_tmr_rd_cfg::PHY_TMR_RD_CFG_SPEC>;
#[doc = "NA"]
pub mod phy_tmr_rd_cfg;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](vid_shadow_ctrl::R), [`W`](vid_shadow_ctrl::W)."]
pub type VID_SHADOW_CTRL = crate::Reg<vid_shadow_ctrl::VID_SHADOW_CTRL_SPEC>;
#[doc = "NA"]
pub mod vid_shadow_ctrl;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dpi_vcid_act::R)."]
pub type DPI_VCID_ACT = crate::Reg<dpi_vcid_act::DPI_VCID_ACT_SPEC>;
#[doc = "NA"]
pub mod dpi_vcid_act;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dpi_color_coding_act::R)."]
pub type DPI_COLOR_CODING_ACT = crate::Reg<dpi_color_coding_act::DPI_COLOR_CODING_ACT_SPEC>;
#[doc = "NA"]
pub mod dpi_color_coding_act;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dpi_lp_cmd_tim_act::R)."]
pub type DPI_LP_CMD_TIM_ACT = crate::Reg<dpi_lp_cmd_tim_act::DPI_LP_CMD_TIM_ACT_SPEC>;
#[doc = "NA"]
pub mod dpi_lp_cmd_tim_act;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](edpi_te_hw_cfg::R), [`W`](edpi_te_hw_cfg::W)."]
pub type EDPI_TE_HW_CFG = crate::Reg<edpi_te_hw_cfg::EDPI_TE_HW_CFG_SPEC>;
#[doc = "NA"]
pub mod edpi_te_hw_cfg;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](vid_mode_cfg_act::R)."]
pub type VID_MODE_CFG_ACT = crate::Reg<vid_mode_cfg_act::VID_MODE_CFG_ACT_SPEC>;
#[doc = "NA"]
pub mod vid_mode_cfg_act;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](vid_pkt_size_act::R)."]
pub type VID_PKT_SIZE_ACT = crate::Reg<vid_pkt_size_act::VID_PKT_SIZE_ACT_SPEC>;
#[doc = "NA"]
pub mod vid_pkt_size_act;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](vid_num_chunks_act::R)."]
pub type VID_NUM_CHUNKS_ACT = crate::Reg<vid_num_chunks_act::VID_NUM_CHUNKS_ACT_SPEC>;
#[doc = "NA"]
pub mod vid_num_chunks_act;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](vid_null_size_act::R)."]
pub type VID_NULL_SIZE_ACT = crate::Reg<vid_null_size_act::VID_NULL_SIZE_ACT_SPEC>;
#[doc = "NA"]
pub mod vid_null_size_act;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](vid_hsa_time_act::R)."]
pub type VID_HSA_TIME_ACT = crate::Reg<vid_hsa_time_act::VID_HSA_TIME_ACT_SPEC>;
#[doc = "NA"]
pub mod vid_hsa_time_act;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](vid_hbp_time_act::R)."]
pub type VID_HBP_TIME_ACT = crate::Reg<vid_hbp_time_act::VID_HBP_TIME_ACT_SPEC>;
#[doc = "NA"]
pub mod vid_hbp_time_act;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](vid_hline_time_act::R)."]
pub type VID_HLINE_TIME_ACT = crate::Reg<vid_hline_time_act::VID_HLINE_TIME_ACT_SPEC>;
#[doc = "NA"]
pub mod vid_hline_time_act;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](vid_vsa_lines_act::R)."]
pub type VID_VSA_LINES_ACT = crate::Reg<vid_vsa_lines_act::VID_VSA_LINES_ACT_SPEC>;
#[doc = "NA"]
pub mod vid_vsa_lines_act;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](vid_vbp_lines_act::R)."]
pub type VID_VBP_LINES_ACT = crate::Reg<vid_vbp_lines_act::VID_VBP_LINES_ACT_SPEC>;
#[doc = "NA"]
pub mod vid_vbp_lines_act;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](vid_vfp_lines_act::R)."]
pub type VID_VFP_LINES_ACT = crate::Reg<vid_vfp_lines_act::VID_VFP_LINES_ACT_SPEC>;
#[doc = "NA"]
pub mod vid_vfp_lines_act;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](vid_vactive_lines_act::R)."]
pub type VID_VACTIVE_LINES_ACT = crate::Reg<vid_vactive_lines_act::VID_VACTIVE_LINES_ACT_SPEC>;
#[doc = "NA"]
pub mod vid_vactive_lines_act;
#[doc = "NA\n\nRead-only, reset value `0x0001_0005`. Fields: [`R`](vid_pkt_status::R)."]
pub type VID_PKT_STATUS = crate::Reg<vid_pkt_status::VID_PKT_STATUS_SPEC>;
#[doc = "NA"]
pub mod vid_pkt_status;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](sdf_3d_act::R)."]
pub type SDF_3D_ACT = crate::Reg<sdf_3d_act::SDF_3D_ACT_SPEC>;
#[doc = "NA"]
pub mod sdf_3d_act;
