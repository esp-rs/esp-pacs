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
    #[doc = "0x00 - version control register"]
    #[inline(always)]
    pub const fn ver_date(self) -> VER_DATE {
        unsafe { <VER_DATE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - isp clk control register"]
    #[inline(always)]
    pub const fn clk_en(self) -> CLK_EN {
        unsafe { <CLK_EN>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - isp module enable control register"]
    #[inline(always)]
    pub const fn cntl(self) -> CNTL {
        unsafe { <CNTL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - header hsync interval control register"]
    #[inline(always)]
    pub const fn hsync_cnt(self) -> HSYNC_CNT {
        unsafe { <HSYNC_CNT>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - frame control parameter register"]
    #[inline(always)]
    pub const fn frame_cfg(self) -> FRAME_CFG {
        unsafe { <FRAME_CFG>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - ccm coef register 0"]
    #[inline(always)]
    pub const fn ccm_coef0(self) -> CCM_COEF0 {
        unsafe { <CCM_COEF0>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - ccm coef register 1"]
    #[inline(always)]
    pub const fn ccm_coef1(self) -> CCM_COEF1 {
        unsafe { <CCM_COEF1>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - ccm coef register 3"]
    #[inline(always)]
    pub const fn ccm_coef3(self) -> CCM_COEF3 {
        unsafe { <CCM_COEF3>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - ccm coef register 4"]
    #[inline(always)]
    pub const fn ccm_coef4(self) -> CCM_COEF4 {
        unsafe { <CCM_COEF4>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - ccm coef register 5"]
    #[inline(always)]
    pub const fn ccm_coef5(self) -> CCM_COEF5 {
        unsafe { <CCM_COEF5>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - bf pix2matrix ctrl"]
    #[inline(always)]
    pub const fn bf_matrix_ctrl(self) -> BF_MATRIX_CTRL {
        unsafe { <BF_MATRIX_CTRL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - bf denoising level control register"]
    #[inline(always)]
    pub const fn bf_sigma(self) -> BF_SIGMA {
        unsafe { <BF_SIGMA>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - bf gau template register 0"]
    #[inline(always)]
    pub const fn bf_gau0(self) -> BF_GAU0 {
        unsafe { <BF_GAU0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - bf gau template register 1"]
    #[inline(always)]
    pub const fn bf_gau1(self) -> BF_GAU1 {
        unsafe { <BF_GAU1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - DPC mode control register"]
    #[inline(always)]
    pub const fn dpc_ctrl(self) -> DPC_CTRL {
        unsafe { <DPC_CTRL>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - DPC parameter config register"]
    #[inline(always)]
    pub const fn dpc_conf(self) -> DPC_CONF {
        unsafe { <DPC_CONF>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - dpc pix2matrix ctrl"]
    #[inline(always)]
    pub const fn dpc_matrix_ctrl(self) -> DPC_MATRIX_CTRL {
        unsafe { <DPC_MATRIX_CTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - DPC dead-pix number register"]
    #[inline(always)]
    pub const fn dpc_deadpix_cnt(self) -> DPC_DEADPIX_CNT {
        unsafe { <DPC_DEADPIX_CNT>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - LUT command register"]
    #[inline(always)]
    pub const fn lut_cmd(self) -> LUT_CMD {
        unsafe { <LUT_CMD>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - LUT write data register"]
    #[inline(always)]
    pub const fn lut_wdata(self) -> LUT_WDATA {
        unsafe { <LUT_WDATA>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - LUT read data register"]
    #[inline(always)]
    pub const fn lut_rdata(self) -> LUT_RDATA {
        unsafe { <LUT_RDATA>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - LSC point in x-direction"]
    #[inline(always)]
    pub const fn lsc_tablesize(self) -> LSC_TABLESIZE {
        unsafe { <LSC_TABLESIZE>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - demosaic pix2matrix ctrl"]
    #[inline(always)]
    pub const fn demosaic_matrix_ctrl(self) -> DEMOSAIC_MATRIX_CTRL {
        unsafe { <DEMOSAIC_MATRIX_CTRL>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - demosaic gradient select ratio"]
    #[inline(always)]
    pub const fn demosaic_grad_ratio(self) -> DEMOSAIC_GRAD_RATIO {
        unsafe { <DEMOSAIC_GRAD_RATIO>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - median pix2matrix ctrl"]
    #[inline(always)]
    pub const fn median_matrix_ctrl(self) -> MEDIAN_MATRIX_CTRL {
        unsafe { <MEDIAN_MATRIX_CTRL>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - raw interrupt register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - masked interrupt register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - gamma control register"]
    #[inline(always)]
    pub const fn gamma_ctrl(self) -> GAMMA_CTRL {
        unsafe { <GAMMA_CTRL>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - point of Y-axis of r channel gamma curve register 1"]
    #[inline(always)]
    pub const fn gamma_ry1(self) -> GAMMA_RY1 {
        unsafe { <GAMMA_RY1>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - point of Y-axis of r channel gamma curve register 2"]
    #[inline(always)]
    pub const fn gamma_ry2(self) -> GAMMA_RY2 {
        unsafe { <GAMMA_RY2>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - point of Y-axis of r channel gamma curve register 3"]
    #[inline(always)]
    pub const fn gamma_ry3(self) -> GAMMA_RY3 {
        unsafe { <GAMMA_RY3>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - point of Y-axis of r channel gamma curve register 4"]
    #[inline(always)]
    pub const fn gamma_ry4(self) -> GAMMA_RY4 {
        unsafe { <GAMMA_RY4>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - point of Y-axis of g channel gamma curve register 1"]
    #[inline(always)]
    pub const fn gamma_gy1(self) -> GAMMA_GY1 {
        unsafe { <GAMMA_GY1>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - point of Y-axis of g channel gamma curve register 2"]
    #[inline(always)]
    pub const fn gamma_gy2(self) -> GAMMA_GY2 {
        unsafe { <GAMMA_GY2>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - point of Y-axis of g channel gamma curve register 3"]
    #[inline(always)]
    pub const fn gamma_gy3(self) -> GAMMA_GY3 {
        unsafe { <GAMMA_GY3>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - point of Y-axis of g channel gamma curve register 4"]
    #[inline(always)]
    pub const fn gamma_gy4(self) -> GAMMA_GY4 {
        unsafe { <GAMMA_GY4>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - point of Y-axis of b channel gamma curve register 1"]
    #[inline(always)]
    pub const fn gamma_by1(self) -> GAMMA_BY1 {
        unsafe { <GAMMA_BY1>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - point of Y-axis of b channel gamma curve register 2"]
    #[inline(always)]
    pub const fn gamma_by2(self) -> GAMMA_BY2 {
        unsafe { <GAMMA_BY2>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - point of Y-axis of b channel gamma curve register 3"]
    #[inline(always)]
    pub const fn gamma_by3(self) -> GAMMA_BY3 {
        unsafe { <GAMMA_BY3>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - point of Y-axis of b channel gamma curve register 4"]
    #[inline(always)]
    pub const fn gamma_by4(self) -> GAMMA_BY4 {
        unsafe { <GAMMA_BY4>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - point of X-axis of r channel gamma curve register 1"]
    #[inline(always)]
    pub const fn gamma_rx1(self) -> GAMMA_RX1 {
        unsafe { <GAMMA_RX1>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - point of X-axis of r channel gamma curve register 2"]
    #[inline(always)]
    pub const fn gamma_rx2(self) -> GAMMA_RX2 {
        unsafe { <GAMMA_RX2>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - point of X-axis of g channel gamma curve register 1"]
    #[inline(always)]
    pub const fn gamma_gx1(self) -> GAMMA_GX1 {
        unsafe { <GAMMA_GX1>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - point of X-axis of g channel gamma curve register 2"]
    #[inline(always)]
    pub const fn gamma_gx2(self) -> GAMMA_GX2 {
        unsafe { <GAMMA_GX2>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - point of X-axis of b channel gamma curve register 1"]
    #[inline(always)]
    pub const fn gamma_bx1(self) -> GAMMA_BX1 {
        unsafe { <GAMMA_BX1>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - point of X-axis of b channel gamma curve register 2"]
    #[inline(always)]
    pub const fn gamma_bx2(self) -> GAMMA_BX2 {
        unsafe { <GAMMA_BX2>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - ae control register"]
    #[inline(always)]
    pub const fn ae_ctrl(self) -> AE_CTRL {
        unsafe { <AE_CTRL>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - ae monitor control register"]
    #[inline(always)]
    pub const fn ae_monitor(self) -> AE_MONITOR {
        unsafe { <AE_MONITOR>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - ae window register in x-direction"]
    #[inline(always)]
    pub const fn ae_bx(self) -> AE_BX {
        unsafe { <AE_BX>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - ae window register in y-direction"]
    #[inline(always)]
    pub const fn ae_by(self) -> AE_BY {
        unsafe { <AE_BY>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - ae sub-window pix num register"]
    #[inline(always)]
    pub const fn ae_winpixnum(self) -> AE_WINPIXNUM {
        unsafe { <AE_WINPIXNUM>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - reciprocal of ae sub-window pixel number"]
    #[inline(always)]
    pub const fn ae_win_reciprocal(self) -> AE_WIN_RECIPROCAL {
        unsafe { <AE_WIN_RECIPROCAL>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - ae statistic result register 0"]
    #[inline(always)]
    pub const fn ae_block_mean_0(self) -> AE_BLOCK_MEAN_0 {
        unsafe { <AE_BLOCK_MEAN_0>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - ae statistic result register 1"]
    #[inline(always)]
    pub const fn ae_block_mean_1(self) -> AE_BLOCK_MEAN_1 {
        unsafe { <AE_BLOCK_MEAN_1>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - ae statistic result register 2"]
    #[inline(always)]
    pub const fn ae_block_mean_2(self) -> AE_BLOCK_MEAN_2 {
        unsafe { <AE_BLOCK_MEAN_2>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - ae statistic result register 3"]
    #[inline(always)]
    pub const fn ae_block_mean_3(self) -> AE_BLOCK_MEAN_3 {
        unsafe { <AE_BLOCK_MEAN_3>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - ae statistic result register 4"]
    #[inline(always)]
    pub const fn ae_block_mean_4(self) -> AE_BLOCK_MEAN_4 {
        unsafe { <AE_BLOCK_MEAN_4>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - ae statistic result register 5"]
    #[inline(always)]
    pub const fn ae_block_mean_5(self) -> AE_BLOCK_MEAN_5 {
        unsafe { <AE_BLOCK_MEAN_5>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - ae statistic result register 6"]
    #[inline(always)]
    pub const fn ae_block_mean_6(self) -> AE_BLOCK_MEAN_6 {
        unsafe { <AE_BLOCK_MEAN_6>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - sharp control register 0"]
    #[inline(always)]
    pub const fn sharp_ctrl0(self) -> SHARP_CTRL0 {
        unsafe { <SHARP_CTRL0>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - sharp usm config register 0"]
    #[inline(always)]
    pub const fn sharp_filter0(self) -> SHARP_FILTER0 {
        unsafe { <SHARP_FILTER0>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - sharp usm config register 1"]
    #[inline(always)]
    pub const fn sharp_filter1(self) -> SHARP_FILTER1 {
        unsafe { <SHARP_FILTER1>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - sharp usm config register 2"]
    #[inline(always)]
    pub const fn sharp_filter2(self) -> SHARP_FILTER2 {
        unsafe { <SHARP_FILTER2>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - sharp pix2matrix ctrl"]
    #[inline(always)]
    pub const fn sharp_matrix_ctrl(self) -> SHARP_MATRIX_CTRL {
        unsafe { <SHARP_MATRIX_CTRL>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - sharp control register 1"]
    #[inline(always)]
    pub const fn sharp_ctrl1(self) -> SHARP_CTRL1 {
        unsafe { <SHARP_CTRL1>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - isp dma source trans control register"]
    #[inline(always)]
    pub const fn dma_cntl(self) -> DMA_CNTL {
        unsafe { <DMA_CNTL>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - isp dma source total raw number set register"]
    #[inline(always)]
    pub const fn dma_raw_data(self) -> DMA_RAW_DATA {
        unsafe { <DMA_RAW_DATA>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - isp cam source control register"]
    #[inline(always)]
    pub const fn cam_cntl(self) -> CAM_CNTL {
        unsafe { <CAM_CNTL>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - isp cam source config register"]
    #[inline(always)]
    pub const fn cam_conf(self) -> CAM_CONF {
        unsafe { <CAM_CONF>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - af control register 0"]
    #[inline(always)]
    pub const fn af_ctrl0(self) -> AF_CTRL0 {
        unsafe { <AF_CTRL0>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - af control register 1"]
    #[inline(always)]
    pub const fn af_ctrl1(self) -> AF_CTRL1 {
        unsafe { <AF_CTRL1>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - af gen threshold control register"]
    #[inline(always)]
    pub const fn af_gen_th_ctrl(self) -> AF_GEN_TH_CTRL {
        unsafe { <AF_GEN_TH_CTRL>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - af monitor user sum threshold register"]
    #[inline(always)]
    pub const fn af_env_user_th_sum(self) -> AF_ENV_USER_TH_SUM {
        unsafe { <AF_ENV_USER_TH_SUM>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - af monitor user lum threshold register"]
    #[inline(always)]
    pub const fn af_env_user_th_lum(self) -> AF_ENV_USER_TH_LUM {
        unsafe { <AF_ENV_USER_TH_LUM>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - af threshold register"]
    #[inline(always)]
    pub const fn af_threshold(self) -> AF_THRESHOLD {
        unsafe { <AF_THRESHOLD>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - h-scale of af window a register"]
    #[inline(always)]
    pub const fn af_hscale_a(self) -> AF_HSCALE_A {
        unsafe { <AF_HSCALE_A>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - v-scale of af window a register"]
    #[inline(always)]
    pub const fn af_vscale_a(self) -> AF_VSCALE_A {
        unsafe { <AF_VSCALE_A>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - h-scale of af window b register"]
    #[inline(always)]
    pub const fn af_hscale_b(self) -> AF_HSCALE_B {
        unsafe { <AF_HSCALE_B>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - v-scale of af window b register"]
    #[inline(always)]
    pub const fn af_vscale_b(self) -> AF_VSCALE_B {
        unsafe { <AF_VSCALE_B>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - v-scale of af window c register"]
    #[inline(always)]
    pub const fn af_hscale_c(self) -> AF_HSCALE_C {
        unsafe { <AF_HSCALE_C>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - v-scale of af window c register"]
    #[inline(always)]
    pub const fn af_vscale_c(self) -> AF_VSCALE_C {
        unsafe { <AF_VSCALE_C>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - result of sum of af window a"]
    #[inline(always)]
    pub const fn af_sum_a(self) -> AF_SUM_A {
        unsafe { <AF_SUM_A>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - result of sum of af window b"]
    #[inline(always)]
    pub const fn af_sum_b(self) -> AF_SUM_B {
        unsafe { <AF_SUM_B>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - result of sum of af window c"]
    #[inline(always)]
    pub const fn af_sum_c(self) -> AF_SUM_C {
        unsafe { <AF_SUM_C>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - result of lum of af window a"]
    #[inline(always)]
    pub const fn af_lum_a(self) -> AF_LUM_A {
        unsafe { <AF_LUM_A>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - result of lum of af window b"]
    #[inline(always)]
    pub const fn af_lum_b(self) -> AF_LUM_B {
        unsafe { <AF_LUM_B>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - result of lum of af window c"]
    #[inline(always)]
    pub const fn af_lum_c(self) -> AF_LUM_C {
        unsafe { <AF_LUM_C>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - awb mode control register"]
    #[inline(always)]
    pub const fn awb_mode(self) -> AWB_MODE {
        unsafe { <AWB_MODE>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - h-scale of awb window"]
    #[inline(always)]
    pub const fn awb_hscale(self) -> AWB_HSCALE {
        unsafe { <AWB_HSCALE>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - v-scale of awb window"]
    #[inline(always)]
    pub const fn awb_vscale(self) -> AWB_VSCALE {
        unsafe { <AWB_VSCALE>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - awb lum threshold register"]
    #[inline(always)]
    pub const fn awb_th_lum(self) -> AWB_TH_LUM {
        unsafe { <AWB_TH_LUM>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - awb r/g threshold register"]
    #[inline(always)]
    pub const fn awb_th_rg(self) -> AWB_TH_RG {
        unsafe { <AWB_TH_RG>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - awb b/g threshold register"]
    #[inline(always)]
    pub const fn awb_th_bg(self) -> AWB_TH_BG {
        unsafe { <AWB_TH_BG>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - result of awb white point number"]
    #[inline(always)]
    pub const fn awb0_white_cnt(self) -> AWB0_WHITE_CNT {
        unsafe { <AWB0_WHITE_CNT>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - result of accumulate of r channel of all white points"]
    #[inline(always)]
    pub const fn awb0_acc_r(self) -> AWB0_ACC_R {
        unsafe { <AWB0_ACC_R>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - result of accumulate of g channel of all white points"]
    #[inline(always)]
    pub const fn awb0_acc_g(self) -> AWB0_ACC_G {
        unsafe { <AWB0_ACC_G>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - result of accumulate of b channel of all white points"]
    #[inline(always)]
    pub const fn awb0_acc_b(self) -> AWB0_ACC_B {
        unsafe { <AWB0_ACC_B>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - color control register"]
    #[inline(always)]
    pub const fn color_ctrl(self) -> COLOR_CTRL {
        unsafe { <COLOR_CTRL>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - blc black level register"]
    #[inline(always)]
    pub const fn blc_value(self) -> BLC_VALUE {
        unsafe { <BLC_VALUE>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - blc stretch control register"]
    #[inline(always)]
    pub const fn blc_ctrl0(self) -> BLC_CTRL0 {
        unsafe { <BLC_CTRL0>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - blc window control register"]
    #[inline(always)]
    pub const fn blc_ctrl1(self) -> BLC_CTRL1 {
        unsafe { <BLC_CTRL1>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - blc black threshold control register"]
    #[inline(always)]
    pub const fn blc_ctrl2(self) -> BLC_CTRL2 {
        unsafe { <BLC_CTRL2>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - results of the average of black window"]
    #[inline(always)]
    pub const fn blc_mean(self) -> BLC_MEAN {
        unsafe { <BLC_MEAN>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a4 - histogram mode control register"]
    #[inline(always)]
    pub const fn hist_mode(self) -> HIST_MODE {
        unsafe { <HIST_MODE>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1a8 - histogram rgb to gray coefficients register"]
    #[inline(always)]
    pub const fn hist_coeff(self) -> HIST_COEFF {
        unsafe { <HIST_COEFF>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - histogram window offsets register"]
    #[inline(always)]
    pub const fn hist_offs(self) -> HIST_OFFS {
        unsafe { <HIST_OFFS>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x1b0 - histogram sub-window size register"]
    #[inline(always)]
    pub const fn hist_size(self) -> HIST_SIZE {
        unsafe { <HIST_SIZE>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x1b4 - histogram bin control register 0"]
    #[inline(always)]
    pub const fn hist_seg0(self) -> HIST_SEG0 {
        unsafe { <HIST_SEG0>::from_ptr(self.ptr.wrapping_add(436).cast()) }
    }
    #[doc = "0x1b8 - histogram bin control register 1"]
    #[inline(always)]
    pub const fn hist_seg1(self) -> HIST_SEG1 {
        unsafe { <HIST_SEG1>::from_ptr(self.ptr.wrapping_add(440).cast()) }
    }
    #[doc = "0x1bc - histogram bin control register 2"]
    #[inline(always)]
    pub const fn hist_seg2(self) -> HIST_SEG2 {
        unsafe { <HIST_SEG2>::from_ptr(self.ptr.wrapping_add(444).cast()) }
    }
    #[doc = "0x1c0 - histogram bin control register 3"]
    #[inline(always)]
    pub const fn hist_seg3(self) -> HIST_SEG3 {
        unsafe { <HIST_SEG3>::from_ptr(self.ptr.wrapping_add(448).cast()) }
    }
    #[doc = "0x1c4 - histogram sub-window weight register 0"]
    #[inline(always)]
    pub const fn hist_weight0(self) -> HIST_WEIGHT0 {
        unsafe { <HIST_WEIGHT0>::from_ptr(self.ptr.wrapping_add(452).cast()) }
    }
    #[doc = "0x1c8 - histogram sub-window weight register 1"]
    #[inline(always)]
    pub const fn hist_weight1(self) -> HIST_WEIGHT1 {
        unsafe { <HIST_WEIGHT1>::from_ptr(self.ptr.wrapping_add(456).cast()) }
    }
    #[doc = "0x1cc - histogram sub-window weight register 2"]
    #[inline(always)]
    pub const fn hist_weight2(self) -> HIST_WEIGHT2 {
        unsafe { <HIST_WEIGHT2>::from_ptr(self.ptr.wrapping_add(460).cast()) }
    }
    #[doc = "0x1d0 - histogram sub-window weight register 3"]
    #[inline(always)]
    pub const fn hist_weight3(self) -> HIST_WEIGHT3 {
        unsafe { <HIST_WEIGHT3>::from_ptr(self.ptr.wrapping_add(464).cast()) }
    }
    #[doc = "0x1d4 - histogram sub-window weight register 4"]
    #[inline(always)]
    pub const fn hist_weight4(self) -> HIST_WEIGHT4 {
        unsafe { <HIST_WEIGHT4>::from_ptr(self.ptr.wrapping_add(468).cast()) }
    }
    #[doc = "0x1d8 - histogram sub-window weight register 5"]
    #[inline(always)]
    pub const fn hist_weight5(self) -> HIST_WEIGHT5 {
        unsafe { <HIST_WEIGHT5>::from_ptr(self.ptr.wrapping_add(472).cast()) }
    }
    #[doc = "0x1dc - histogram sub-window weight register 6"]
    #[inline(always)]
    pub const fn hist_weight6(self) -> HIST_WEIGHT6 {
        unsafe { <HIST_WEIGHT6>::from_ptr(self.ptr.wrapping_add(476).cast()) }
    }
    #[doc = "0x1e0 - result of histogram bin 0"]
    #[inline(always)]
    pub const fn hist_bin0(self) -> HIST_BIN0 {
        unsafe { <HIST_BIN0>::from_ptr(self.ptr.wrapping_add(480).cast()) }
    }
    #[doc = "0x1e4 - result of histogram bin 1"]
    #[inline(always)]
    pub const fn hist_bin1(self) -> HIST_BIN1 {
        unsafe { <HIST_BIN1>::from_ptr(self.ptr.wrapping_add(484).cast()) }
    }
    #[doc = "0x1e8 - result of histogram bin 2"]
    #[inline(always)]
    pub const fn hist_bin2(self) -> HIST_BIN2 {
        unsafe { <HIST_BIN2>::from_ptr(self.ptr.wrapping_add(488).cast()) }
    }
    #[doc = "0x1ec - result of histogram bin 3"]
    #[inline(always)]
    pub const fn hist_bin3(self) -> HIST_BIN3 {
        unsafe { <HIST_BIN3>::from_ptr(self.ptr.wrapping_add(492).cast()) }
    }
    #[doc = "0x1f0 - result of histogram bin 4"]
    #[inline(always)]
    pub const fn hist_bin4(self) -> HIST_BIN4 {
        unsafe { <HIST_BIN4>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f4 - result of histogram bin 5"]
    #[inline(always)]
    pub const fn hist_bin5(self) -> HIST_BIN5 {
        unsafe { <HIST_BIN5>::from_ptr(self.ptr.wrapping_add(500).cast()) }
    }
    #[doc = "0x1f8 - result of histogram bin 6"]
    #[inline(always)]
    pub const fn hist_bin6(self) -> HIST_BIN6 {
        unsafe { <HIST_BIN6>::from_ptr(self.ptr.wrapping_add(504).cast()) }
    }
    #[doc = "0x1fc - result of histogram bin 7"]
    #[inline(always)]
    pub const fn hist_bin7(self) -> HIST_BIN7 {
        unsafe { <HIST_BIN7>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
    #[doc = "0x200 - result of histogram bin 8"]
    #[inline(always)]
    pub const fn hist_bin8(self) -> HIST_BIN8 {
        unsafe { <HIST_BIN8>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x204 - result of histogram bin 9"]
    #[inline(always)]
    pub const fn hist_bin9(self) -> HIST_BIN9 {
        unsafe { <HIST_BIN9>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
    #[doc = "0x208 - result of histogram bin 10"]
    #[inline(always)]
    pub const fn hist_bin10(self) -> HIST_BIN10 {
        unsafe { <HIST_BIN10>::from_ptr(self.ptr.wrapping_add(520).cast()) }
    }
    #[doc = "0x20c - result of histogram bin 11"]
    #[inline(always)]
    pub const fn hist_bin11(self) -> HIST_BIN11 {
        unsafe { <HIST_BIN11>::from_ptr(self.ptr.wrapping_add(524).cast()) }
    }
    #[doc = "0x210 - result of histogram bin 12"]
    #[inline(always)]
    pub const fn hist_bin12(self) -> HIST_BIN12 {
        unsafe { <HIST_BIN12>::from_ptr(self.ptr.wrapping_add(528).cast()) }
    }
    #[doc = "0x214 - result of histogram bin 13"]
    #[inline(always)]
    pub const fn hist_bin13(self) -> HIST_BIN13 {
        unsafe { <HIST_BIN13>::from_ptr(self.ptr.wrapping_add(532).cast()) }
    }
    #[doc = "0x218 - result of histogram bin 14"]
    #[inline(always)]
    pub const fn hist_bin14(self) -> HIST_BIN14 {
        unsafe { <HIST_BIN14>::from_ptr(self.ptr.wrapping_add(536).cast()) }
    }
    #[doc = "0x21c - result of histogram bin 15"]
    #[inline(always)]
    pub const fn hist_bin15(self) -> HIST_BIN15 {
        unsafe { <HIST_BIN15>::from_ptr(self.ptr.wrapping_add(540).cast()) }
    }
    #[doc = "0x220 - mem aux control register 0"]
    #[inline(always)]
    pub const fn mem_aux_ctrl_0(self) -> MEM_AUX_CTRL_0 {
        unsafe { <MEM_AUX_CTRL_0>::from_ptr(self.ptr.wrapping_add(544).cast()) }
    }
    #[doc = "0x224 - mem aux control register 1"]
    #[inline(always)]
    pub const fn mem_aux_ctrl_1(self) -> MEM_AUX_CTRL_1 {
        unsafe { <MEM_AUX_CTRL_1>::from_ptr(self.ptr.wrapping_add(548).cast()) }
    }
    #[doc = "0x228 - mem aux control register 2"]
    #[inline(always)]
    pub const fn mem_aux_ctrl_2(self) -> MEM_AUX_CTRL_2 {
        unsafe { <MEM_AUX_CTRL_2>::from_ptr(self.ptr.wrapping_add(552).cast()) }
    }
    #[doc = "0x22c - mem aux control register 3"]
    #[inline(always)]
    pub const fn mem_aux_ctrl_3(self) -> MEM_AUX_CTRL_3 {
        unsafe { <MEM_AUX_CTRL_3>::from_ptr(self.ptr.wrapping_add(556).cast()) }
    }
    #[doc = "0x230 - mem aux control register 4"]
    #[inline(always)]
    pub const fn mem_aux_ctrl_4(self) -> MEM_AUX_CTRL_4 {
        unsafe { <MEM_AUX_CTRL_4>::from_ptr(self.ptr.wrapping_add(560).cast()) }
    }
    #[doc = "0x234 - yuv format control register"]
    #[inline(always)]
    pub const fn yuv_format(self) -> YUV_FORMAT {
        unsafe { <YUV_FORMAT>::from_ptr(self.ptr.wrapping_add(564).cast()) }
    }
    #[doc = "0x238 - rdn eco cs register"]
    #[inline(always)]
    pub const fn rdn_eco_cs(self) -> RDN_ECO_CS {
        unsafe { <RDN_ECO_CS>::from_ptr(self.ptr.wrapping_add(568).cast()) }
    }
    #[doc = "0x23c - rdn eco all low register"]
    #[inline(always)]
    pub const fn rdn_eco_low(self) -> RDN_ECO_LOW {
        unsafe { <RDN_ECO_LOW>::from_ptr(self.ptr.wrapping_add(572).cast()) }
    }
    #[doc = "0x240 - rdn eco all high register"]
    #[inline(always)]
    pub const fn rdn_eco_high(self) -> RDN_ECO_HIGH {
        unsafe { <RDN_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(576).cast()) }
    }
    #[doc = "0x244 - isp_crop ctrl register"]
    #[inline(always)]
    pub const fn crop_ctrl(self) -> CROP_CTRL {
        unsafe { <CROP_CTRL>::from_ptr(self.ptr.wrapping_add(580).cast()) }
    }
    #[doc = "0x248 - isp_crop row capture range register"]
    #[inline(always)]
    pub const fn crop_y_capture(self) -> CROP_Y_CAPTURE {
        unsafe { <CROP_Y_CAPTURE>::from_ptr(self.ptr.wrapping_add(584).cast()) }
    }
    #[doc = "0x24c - isp_crop col capture range register"]
    #[inline(always)]
    pub const fn crop_x_capture(self) -> CROP_X_CAPTURE {
        unsafe { <CROP_X_CAPTURE>::from_ptr(self.ptr.wrapping_add(588).cast()) }
    }
    #[doc = "0x250 - crop error state register"]
    #[inline(always)]
    pub const fn crop_err_st(self) -> CROP_ERR_ST {
        unsafe { <CROP_ERR_ST>::from_ptr(self.ptr.wrapping_add(592).cast()) }
    }
    #[doc = "0x254 - white balance red gain register 0"]
    #[inline(always)]
    pub const fn wbg_coef_r(self) -> WBG_COEF_R {
        unsafe { <WBG_COEF_R>::from_ptr(self.ptr.wrapping_add(596).cast()) }
    }
    #[doc = "0x258 - white balance green gain register 0"]
    #[inline(always)]
    pub const fn wbg_coef_g(self) -> WBG_COEF_G {
        unsafe { <WBG_COEF_G>::from_ptr(self.ptr.wrapping_add(600).cast()) }
    }
    #[doc = "0x25c - white balance blue gain register 0"]
    #[inline(always)]
    pub const fn wbg_coef_b(self) -> WBG_COEF_B {
        unsafe { <WBG_COEF_B>::from_ptr(self.ptr.wrapping_add(604).cast()) }
    }
    #[doc = "0x260 - color control register"]
    #[inline(always)]
    pub const fn color_hue_ctrl(self) -> COLOR_HUE_CTRL {
        unsafe { <COLOR_HUE_CTRL>::from_ptr(self.ptr.wrapping_add(608).cast()) }
    }
    #[doc = "0x264 - awb window register in x-direction"]
    #[inline(always)]
    pub const fn awb_bx(self) -> AWB_BX {
        unsafe { <AWB_BX>::from_ptr(self.ptr.wrapping_add(612).cast()) }
    }
    #[doc = "0x268 - awb window register in y-direction"]
    #[inline(always)]
    pub const fn awb_by(self) -> AWB_BY {
        unsafe { <AWB_BY>::from_ptr(self.ptr.wrapping_add(616).cast()) }
    }
    #[doc = "0x26c - awb window register in y-direction"]
    #[inline(always)]
    pub const fn state(self) -> STATE {
        unsafe { <STATE>::from_ptr(self.ptr.wrapping_add(620).cast()) }
    }
    #[doc = "0x270 - shadow register ctrl register"]
    #[inline(always)]
    pub const fn shadow_reg_ctrl(self) -> SHADOW_REG_CTRL {
        unsafe { <SHADOW_REG_CTRL>::from_ptr(self.ptr.wrapping_add(624).cast()) }
    }
}
#[doc = "version control register\n\nRead-write, reset value `0x2021_0608`. Fields: [`R`](ver_date::R), [`W`](ver_date::W)."]
pub type VER_DATE = crate::Reg<ver_date::VER_DATE_SPEC>;
#[doc = "version control register"]
pub mod ver_date;
#[doc = "isp clk control register\n\nRead-write, reset value `0`. Fields: [`R`](clk_en::R), [`W`](clk_en::W)."]
pub type CLK_EN = crate::Reg<clk_en::CLK_EN_SPEC>;
#[doc = "isp clk control register"]
pub mod clk_en;
#[doc = "isp module enable control register\n\nRead-write, reset value `0x4000_2442`. Fields: [`R`](cntl::R), [`W`](cntl::W)."]
pub type CNTL = crate::Reg<cntl::CNTL_SPEC>;
#[doc = "isp module enable control register"]
pub mod cntl;
#[doc = "header hsync interval control register\n\nRead-write, reset value `0x07`. Fields: [`R`](hsync_cnt::R), [`W`](hsync_cnt::W)."]
pub type HSYNC_CNT = crate::Reg<hsync_cnt::HSYNC_CNT_SPEC>;
#[doc = "header hsync interval control register"]
pub mod hsync_cnt;
#[doc = "frame control parameter register\n\nRead-write, reset value `0x601e_01e0`. Fields: [`R`](frame_cfg::R), [`W`](frame_cfg::W)."]
pub type FRAME_CFG = crate::Reg<frame_cfg::FRAME_CFG_SPEC>;
#[doc = "frame control parameter register"]
pub mod frame_cfg;
#[doc = "ccm coef register 0\n\nRead-write, reset value `0x0100`. Fields: [`R`](ccm_coef0::R), [`W`](ccm_coef0::W)."]
pub type CCM_COEF0 = crate::Reg<ccm_coef0::CCM_COEF0_SPEC>;
#[doc = "ccm coef register 0"]
pub mod ccm_coef0;
#[doc = "ccm coef register 1\n\nRead-write, reset value `0`. Fields: [`R`](ccm_coef1::R), [`W`](ccm_coef1::W)."]
pub type CCM_COEF1 = crate::Reg<ccm_coef1::CCM_COEF1_SPEC>;
#[doc = "ccm coef register 1"]
pub mod ccm_coef1;
#[doc = "ccm coef register 3\n\nRead-write, reset value `0x0100`. Fields: [`R`](ccm_coef3::R), [`W`](ccm_coef3::W)."]
pub type CCM_COEF3 = crate::Reg<ccm_coef3::CCM_COEF3_SPEC>;
#[doc = "ccm coef register 3"]
pub mod ccm_coef3;
#[doc = "ccm coef register 4\n\nRead-write, reset value `0`. Fields: [`R`](ccm_coef4::R), [`W`](ccm_coef4::W)."]
pub type CCM_COEF4 = crate::Reg<ccm_coef4::CCM_COEF4_SPEC>;
#[doc = "ccm coef register 4"]
pub mod ccm_coef4;
#[doc = "ccm coef register 5\n\nRead-write, reset value `0x0100`. Fields: [`R`](ccm_coef5::R), [`W`](ccm_coef5::W)."]
pub type CCM_COEF5 = crate::Reg<ccm_coef5::CCM_COEF5_SPEC>;
#[doc = "ccm coef register 5"]
pub mod ccm_coef5;
#[doc = "bf pix2matrix ctrl\n\nRead-write, reset value `0`. Fields: [`R`](bf_matrix_ctrl::R), [`W`](bf_matrix_ctrl::W)."]
pub type BF_MATRIX_CTRL = crate::Reg<bf_matrix_ctrl::BF_MATRIX_CTRL_SPEC>;
#[doc = "bf pix2matrix ctrl"]
pub mod bf_matrix_ctrl;
#[doc = "bf denoising level control register\n\nRead-write, reset value `0x02`. Fields: [`R`](bf_sigma::R), [`W`](bf_sigma::W)."]
pub type BF_SIGMA = crate::Reg<bf_sigma::BF_SIGMA_SPEC>;
#[doc = "bf denoising level control register"]
pub mod bf_sigma;
#[doc = "bf gau template register 0\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](bf_gau0::R), [`W`](bf_gau0::W)."]
pub type BF_GAU0 = crate::Reg<bf_gau0::BF_GAU0_SPEC>;
#[doc = "bf gau template register 0"]
pub mod bf_gau0;
#[doc = "bf gau template register 1\n\nRead-write, reset value `0x0f`. Fields: [`R`](bf_gau1::R), [`W`](bf_gau1::W)."]
pub type BF_GAU1 = crate::Reg<bf_gau1::BF_GAU1_SPEC>;
#[doc = "bf gau template register 1"]
pub mod bf_gau1;
#[doc = "DPC mode control register\n\nRead-write, reset value `0x04`. Fields: [`R`](dpc_ctrl::R), [`W`](dpc_ctrl::W)."]
pub type DPC_CTRL = crate::Reg<dpc_ctrl::DPC_CTRL_SPEC>;
#[doc = "DPC mode control register"]
pub mod dpc_ctrl;
#[doc = "DPC parameter config register\n\nRead-write, reset value `0x0410_3030`. Fields: [`R`](dpc_conf::R), [`W`](dpc_conf::W)."]
pub type DPC_CONF = crate::Reg<dpc_conf::DPC_CONF_SPEC>;
#[doc = "DPC parameter config register"]
pub mod dpc_conf;
#[doc = "dpc pix2matrix ctrl\n\nRead-write, reset value `0`. Fields: [`R`](dpc_matrix_ctrl::R), [`W`](dpc_matrix_ctrl::W)."]
pub type DPC_MATRIX_CTRL = crate::Reg<dpc_matrix_ctrl::DPC_MATRIX_CTRL_SPEC>;
#[doc = "dpc pix2matrix ctrl"]
pub mod dpc_matrix_ctrl;
#[doc = "DPC dead-pix number register\n\nRead-only, reset value `0`. Fields: [`R`](dpc_deadpix_cnt::R)."]
pub type DPC_DEADPIX_CNT = crate::Reg<dpc_deadpix_cnt::DPC_DEADPIX_CNT_SPEC>;
#[doc = "DPC dead-pix number register"]
pub mod dpc_deadpix_cnt;
#[doc = "LUT command register\n\nWrite-only, reset value `0`. Fields: [`W`](lut_cmd::W)."]
pub type LUT_CMD = crate::Reg<lut_cmd::LUT_CMD_SPEC>;
#[doc = "LUT command register"]
pub mod lut_cmd;
#[doc = "LUT write data register\n\nRead-write, reset value `0`. Fields: [`R`](lut_wdata::R), [`W`](lut_wdata::W)."]
pub type LUT_WDATA = crate::Reg<lut_wdata::LUT_WDATA_SPEC>;
#[doc = "LUT write data register"]
pub mod lut_wdata;
#[doc = "LUT read data register\n\nRead-only, reset value `0`. Fields: [`R`](lut_rdata::R)."]
pub type LUT_RDATA = crate::Reg<lut_rdata::LUT_RDATA_SPEC>;
#[doc = "LUT read data register"]
pub mod lut_rdata;
#[doc = "LSC point in x-direction\n\nRead-write, reset value `0x1f`. Fields: [`R`](lsc_tablesize::R), [`W`](lsc_tablesize::W)."]
pub type LSC_TABLESIZE = crate::Reg<lsc_tablesize::LSC_TABLESIZE_SPEC>;
#[doc = "LSC point in x-direction"]
pub mod lsc_tablesize;
#[doc = "demosaic pix2matrix ctrl\n\nRead-write, reset value `0`. Fields: [`R`](demosaic_matrix_ctrl::R), [`W`](demosaic_matrix_ctrl::W)."]
pub type DEMOSAIC_MATRIX_CTRL = crate::Reg<demosaic_matrix_ctrl::DEMOSAIC_MATRIX_CTRL_SPEC>;
#[doc = "demosaic pix2matrix ctrl"]
pub mod demosaic_matrix_ctrl;
#[doc = "demosaic gradient select ratio\n\nRead-write, reset value `0x10`. Fields: [`R`](demosaic_grad_ratio::R), [`W`](demosaic_grad_ratio::W)."]
pub type DEMOSAIC_GRAD_RATIO = crate::Reg<demosaic_grad_ratio::DEMOSAIC_GRAD_RATIO_SPEC>;
#[doc = "demosaic gradient select ratio"]
pub mod demosaic_grad_ratio;
#[doc = "median pix2matrix ctrl\n\nRead-write, reset value `0`. Fields: [`R`](median_matrix_ctrl::R), [`W`](median_matrix_ctrl::W)."]
pub type MEDIAN_MATRIX_CTRL = crate::Reg<median_matrix_ctrl::MEDIAN_MATRIX_CTRL_SPEC>;
#[doc = "median pix2matrix ctrl"]
pub mod median_matrix_ctrl;
#[doc = "raw interrupt register\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "raw interrupt register"]
pub mod int_raw;
#[doc = "masked interrupt register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "masked interrupt register"]
pub mod int_st;
#[doc = "interrupt enable register\n\nRead-write, reset value `0xc3`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "interrupt enable register"]
pub mod int_ena;
#[doc = "interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "interrupt clear register"]
pub mod int_clr;
#[doc = "gamma control register\n\nRead-write, reset value `0x0e`. Fields: [`R`](gamma_ctrl::R), [`W`](gamma_ctrl::W)."]
pub type GAMMA_CTRL = crate::Reg<gamma_ctrl::GAMMA_CTRL_SPEC>;
#[doc = "gamma control register"]
pub mod gamma_ctrl;
#[doc = "point of Y-axis of r channel gamma curve register 1\n\nRead-write, reset value `0x1020_3040`. Fields: [`R`](gamma_ry1::R), [`W`](gamma_ry1::W)."]
pub type GAMMA_RY1 = crate::Reg<gamma_ry1::GAMMA_RY1_SPEC>;
#[doc = "point of Y-axis of r channel gamma curve register 1"]
pub mod gamma_ry1;
#[doc = "point of Y-axis of r channel gamma curve register 2\n\nRead-write, reset value `0x5060_7080`. Fields: [`R`](gamma_ry2::R), [`W`](gamma_ry2::W)."]
pub type GAMMA_RY2 = crate::Reg<gamma_ry2::GAMMA_RY2_SPEC>;
#[doc = "point of Y-axis of r channel gamma curve register 2"]
pub mod gamma_ry2;
#[doc = "point of Y-axis of r channel gamma curve register 3\n\nRead-write, reset value `0x90a0_b0c0`. Fields: [`R`](gamma_ry3::R), [`W`](gamma_ry3::W)."]
pub type GAMMA_RY3 = crate::Reg<gamma_ry3::GAMMA_RY3_SPEC>;
#[doc = "point of Y-axis of r channel gamma curve register 3"]
pub mod gamma_ry3;
#[doc = "point of Y-axis of r channel gamma curve register 4\n\nRead-write, reset value `0xd0e0_f0ff`. Fields: [`R`](gamma_ry4::R), [`W`](gamma_ry4::W)."]
pub type GAMMA_RY4 = crate::Reg<gamma_ry4::GAMMA_RY4_SPEC>;
#[doc = "point of Y-axis of r channel gamma curve register 4"]
pub mod gamma_ry4;
#[doc = "point of Y-axis of g channel gamma curve register 1\n\nRead-write, reset value `0x1020_3040`. Fields: [`R`](gamma_gy1::R), [`W`](gamma_gy1::W)."]
pub type GAMMA_GY1 = crate::Reg<gamma_gy1::GAMMA_GY1_SPEC>;
#[doc = "point of Y-axis of g channel gamma curve register 1"]
pub mod gamma_gy1;
#[doc = "point of Y-axis of g channel gamma curve register 2\n\nRead-write, reset value `0x5060_7080`. Fields: [`R`](gamma_gy2::R), [`W`](gamma_gy2::W)."]
pub type GAMMA_GY2 = crate::Reg<gamma_gy2::GAMMA_GY2_SPEC>;
#[doc = "point of Y-axis of g channel gamma curve register 2"]
pub mod gamma_gy2;
#[doc = "point of Y-axis of g channel gamma curve register 3\n\nRead-write, reset value `0x90a0_b0c0`. Fields: [`R`](gamma_gy3::R), [`W`](gamma_gy3::W)."]
pub type GAMMA_GY3 = crate::Reg<gamma_gy3::GAMMA_GY3_SPEC>;
#[doc = "point of Y-axis of g channel gamma curve register 3"]
pub mod gamma_gy3;
#[doc = "point of Y-axis of g channel gamma curve register 4\n\nRead-write, reset value `0xd0e0_f0ff`. Fields: [`R`](gamma_gy4::R), [`W`](gamma_gy4::W)."]
pub type GAMMA_GY4 = crate::Reg<gamma_gy4::GAMMA_GY4_SPEC>;
#[doc = "point of Y-axis of g channel gamma curve register 4"]
pub mod gamma_gy4;
#[doc = "point of Y-axis of b channel gamma curve register 1\n\nRead-write, reset value `0x1020_3040`. Fields: [`R`](gamma_by1::R), [`W`](gamma_by1::W)."]
pub type GAMMA_BY1 = crate::Reg<gamma_by1::GAMMA_BY1_SPEC>;
#[doc = "point of Y-axis of b channel gamma curve register 1"]
pub mod gamma_by1;
#[doc = "point of Y-axis of b channel gamma curve register 2\n\nRead-write, reset value `0x5060_7080`. Fields: [`R`](gamma_by2::R), [`W`](gamma_by2::W)."]
pub type GAMMA_BY2 = crate::Reg<gamma_by2::GAMMA_BY2_SPEC>;
#[doc = "point of Y-axis of b channel gamma curve register 2"]
pub mod gamma_by2;
#[doc = "point of Y-axis of b channel gamma curve register 3\n\nRead-write, reset value `0x90a0_b0c0`. Fields: [`R`](gamma_by3::R), [`W`](gamma_by3::W)."]
pub type GAMMA_BY3 = crate::Reg<gamma_by3::GAMMA_BY3_SPEC>;
#[doc = "point of Y-axis of b channel gamma curve register 3"]
pub mod gamma_by3;
#[doc = "point of Y-axis of b channel gamma curve register 4\n\nRead-write, reset value `0xd0e0_f0ff`. Fields: [`R`](gamma_by4::R), [`W`](gamma_by4::W)."]
pub type GAMMA_BY4 = crate::Reg<gamma_by4::GAMMA_BY4_SPEC>;
#[doc = "point of Y-axis of b channel gamma curve register 4"]
pub mod gamma_by4;
#[doc = "point of X-axis of r channel gamma curve register 1\n\nRead-write, reset value `0x0092_4924`. Fields: [`R`](gamma_rx1::R), [`W`](gamma_rx1::W)."]
pub type GAMMA_RX1 = crate::Reg<gamma_rx1::GAMMA_RX1_SPEC>;
#[doc = "point of X-axis of r channel gamma curve register 1"]
pub mod gamma_rx1;
#[doc = "point of X-axis of r channel gamma curve register 2\n\nRead-write, reset value `0x0092_4924`. Fields: [`R`](gamma_rx2::R), [`W`](gamma_rx2::W)."]
pub type GAMMA_RX2 = crate::Reg<gamma_rx2::GAMMA_RX2_SPEC>;
#[doc = "point of X-axis of r channel gamma curve register 2"]
pub mod gamma_rx2;
#[doc = "point of X-axis of g channel gamma curve register 1\n\nRead-write, reset value `0x0092_4924`. Fields: [`R`](gamma_gx1::R), [`W`](gamma_gx1::W)."]
pub type GAMMA_GX1 = crate::Reg<gamma_gx1::GAMMA_GX1_SPEC>;
#[doc = "point of X-axis of g channel gamma curve register 1"]
pub mod gamma_gx1;
#[doc = "point of X-axis of g channel gamma curve register 2\n\nRead-write, reset value `0x0092_4924`. Fields: [`R`](gamma_gx2::R), [`W`](gamma_gx2::W)."]
pub type GAMMA_GX2 = crate::Reg<gamma_gx2::GAMMA_GX2_SPEC>;
#[doc = "point of X-axis of g channel gamma curve register 2"]
pub mod gamma_gx2;
#[doc = "point of X-axis of b channel gamma curve register 1\n\nRead-write, reset value `0x0092_4924`. Fields: [`R`](gamma_bx1::R), [`W`](gamma_bx1::W)."]
pub type GAMMA_BX1 = crate::Reg<gamma_bx1::GAMMA_BX1_SPEC>;
#[doc = "point of X-axis of b channel gamma curve register 1"]
pub mod gamma_bx1;
#[doc = "point of X-axis of b channel gamma curve register 2\n\nRead-write, reset value `0x0092_4924`. Fields: [`R`](gamma_bx2::R), [`W`](gamma_bx2::W)."]
pub type GAMMA_BX2 = crate::Reg<gamma_bx2::GAMMA_BX2_SPEC>;
#[doc = "point of X-axis of b channel gamma curve register 2"]
pub mod gamma_bx2;
#[doc = "ae control register\n\nRead-write, reset value `0`. Fields: [`R`](ae_ctrl::R), [`W`](ae_ctrl::W)."]
pub type AE_CTRL = crate::Reg<ae_ctrl::AE_CTRL_SPEC>;
#[doc = "ae control register"]
pub mod ae_ctrl;
#[doc = "ae monitor control register\n\nRead-write, reset value `0`. Fields: [`R`](ae_monitor::R), [`W`](ae_monitor::W)."]
pub type AE_MONITOR = crate::Reg<ae_monitor::AE_MONITOR_SPEC>;
#[doc = "ae monitor control register"]
pub mod ae_monitor;
#[doc = "ae window register in x-direction\n\nRead-write, reset value `0x0180`. Fields: [`R`](ae_bx::R), [`W`](ae_bx::W)."]
pub type AE_BX = crate::Reg<ae_bx::AE_BX_SPEC>;
#[doc = "ae window register in x-direction"]
pub mod ae_bx;
#[doc = "ae window register in y-direction\n\nRead-write, reset value `0xd8`. Fields: [`R`](ae_by::R), [`W`](ae_by::W)."]
pub type AE_BY = crate::Reg<ae_by::AE_BY_SPEC>;
#[doc = "ae window register in y-direction"]
pub mod ae_by;
#[doc = "ae sub-window pix num register\n\nRead-write, reset value `0x0001_4400`. Fields: [`R`](ae_winpixnum::R), [`W`](ae_winpixnum::W)."]
pub type AE_WINPIXNUM = crate::Reg<ae_winpixnum::AE_WINPIXNUM_SPEC>;
#[doc = "ae sub-window pix num register"]
pub mod ae_winpixnum;
#[doc = "reciprocal of ae sub-window pixel number\n\nRead-write, reset value `0`. Fields: [`R`](ae_win_reciprocal::R), [`W`](ae_win_reciprocal::W)."]
pub type AE_WIN_RECIPROCAL = crate::Reg<ae_win_reciprocal::AE_WIN_RECIPROCAL_SPEC>;
#[doc = "reciprocal of ae sub-window pixel number"]
pub mod ae_win_reciprocal;
#[doc = "ae statistic result register 0\n\nRead-only, reset value `0`. Fields: [`R`](ae_block_mean_0::R)."]
pub type AE_BLOCK_MEAN_0 = crate::Reg<ae_block_mean_0::AE_BLOCK_MEAN_0_SPEC>;
#[doc = "ae statistic result register 0"]
pub mod ae_block_mean_0;
#[doc = "ae statistic result register 1\n\nRead-only, reset value `0`. Fields: [`R`](ae_block_mean_1::R)."]
pub type AE_BLOCK_MEAN_1 = crate::Reg<ae_block_mean_1::AE_BLOCK_MEAN_1_SPEC>;
#[doc = "ae statistic result register 1"]
pub mod ae_block_mean_1;
#[doc = "ae statistic result register 2\n\nRead-only, reset value `0`. Fields: [`R`](ae_block_mean_2::R)."]
pub type AE_BLOCK_MEAN_2 = crate::Reg<ae_block_mean_2::AE_BLOCK_MEAN_2_SPEC>;
#[doc = "ae statistic result register 2"]
pub mod ae_block_mean_2;
#[doc = "ae statistic result register 3\n\nRead-only, reset value `0`. Fields: [`R`](ae_block_mean_3::R)."]
pub type AE_BLOCK_MEAN_3 = crate::Reg<ae_block_mean_3::AE_BLOCK_MEAN_3_SPEC>;
#[doc = "ae statistic result register 3"]
pub mod ae_block_mean_3;
#[doc = "ae statistic result register 4\n\nRead-only, reset value `0`. Fields: [`R`](ae_block_mean_4::R)."]
pub type AE_BLOCK_MEAN_4 = crate::Reg<ae_block_mean_4::AE_BLOCK_MEAN_4_SPEC>;
#[doc = "ae statistic result register 4"]
pub mod ae_block_mean_4;
#[doc = "ae statistic result register 5\n\nRead-only, reset value `0`. Fields: [`R`](ae_block_mean_5::R)."]
pub type AE_BLOCK_MEAN_5 = crate::Reg<ae_block_mean_5::AE_BLOCK_MEAN_5_SPEC>;
#[doc = "ae statistic result register 5"]
pub mod ae_block_mean_5;
#[doc = "ae statistic result register 6\n\nRead-only, reset value `0`. Fields: [`R`](ae_block_mean_6::R)."]
pub type AE_BLOCK_MEAN_6 = crate::Reg<ae_block_mean_6::AE_BLOCK_MEAN_6_SPEC>;
#[doc = "ae statistic result register 6"]
pub mod ae_block_mean_6;
#[doc = "sharp control register 0\n\nRead-write, reset value `0`. Fields: [`R`](sharp_ctrl0::R), [`W`](sharp_ctrl0::W)."]
pub type SHARP_CTRL0 = crate::Reg<sharp_ctrl0::SHARP_CTRL0_SPEC>;
#[doc = "sharp control register 0"]
pub mod sharp_ctrl0;
#[doc = "sharp usm config register 0\n\nRead-write, reset value `0x0441`. Fields: [`R`](sharp_filter0::R), [`W`](sharp_filter0::W)."]
pub type SHARP_FILTER0 = crate::Reg<sharp_filter0::SHARP_FILTER0_SPEC>;
#[doc = "sharp usm config register 0"]
pub mod sharp_filter0;
#[doc = "sharp usm config register 1\n\nRead-write, reset value `0x0882`. Fields: [`R`](sharp_filter1::R), [`W`](sharp_filter1::W)."]
pub type SHARP_FILTER1 = crate::Reg<sharp_filter1::SHARP_FILTER1_SPEC>;
#[doc = "sharp usm config register 1"]
pub mod sharp_filter1;
#[doc = "sharp usm config register 2\n\nRead-write, reset value `0x0441`. Fields: [`R`](sharp_filter2::R), [`W`](sharp_filter2::W)."]
pub type SHARP_FILTER2 = crate::Reg<sharp_filter2::SHARP_FILTER2_SPEC>;
#[doc = "sharp usm config register 2"]
pub mod sharp_filter2;
#[doc = "sharp pix2matrix ctrl\n\nRead-write, reset value `0`. Fields: [`R`](sharp_matrix_ctrl::R), [`W`](sharp_matrix_ctrl::W)."]
pub type SHARP_MATRIX_CTRL = crate::Reg<sharp_matrix_ctrl::SHARP_MATRIX_CTRL_SPEC>;
#[doc = "sharp pix2matrix ctrl"]
pub mod sharp_matrix_ctrl;
#[doc = "sharp control register 1\n\nRead-only, reset value `0`. Fields: [`R`](sharp_ctrl1::R)."]
pub type SHARP_CTRL1 = crate::Reg<sharp_ctrl1::SHARP_CTRL1_SPEC>;
#[doc = "sharp control register 1"]
pub mod sharp_ctrl1;
#[doc = "isp dma source trans control register\n\nRead-write, reset value `0x0010_80a8`. Fields: [`R`](dma_cntl::R), [`W`](dma_cntl::W)."]
pub type DMA_CNTL = crate::Reg<dma_cntl::DMA_CNTL_SPEC>;
#[doc = "isp dma source trans control register"]
pub mod dma_cntl;
#[doc = "isp dma source total raw number set register\n\nRead-write, reset value `0`. Fields: [`R`](dma_raw_data::R), [`W`](dma_raw_data::W)."]
pub type DMA_RAW_DATA = crate::Reg<dma_raw_data::DMA_RAW_DATA_SPEC>;
#[doc = "isp dma source total raw number set register"]
pub mod dma_raw_data;
#[doc = "isp cam source control register\n\nRead-write, reset value `0x04`. Fields: [`R`](cam_cntl::R), [`W`](cam_cntl::W)."]
pub type CAM_CNTL = crate::Reg<cam_cntl::CAM_CNTL_SPEC>;
#[doc = "isp cam source control register"]
pub mod cam_cntl;
#[doc = "isp cam source config register\n\nRead-write, reset value `0xa8`. Fields: [`R`](cam_conf::R), [`W`](cam_conf::W)."]
pub type CAM_CONF = crate::Reg<cam_conf::CAM_CONF_SPEC>;
#[doc = "isp cam source config register"]
pub mod cam_conf;
#[doc = "af control register 0\n\nRead-write, reset value `0`. Fields: [`R`](af_ctrl0::R), [`W`](af_ctrl0::W)."]
pub type AF_CTRL0 = crate::Reg<af_ctrl0::AF_CTRL0_SPEC>;
#[doc = "af control register 0"]
pub mod af_ctrl0;
#[doc = "af control register 1\n\nRead-write, reset value `0`. Fields: [`R`](af_ctrl1::R), [`W`](af_ctrl1::W)."]
pub type AF_CTRL1 = crate::Reg<af_ctrl1::AF_CTRL1_SPEC>;
#[doc = "af control register 1"]
pub mod af_ctrl1;
#[doc = "af gen threshold control register\n\nRead-write, reset value `0x0440_0080`. Fields: [`R`](af_gen_th_ctrl::R), [`W`](af_gen_th_ctrl::W)."]
pub type AF_GEN_TH_CTRL = crate::Reg<af_gen_th_ctrl::AF_GEN_TH_CTRL_SPEC>;
#[doc = "af gen threshold control register"]
pub mod af_gen_th_ctrl;
#[doc = "af monitor user sum threshold register\n\nRead-write, reset value `0`. Fields: [`R`](af_env_user_th_sum::R), [`W`](af_env_user_th_sum::W)."]
pub type AF_ENV_USER_TH_SUM = crate::Reg<af_env_user_th_sum::AF_ENV_USER_TH_SUM_SPEC>;
#[doc = "af monitor user sum threshold register"]
pub mod af_env_user_th_sum;
#[doc = "af monitor user lum threshold register\n\nRead-write, reset value `0`. Fields: [`R`](af_env_user_th_lum::R), [`W`](af_env_user_th_lum::W)."]
pub type AF_ENV_USER_TH_LUM = crate::Reg<af_env_user_th_lum::AF_ENV_USER_TH_LUM_SPEC>;
#[doc = "af monitor user lum threshold register"]
pub mod af_env_user_th_lum;
#[doc = "af threshold register\n\nRead-write, reset value `0x0100`. Fields: [`R`](af_threshold::R), [`W`](af_threshold::W)."]
pub type AF_THRESHOLD = crate::Reg<af_threshold::AF_THRESHOLD_SPEC>;
#[doc = "af threshold register"]
pub mod af_threshold;
#[doc = "h-scale of af window a register\n\nRead-write, reset value `0x0001_0080`. Fields: [`R`](af_hscale_a::R), [`W`](af_hscale_a::W)."]
pub type AF_HSCALE_A = crate::Reg<af_hscale_a::AF_HSCALE_A_SPEC>;
#[doc = "h-scale of af window a register"]
pub mod af_hscale_a;
#[doc = "v-scale of af window a register\n\nRead-write, reset value `0x0001_0080`. Fields: [`R`](af_vscale_a::R), [`W`](af_vscale_a::W)."]
pub type AF_VSCALE_A = crate::Reg<af_vscale_a::AF_VSCALE_A_SPEC>;
#[doc = "v-scale of af window a register"]
pub mod af_vscale_a;
#[doc = "h-scale of af window b register\n\nRead-write, reset value `0x0001_0080`. Fields: [`R`](af_hscale_b::R), [`W`](af_hscale_b::W)."]
pub type AF_HSCALE_B = crate::Reg<af_hscale_b::AF_HSCALE_B_SPEC>;
#[doc = "h-scale of af window b register"]
pub mod af_hscale_b;
#[doc = "v-scale of af window b register\n\nRead-write, reset value `0x0001_0080`. Fields: [`R`](af_vscale_b::R), [`W`](af_vscale_b::W)."]
pub type AF_VSCALE_B = crate::Reg<af_vscale_b::AF_VSCALE_B_SPEC>;
#[doc = "v-scale of af window b register"]
pub mod af_vscale_b;
#[doc = "v-scale of af window c register\n\nRead-write, reset value `0x0001_0080`. Fields: [`R`](af_hscale_c::R), [`W`](af_hscale_c::W)."]
pub type AF_HSCALE_C = crate::Reg<af_hscale_c::AF_HSCALE_C_SPEC>;
#[doc = "v-scale of af window c register"]
pub mod af_hscale_c;
#[doc = "v-scale of af window c register\n\nRead-write, reset value `0x0001_0080`. Fields: [`R`](af_vscale_c::R), [`W`](af_vscale_c::W)."]
pub type AF_VSCALE_C = crate::Reg<af_vscale_c::AF_VSCALE_C_SPEC>;
#[doc = "v-scale of af window c register"]
pub mod af_vscale_c;
#[doc = "result of sum of af window a\n\nRead-only, reset value `0`. Fields: [`R`](af_sum_a::R)."]
pub type AF_SUM_A = crate::Reg<af_sum_a::AF_SUM_A_SPEC>;
#[doc = "result of sum of af window a"]
pub mod af_sum_a;
#[doc = "result of sum of af window b\n\nRead-only, reset value `0`. Fields: [`R`](af_sum_b::R)."]
pub type AF_SUM_B = crate::Reg<af_sum_b::AF_SUM_B_SPEC>;
#[doc = "result of sum of af window b"]
pub mod af_sum_b;
#[doc = "result of sum of af window c\n\nRead-only, reset value `0`. Fields: [`R`](af_sum_c::R)."]
pub type AF_SUM_C = crate::Reg<af_sum_c::AF_SUM_C_SPEC>;
#[doc = "result of sum of af window c"]
pub mod af_sum_c;
#[doc = "result of lum of af window a\n\nRead-only, reset value `0`. Fields: [`R`](af_lum_a::R)."]
pub type AF_LUM_A = crate::Reg<af_lum_a::AF_LUM_A_SPEC>;
#[doc = "result of lum of af window a"]
pub mod af_lum_a;
#[doc = "result of lum of af window b\n\nRead-only, reset value `0`. Fields: [`R`](af_lum_b::R)."]
pub type AF_LUM_B = crate::Reg<af_lum_b::AF_LUM_B_SPEC>;
#[doc = "result of lum of af window b"]
pub mod af_lum_b;
#[doc = "result of lum of af window c\n\nRead-only, reset value `0`. Fields: [`R`](af_lum_c::R)."]
pub type AF_LUM_C = crate::Reg<af_lum_c::AF_LUM_C_SPEC>;
#[doc = "result of lum of af window c"]
pub mod af_lum_c;
#[doc = "awb mode control register\n\nRead-write, reset value `0x03`. Fields: [`R`](awb_mode::R), [`W`](awb_mode::W)."]
pub type AWB_MODE = crate::Reg<awb_mode::AWB_MODE_SPEC>;
#[doc = "awb mode control register"]
pub mod awb_mode;
#[doc = "h-scale of awb window\n\nRead-write, reset value `0x077f`. Fields: [`R`](awb_hscale::R), [`W`](awb_hscale::W)."]
pub type AWB_HSCALE = crate::Reg<awb_hscale::AWB_HSCALE_SPEC>;
#[doc = "h-scale of awb window"]
pub mod awb_hscale;
#[doc = "v-scale of awb window\n\nRead-write, reset value `0x0437`. Fields: [`R`](awb_vscale::R), [`W`](awb_vscale::W)."]
pub type AWB_VSCALE = crate::Reg<awb_vscale::AWB_VSCALE_SPEC>;
#[doc = "v-scale of awb window"]
pub mod awb_vscale;
#[doc = "awb lum threshold register\n\nRead-write, reset value `0x02fd_0000`. Fields: [`R`](awb_th_lum::R), [`W`](awb_th_lum::W)."]
pub type AWB_TH_LUM = crate::Reg<awb_th_lum::AWB_TH_LUM_SPEC>;
#[doc = "awb lum threshold register"]
pub mod awb_th_lum;
#[doc = "awb r/g threshold register\n\nRead-write, reset value `0x03ff_0000`. Fields: [`R`](awb_th_rg::R), [`W`](awb_th_rg::W)."]
pub type AWB_TH_RG = crate::Reg<awb_th_rg::AWB_TH_RG_SPEC>;
#[doc = "awb r/g threshold register"]
pub mod awb_th_rg;
#[doc = "awb b/g threshold register\n\nRead-write, reset value `0x03ff_0000`. Fields: [`R`](awb_th_bg::R), [`W`](awb_th_bg::W)."]
pub type AWB_TH_BG = crate::Reg<awb_th_bg::AWB_TH_BG_SPEC>;
#[doc = "awb b/g threshold register"]
pub mod awb_th_bg;
#[doc = "result of awb white point number\n\nRead-only, reset value `0`. Fields: [`R`](awb0_white_cnt::R)."]
pub type AWB0_WHITE_CNT = crate::Reg<awb0_white_cnt::AWB0_WHITE_CNT_SPEC>;
#[doc = "result of awb white point number"]
pub mod awb0_white_cnt;
#[doc = "result of accumulate of r channel of all white points\n\nRead-only, reset value `0`. Fields: [`R`](awb0_acc_r::R)."]
pub type AWB0_ACC_R = crate::Reg<awb0_acc_r::AWB0_ACC_R_SPEC>;
#[doc = "result of accumulate of r channel of all white points"]
pub mod awb0_acc_r;
#[doc = "result of accumulate of g channel of all white points\n\nRead-only, reset value `0`. Fields: [`R`](awb0_acc_g::R)."]
pub type AWB0_ACC_G = crate::Reg<awb0_acc_g::AWB0_ACC_G_SPEC>;
#[doc = "result of accumulate of g channel of all white points"]
pub mod awb0_acc_g;
#[doc = "result of accumulate of b channel of all white points\n\nRead-only, reset value `0`. Fields: [`R`](awb0_acc_b::R)."]
pub type AWB0_ACC_B = crate::Reg<awb0_acc_b::AWB0_ACC_B_SPEC>;
#[doc = "result of accumulate of b channel of all white points"]
pub mod awb0_acc_b;
#[doc = "color control register\n\nRead-write, reset value `0x0080_0080`. Fields: [`R`](color_ctrl::R), [`W`](color_ctrl::W)."]
pub type COLOR_CTRL = crate::Reg<color_ctrl::COLOR_CTRL_SPEC>;
#[doc = "color control register"]
pub mod color_ctrl;
#[doc = "blc black level register\n\nRead-write, reset value `0`. Fields: [`R`](blc_value::R), [`W`](blc_value::W)."]
pub type BLC_VALUE = crate::Reg<blc_value::BLC_VALUE_SPEC>;
#[doc = "blc black level register"]
pub mod blc_value;
#[doc = "blc stretch control register\n\nRead-write, reset value `0`. Fields: [`R`](blc_ctrl0::R), [`W`](blc_ctrl0::W)."]
pub type BLC_CTRL0 = crate::Reg<blc_ctrl0::BLC_CTRL0_SPEC>;
#[doc = "blc stretch control register"]
pub mod blc_ctrl0;
#[doc = "blc window control register\n\nRead-write, reset value `0`. Fields: [`R`](blc_ctrl1::R), [`W`](blc_ctrl1::W)."]
pub type BLC_CTRL1 = crate::Reg<blc_ctrl1::BLC_CTRL1_SPEC>;
#[doc = "blc window control register"]
pub mod blc_ctrl1;
#[doc = "blc black threshold control register\n\nRead-write, reset value `0`. Fields: [`R`](blc_ctrl2::R), [`W`](blc_ctrl2::W)."]
pub type BLC_CTRL2 = crate::Reg<blc_ctrl2::BLC_CTRL2_SPEC>;
#[doc = "blc black threshold control register"]
pub mod blc_ctrl2;
#[doc = "results of the average of black window\n\nRead-only, reset value `0`. Fields: [`R`](blc_mean::R)."]
pub type BLC_MEAN = crate::Reg<blc_mean::BLC_MEAN_SPEC>;
#[doc = "results of the average of black window"]
pub mod blc_mean;
#[doc = "histogram mode control register\n\nRead-write, reset value `0x04`. Fields: [`R`](hist_mode::R), [`W`](hist_mode::W)."]
pub type HIST_MODE = crate::Reg<hist_mode::HIST_MODE_SPEC>;
#[doc = "histogram mode control register"]
pub mod hist_mode;
#[doc = "histogram rgb to gray coefficients register\n\nRead-write, reset value `0x0055_5555`. Fields: [`R`](hist_coeff::R), [`W`](hist_coeff::W)."]
pub type HIST_COEFF = crate::Reg<hist_coeff::HIST_COEFF_SPEC>;
#[doc = "histogram rgb to gray coefficients register"]
pub mod hist_coeff;
#[doc = "histogram window offsets register\n\nRead-write, reset value `0`. Fields: [`R`](hist_offs::R), [`W`](hist_offs::W)."]
pub type HIST_OFFS = crate::Reg<hist_offs::HIST_OFFS_SPEC>;
#[doc = "histogram window offsets register"]
pub mod hist_offs;
#[doc = "histogram sub-window size register\n\nRead-write, reset value `0x0012_0020`. Fields: [`R`](hist_size::R), [`W`](hist_size::W)."]
pub type HIST_SIZE = crate::Reg<hist_size::HIST_SIZE_SPEC>;
#[doc = "histogram sub-window size register"]
pub mod hist_size;
#[doc = "histogram bin control register 0\n\nRead-write, reset value `0x1020_3040`. Fields: [`R`](hist_seg0::R), [`W`](hist_seg0::W)."]
pub type HIST_SEG0 = crate::Reg<hist_seg0::HIST_SEG0_SPEC>;
#[doc = "histogram bin control register 0"]
pub mod hist_seg0;
#[doc = "histogram bin control register 1\n\nRead-write, reset value `0x5060_7080`. Fields: [`R`](hist_seg1::R), [`W`](hist_seg1::W)."]
pub type HIST_SEG1 = crate::Reg<hist_seg1::HIST_SEG1_SPEC>;
#[doc = "histogram bin control register 1"]
pub mod hist_seg1;
#[doc = "histogram bin control register 2\n\nRead-write, reset value `0x90a0_b0c0`. Fields: [`R`](hist_seg2::R), [`W`](hist_seg2::W)."]
pub type HIST_SEG2 = crate::Reg<hist_seg2::HIST_SEG2_SPEC>;
#[doc = "histogram bin control register 2"]
pub mod hist_seg2;
#[doc = "histogram bin control register 3\n\nRead-write, reset value `0x00d0_e0f0`. Fields: [`R`](hist_seg3::R), [`W`](hist_seg3::W)."]
pub type HIST_SEG3 = crate::Reg<hist_seg3::HIST_SEG3_SPEC>;
#[doc = "histogram bin control register 3"]
pub mod hist_seg3;
#[doc = "histogram sub-window weight register 0\n\nRead-write, reset value `0x0101_0101`. Fields: [`R`](hist_weight0::R), [`W`](hist_weight0::W)."]
pub type HIST_WEIGHT0 = crate::Reg<hist_weight0::HIST_WEIGHT0_SPEC>;
#[doc = "histogram sub-window weight register 0"]
pub mod hist_weight0;
#[doc = "histogram sub-window weight register 1\n\nRead-write, reset value `0x0101_0101`. Fields: [`R`](hist_weight1::R), [`W`](hist_weight1::W)."]
pub type HIST_WEIGHT1 = crate::Reg<hist_weight1::HIST_WEIGHT1_SPEC>;
#[doc = "histogram sub-window weight register 1"]
pub mod hist_weight1;
#[doc = "histogram sub-window weight register 2\n\nRead-write, reset value `0x0101_0101`. Fields: [`R`](hist_weight2::R), [`W`](hist_weight2::W)."]
pub type HIST_WEIGHT2 = crate::Reg<hist_weight2::HIST_WEIGHT2_SPEC>;
#[doc = "histogram sub-window weight register 2"]
pub mod hist_weight2;
#[doc = "histogram sub-window weight register 3\n\nRead-write, reset value `0xe801_0101`. Fields: [`R`](hist_weight3::R), [`W`](hist_weight3::W)."]
pub type HIST_WEIGHT3 = crate::Reg<hist_weight3::HIST_WEIGHT3_SPEC>;
#[doc = "histogram sub-window weight register 3"]
pub mod hist_weight3;
#[doc = "histogram sub-window weight register 4\n\nRead-write, reset value `0x0101_0101`. Fields: [`R`](hist_weight4::R), [`W`](hist_weight4::W)."]
pub type HIST_WEIGHT4 = crate::Reg<hist_weight4::HIST_WEIGHT4_SPEC>;
#[doc = "histogram sub-window weight register 4"]
pub mod hist_weight4;
#[doc = "histogram sub-window weight register 5\n\nRead-write, reset value `0x0101_0101`. Fields: [`R`](hist_weight5::R), [`W`](hist_weight5::W)."]
pub type HIST_WEIGHT5 = crate::Reg<hist_weight5::HIST_WEIGHT5_SPEC>;
#[doc = "histogram sub-window weight register 5"]
pub mod hist_weight5;
#[doc = "histogram sub-window weight register 6\n\nRead-write, reset value `0x01`. Fields: [`R`](hist_weight6::R), [`W`](hist_weight6::W)."]
pub type HIST_WEIGHT6 = crate::Reg<hist_weight6::HIST_WEIGHT6_SPEC>;
#[doc = "histogram sub-window weight register 6"]
pub mod hist_weight6;
#[doc = "result of histogram bin 0\n\nRead-only, reset value `0`. Fields: [`R`](hist_bin0::R)."]
pub type HIST_BIN0 = crate::Reg<hist_bin0::HIST_BIN0_SPEC>;
#[doc = "result of histogram bin 0"]
pub mod hist_bin0;
#[doc = "result of histogram bin 1\n\nRead-only, reset value `0`. Fields: [`R`](hist_bin1::R)."]
pub type HIST_BIN1 = crate::Reg<hist_bin1::HIST_BIN1_SPEC>;
#[doc = "result of histogram bin 1"]
pub mod hist_bin1;
#[doc = "result of histogram bin 2\n\nRead-only, reset value `0`. Fields: [`R`](hist_bin2::R)."]
pub type HIST_BIN2 = crate::Reg<hist_bin2::HIST_BIN2_SPEC>;
#[doc = "result of histogram bin 2"]
pub mod hist_bin2;
#[doc = "result of histogram bin 3\n\nRead-only, reset value `0`. Fields: [`R`](hist_bin3::R)."]
pub type HIST_BIN3 = crate::Reg<hist_bin3::HIST_BIN3_SPEC>;
#[doc = "result of histogram bin 3"]
pub mod hist_bin3;
#[doc = "result of histogram bin 4\n\nRead-only, reset value `0`. Fields: [`R`](hist_bin4::R)."]
pub type HIST_BIN4 = crate::Reg<hist_bin4::HIST_BIN4_SPEC>;
#[doc = "result of histogram bin 4"]
pub mod hist_bin4;
#[doc = "result of histogram bin 5\n\nRead-only, reset value `0`. Fields: [`R`](hist_bin5::R)."]
pub type HIST_BIN5 = crate::Reg<hist_bin5::HIST_BIN5_SPEC>;
#[doc = "result of histogram bin 5"]
pub mod hist_bin5;
#[doc = "result of histogram bin 6\n\nRead-only, reset value `0`. Fields: [`R`](hist_bin6::R)."]
pub type HIST_BIN6 = crate::Reg<hist_bin6::HIST_BIN6_SPEC>;
#[doc = "result of histogram bin 6"]
pub mod hist_bin6;
#[doc = "result of histogram bin 7\n\nRead-only, reset value `0`. Fields: [`R`](hist_bin7::R)."]
pub type HIST_BIN7 = crate::Reg<hist_bin7::HIST_BIN7_SPEC>;
#[doc = "result of histogram bin 7"]
pub mod hist_bin7;
#[doc = "result of histogram bin 8\n\nRead-only, reset value `0`. Fields: [`R`](hist_bin8::R)."]
pub type HIST_BIN8 = crate::Reg<hist_bin8::HIST_BIN8_SPEC>;
#[doc = "result of histogram bin 8"]
pub mod hist_bin8;
#[doc = "result of histogram bin 9\n\nRead-only, reset value `0`. Fields: [`R`](hist_bin9::R)."]
pub type HIST_BIN9 = crate::Reg<hist_bin9::HIST_BIN9_SPEC>;
#[doc = "result of histogram bin 9"]
pub mod hist_bin9;
#[doc = "result of histogram bin 10\n\nRead-only, reset value `0`. Fields: [`R`](hist_bin10::R)."]
pub type HIST_BIN10 = crate::Reg<hist_bin10::HIST_BIN10_SPEC>;
#[doc = "result of histogram bin 10"]
pub mod hist_bin10;
#[doc = "result of histogram bin 11\n\nRead-only, reset value `0`. Fields: [`R`](hist_bin11::R)."]
pub type HIST_BIN11 = crate::Reg<hist_bin11::HIST_BIN11_SPEC>;
#[doc = "result of histogram bin 11"]
pub mod hist_bin11;
#[doc = "result of histogram bin 12\n\nRead-only, reset value `0`. Fields: [`R`](hist_bin12::R)."]
pub type HIST_BIN12 = crate::Reg<hist_bin12::HIST_BIN12_SPEC>;
#[doc = "result of histogram bin 12"]
pub mod hist_bin12;
#[doc = "result of histogram bin 13\n\nRead-only, reset value `0`. Fields: [`R`](hist_bin13::R)."]
pub type HIST_BIN13 = crate::Reg<hist_bin13::HIST_BIN13_SPEC>;
#[doc = "result of histogram bin 13"]
pub mod hist_bin13;
#[doc = "result of histogram bin 14\n\nRead-only, reset value `0`. Fields: [`R`](hist_bin14::R)."]
pub type HIST_BIN14 = crate::Reg<hist_bin14::HIST_BIN14_SPEC>;
#[doc = "result of histogram bin 14"]
pub mod hist_bin14;
#[doc = "result of histogram bin 15\n\nRead-only, reset value `0`. Fields: [`R`](hist_bin15::R)."]
pub type HIST_BIN15 = crate::Reg<hist_bin15::HIST_BIN15_SPEC>;
#[doc = "result of histogram bin 15"]
pub mod hist_bin15;
#[doc = "mem aux control register 0\n\nRead-write, reset value `0x1320_1320`. Fields: [`R`](mem_aux_ctrl_0::R), [`W`](mem_aux_ctrl_0::W)."]
pub type MEM_AUX_CTRL_0 = crate::Reg<mem_aux_ctrl_0::MEM_AUX_CTRL_0_SPEC>;
#[doc = "mem aux control register 0"]
pub mod mem_aux_ctrl_0;
#[doc = "mem aux control register 1\n\nRead-write, reset value `0x1320_1320`. Fields: [`R`](mem_aux_ctrl_1::R), [`W`](mem_aux_ctrl_1::W)."]
pub type MEM_AUX_CTRL_1 = crate::Reg<mem_aux_ctrl_1::MEM_AUX_CTRL_1_SPEC>;
#[doc = "mem aux control register 1"]
pub mod mem_aux_ctrl_1;
#[doc = "mem aux control register 2\n\nRead-write, reset value `0x1320_1320`. Fields: [`R`](mem_aux_ctrl_2::R), [`W`](mem_aux_ctrl_2::W)."]
pub type MEM_AUX_CTRL_2 = crate::Reg<mem_aux_ctrl_2::MEM_AUX_CTRL_2_SPEC>;
#[doc = "mem aux control register 2"]
pub mod mem_aux_ctrl_2;
#[doc = "mem aux control register 3\n\nRead-write, reset value `0x1320_1320`. Fields: [`R`](mem_aux_ctrl_3::R), [`W`](mem_aux_ctrl_3::W)."]
pub type MEM_AUX_CTRL_3 = crate::Reg<mem_aux_ctrl_3::MEM_AUX_CTRL_3_SPEC>;
#[doc = "mem aux control register 3"]
pub mod mem_aux_ctrl_3;
#[doc = "mem aux control register 4\n\nRead-write, reset value `0x1320`. Fields: [`R`](mem_aux_ctrl_4::R), [`W`](mem_aux_ctrl_4::W)."]
pub type MEM_AUX_CTRL_4 = crate::Reg<mem_aux_ctrl_4::MEM_AUX_CTRL_4_SPEC>;
#[doc = "mem aux control register 4"]
pub mod mem_aux_ctrl_4;
#[doc = "yuv format control register\n\nRead-write, reset value `0`. Fields: [`R`](yuv_format::R), [`W`](yuv_format::W)."]
pub type YUV_FORMAT = crate::Reg<yuv_format::YUV_FORMAT_SPEC>;
#[doc = "yuv format control register"]
pub mod yuv_format;
#[doc = "rdn eco cs register\n\nRead-write, reset value `0`. Fields: [`R`](rdn_eco_cs::R), [`W`](rdn_eco_cs::W)."]
pub type RDN_ECO_CS = crate::Reg<rdn_eco_cs::RDN_ECO_CS_SPEC>;
#[doc = "rdn eco cs register"]
pub mod rdn_eco_cs;
#[doc = "rdn eco all low register\n\nRead-write, reset value `0`. Fields: [`R`](rdn_eco_low::R), [`W`](rdn_eco_low::W)."]
pub type RDN_ECO_LOW = crate::Reg<rdn_eco_low::RDN_ECO_LOW_SPEC>;
#[doc = "rdn eco all low register"]
pub mod rdn_eco_low;
#[doc = "rdn eco all high register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](rdn_eco_high::R), [`W`](rdn_eco_high::W)."]
pub type RDN_ECO_HIGH = crate::Reg<rdn_eco_high::RDN_ECO_HIGH_SPEC>;
#[doc = "rdn eco all high register"]
pub mod rdn_eco_high;
#[doc = "isp_crop ctrl register\n\nWrite-only, reset value `0`. Fields: [`W`](crop_ctrl::W)."]
pub type CROP_CTRL = crate::Reg<crop_ctrl::CROP_CTRL_SPEC>;
#[doc = "isp_crop ctrl register"]
pub mod crop_ctrl;
#[doc = "isp_crop row capture range register\n\nRead-write, reset value `0`. Fields: [`R`](crop_y_capture::R), [`W`](crop_y_capture::W)."]
pub type CROP_Y_CAPTURE = crate::Reg<crop_y_capture::CROP_Y_CAPTURE_SPEC>;
#[doc = "isp_crop row capture range register"]
pub mod crop_y_capture;
#[doc = "isp_crop col capture range register\n\nRead-write, reset value `0`. Fields: [`R`](crop_x_capture::R), [`W`](crop_x_capture::W)."]
pub type CROP_X_CAPTURE = crate::Reg<crop_x_capture::CROP_X_CAPTURE_SPEC>;
#[doc = "isp_crop col capture range register"]
pub mod crop_x_capture;
#[doc = "crop error state register\n\nRead-only, reset value `0`. Fields: [`R`](crop_err_st::R)."]
pub type CROP_ERR_ST = crate::Reg<crop_err_st::CROP_ERR_ST_SPEC>;
#[doc = "crop error state register"]
pub mod crop_err_st;
#[doc = "white balance red gain register 0\n\nRead-write, reset value `0x0100`. Fields: [`R`](wbg_coef_r::R), [`W`](wbg_coef_r::W)."]
pub type WBG_COEF_R = crate::Reg<wbg_coef_r::WBG_COEF_R_SPEC>;
#[doc = "white balance red gain register 0"]
pub mod wbg_coef_r;
#[doc = "white balance green gain register 0\n\nRead-write, reset value `0x0100`. Fields: [`R`](wbg_coef_g::R), [`W`](wbg_coef_g::W)."]
pub type WBG_COEF_G = crate::Reg<wbg_coef_g::WBG_COEF_G_SPEC>;
#[doc = "white balance green gain register 0"]
pub mod wbg_coef_g;
#[doc = "white balance blue gain register 0\n\nRead-write, reset value `0x0100`. Fields: [`R`](wbg_coef_b::R), [`W`](wbg_coef_b::W)."]
pub type WBG_COEF_B = crate::Reg<wbg_coef_b::WBG_COEF_B_SPEC>;
#[doc = "white balance blue gain register 0"]
pub mod wbg_coef_b;
#[doc = "color control register\n\nRead-write, reset value `0`. Fields: [`R`](color_hue_ctrl::R), [`W`](color_hue_ctrl::W)."]
pub type COLOR_HUE_CTRL = crate::Reg<color_hue_ctrl::COLOR_HUE_CTRL_SPEC>;
#[doc = "color control register"]
pub mod color_hue_ctrl;
#[doc = "awb window register in x-direction\n\nRead-write, reset value `0`. Fields: [`R`](awb_bx::R), [`W`](awb_bx::W)."]
pub type AWB_BX = crate::Reg<awb_bx::AWB_BX_SPEC>;
#[doc = "awb window register in x-direction"]
pub mod awb_bx;
#[doc = "awb window register in y-direction\n\nRead-write, reset value `0`. Fields: [`R`](awb_by::R), [`W`](awb_by::W)."]
pub type AWB_BY = crate::Reg<awb_by::AWB_BY_SPEC>;
#[doc = "awb window register in y-direction"]
pub mod awb_by;
#[doc = "awb window register in y-direction\n\nRead-only, reset value `0`. Fields: [`R`](state::R)."]
pub type STATE = crate::Reg<state::STATE_SPEC>;
#[doc = "awb window register in y-direction"]
pub mod state;
#[doc = "shadow register ctrl register\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](shadow_reg_ctrl::R), [`W`](shadow_reg_ctrl::W)."]
pub type SHADOW_REG_CTRL = crate::Reg<shadow_reg_ctrl::SHADOW_REG_CTRL_SPEC>;
#[doc = "shadow register ctrl register"]
pub mod shadow_reg_ctrl;
