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
    #[doc = "0x00 - H264 system level control register."]
    #[inline(always)]
    pub const fn sys_ctrl(self) -> SYS_CTRL {
        unsafe { <SYS_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - GOP related configuration register."]
    #[inline(always)]
    pub const fn gop_conf(self) -> GOP_CONF {
        unsafe { <GOP_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Video A horizontal and vertical MB resolution register."]
    #[inline(always)]
    pub const fn a_sys_mb_res(self) -> A_SYS_MB_RES {
        unsafe { <A_SYS_MB_RES>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Video A system level configuration register."]
    #[inline(always)]
    pub const fn a_sys_conf(self) -> A_SYS_CONF {
        unsafe { <A_SYS_CONF>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Video A luma and chroma MB decimate score Register."]
    #[inline(always)]
    pub const fn a_deci_score(self) -> A_DECI_SCORE {
        unsafe { <A_DECI_SCORE>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Video A luma and chroma MB decimate score offset Register."]
    #[inline(always)]
    pub const fn a_deci_score_offset(self) -> A_DECI_SCORE_OFFSET {
        unsafe { <A_DECI_SCORE_OFFSET>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Video A rate control configuration register0."]
    #[inline(always)]
    pub const fn a_rc_conf0(self) -> A_RC_CONF0 {
        unsafe { <A_RC_CONF0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Video A rate control configuration register1."]
    #[inline(always)]
    pub const fn a_rc_conf1(self) -> A_RC_CONF1 {
        unsafe { <A_RC_CONF1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Video A Deblocking bypass register"]
    #[inline(always)]
    pub const fn a_db_bypass(self) -> A_DB_BYPASS {
        unsafe { <A_DB_BYPASS>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Video A H264 ROI region0 range configure register."]
    #[inline(always)]
    pub const fn a_roi_region0(self) -> A_ROI_REGION0 {
        unsafe { <A_ROI_REGION0>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Video A H264 ROI region1 range configure register."]
    #[inline(always)]
    pub const fn a_roi_region1(self) -> A_ROI_REGION1 {
        unsafe { <A_ROI_REGION1>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Video A H264 ROI region2 range configure register."]
    #[inline(always)]
    pub const fn a_roi_region2(self) -> A_ROI_REGION2 {
        unsafe { <A_ROI_REGION2>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Video A H264 ROI region3 range configure register."]
    #[inline(always)]
    pub const fn a_roi_region3(self) -> A_ROI_REGION3 {
        unsafe { <A_ROI_REGION3>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Video A H264 ROI region4 range configure register."]
    #[inline(always)]
    pub const fn a_roi_region4(self) -> A_ROI_REGION4 {
        unsafe { <A_ROI_REGION4>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Video A H264 ROI region5 range configure register."]
    #[inline(always)]
    pub const fn a_roi_region5(self) -> A_ROI_REGION5 {
        unsafe { <A_ROI_REGION5>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Video A H264 ROI region6 range configure register."]
    #[inline(always)]
    pub const fn a_roi_region6(self) -> A_ROI_REGION6 {
        unsafe { <A_ROI_REGION6>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Video A H264 ROI region7 range configure register."]
    #[inline(always)]
    pub const fn a_roi_region7(self) -> A_ROI_REGION7 {
        unsafe { <A_ROI_REGION7>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Video A H264 ROI region0, region1,region2,region3 QP register."]
    #[inline(always)]
    pub const fn a_roi_region0_3_qp(self) -> A_ROI_REGION0_3_QP {
        unsafe { <A_ROI_REGION0_3_QP>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Video A H264 ROI region4, region5,region6,region7 QP register."]
    #[inline(always)]
    pub const fn a_roi_region4_7_qp(self) -> A_ROI_REGION4_7_QP {
        unsafe { <A_ROI_REGION4_7_QP>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Video A H264 no roi region QP register."]
    #[inline(always)]
    pub const fn a_no_roi_region_qp_offset(self) -> A_NO_ROI_REGION_QP_OFFSET {
        unsafe { <A_NO_ROI_REGION_QP_OFFSET>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Video A H264 ROI configure register."]
    #[inline(always)]
    pub const fn a_roi_config(self) -> A_ROI_CONFIG {
        unsafe { <A_ROI_CONFIG>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Video B horizontal and vertical MB resolution register."]
    #[inline(always)]
    pub const fn b_sys_mb_res(self) -> B_SYS_MB_RES {
        unsafe { <B_SYS_MB_RES>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Video B system level configuration register."]
    #[inline(always)]
    pub const fn b_sys_conf(self) -> B_SYS_CONF {
        unsafe { <B_SYS_CONF>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Video B luma and chroma MB decimate score Register."]
    #[inline(always)]
    pub const fn b_deci_score(self) -> B_DECI_SCORE {
        unsafe { <B_DECI_SCORE>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Video B luma and chroma MB decimate score offset Register."]
    #[inline(always)]
    pub const fn b_deci_score_offset(self) -> B_DECI_SCORE_OFFSET {
        unsafe { <B_DECI_SCORE_OFFSET>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Video B rate control configuration register0."]
    #[inline(always)]
    pub const fn b_rc_conf0(self) -> B_RC_CONF0 {
        unsafe { <B_RC_CONF0>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Video B rate control configuration register1."]
    #[inline(always)]
    pub const fn b_rc_conf1(self) -> B_RC_CONF1 {
        unsafe { <B_RC_CONF1>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - Video B Deblocking bypass register"]
    #[inline(always)]
    pub const fn b_db_bypass(self) -> B_DB_BYPASS {
        unsafe { <B_DB_BYPASS>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Video B H264 ROI region0 range configure register."]
    #[inline(always)]
    pub const fn b_roi_region0(self) -> B_ROI_REGION0 {
        unsafe { <B_ROI_REGION0>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - Video B H264 ROI region1 range configure register."]
    #[inline(always)]
    pub const fn b_roi_region1(self) -> B_ROI_REGION1 {
        unsafe { <B_ROI_REGION1>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - Video B H264 ROI region2 range configure register."]
    #[inline(always)]
    pub const fn b_roi_region2(self) -> B_ROI_REGION2 {
        unsafe { <B_ROI_REGION2>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - Video B H264 ROI region3 range configure register."]
    #[inline(always)]
    pub const fn b_roi_region3(self) -> B_ROI_REGION3 {
        unsafe { <B_ROI_REGION3>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - Video B H264 ROI region4 range configure register."]
    #[inline(always)]
    pub const fn b_roi_region4(self) -> B_ROI_REGION4 {
        unsafe { <B_ROI_REGION4>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - Video B H264 ROI region5 range configure register."]
    #[inline(always)]
    pub const fn b_roi_region5(self) -> B_ROI_REGION5 {
        unsafe { <B_ROI_REGION5>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - Video B H264 ROI region6 range configure register."]
    #[inline(always)]
    pub const fn b_roi_region6(self) -> B_ROI_REGION6 {
        unsafe { <B_ROI_REGION6>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - Video B H264 ROI region7 range configure register."]
    #[inline(always)]
    pub const fn b_roi_region7(self) -> B_ROI_REGION7 {
        unsafe { <B_ROI_REGION7>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - Video B H264 ROI region0, region1,region2,region3 QP register."]
    #[inline(always)]
    pub const fn b_roi_region0_3_qp(self) -> B_ROI_REGION0_3_QP {
        unsafe { <B_ROI_REGION0_3_QP>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - Video B H264 ROI region4, region5,region6,region7 QP register."]
    #[inline(always)]
    pub const fn b_roi_region4_7_qp(self) -> B_ROI_REGION4_7_QP {
        unsafe { <B_ROI_REGION4_7_QP>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - Video B H264 no roi region QP register."]
    #[inline(always)]
    pub const fn b_no_roi_region_qp_offset(self) -> B_NO_ROI_REGION_QP_OFFSET {
        unsafe { <B_NO_ROI_REGION_QP_OFFSET>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - Video B H264 ROI configure register."]
    #[inline(always)]
    pub const fn b_roi_config(self) -> B_ROI_CONFIG {
        unsafe { <B_ROI_CONFIG>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - Rate control status register0."]
    #[inline(always)]
    pub const fn rc_status0(self) -> RC_STATUS0 {
        unsafe { <RC_STATUS0>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - Rate control status register1."]
    #[inline(always)]
    pub const fn rc_status1(self) -> RC_STATUS1 {
        unsafe { <RC_STATUS1>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - Rate control status register2."]
    #[inline(always)]
    pub const fn rc_status2(self) -> RC_STATUS2 {
        unsafe { <RC_STATUS2>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - Frame Slice Header remain bit register."]
    #[inline(always)]
    pub const fn slice_header_remain(self) -> SLICE_HEADER_REMAIN {
        unsafe { <SLICE_HEADER_REMAIN>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - Frame Slice Header byte length register."]
    #[inline(always)]
    pub const fn slice_header_byte_length(self) -> SLICE_HEADER_BYTE_LENGTH {
        unsafe { <SLICE_HEADER_BYTE_LENGTH>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - Bitstream buffer overflow threshold register"]
    #[inline(always)]
    pub const fn bs_threshold(self) -> BS_THRESHOLD {
        unsafe { <BS_THRESHOLD>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - Frame Slice Header byte low 32 bit register."]
    #[inline(always)]
    pub const fn slice_header_byte0(self) -> SLICE_HEADER_BYTE0 {
        unsafe { <SLICE_HEADER_BYTE0>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - Frame Slice Header byte high 32 bit register."]
    #[inline(always)]
    pub const fn slice_header_byte1(self) -> SLICE_HEADER_BYTE1 {
        unsafe { <SLICE_HEADER_BYTE1>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - Interrupt raw status register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - Interrupt masked status register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - Interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - Interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - General configuration register."]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - Mv merge configuration register."]
    #[inline(always)]
    pub const fn mv_merge_config(self) -> MV_MERGE_CONFIG {
        unsafe { <MV_MERGE_CONFIG>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - Debug H264 DMA select register"]
    #[inline(always)]
    pub const fn debug_dma_sel(self) -> DEBUG_DMA_SEL {
        unsafe { <DEBUG_DMA_SEL>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - System status register."]
    #[inline(always)]
    pub const fn sys_status(self) -> SYS_STATUS {
        unsafe { <SYS_STATUS>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - Frame code byte length register."]
    #[inline(always)]
    pub const fn frame_code_length(self) -> FRAME_CODE_LENGTH {
        unsafe { <FRAME_CODE_LENGTH>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - Debug information register0."]
    #[inline(always)]
    pub const fn debug_info0(self) -> DEBUG_INFO0 {
        unsafe { <DEBUG_INFO0>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - Debug information register1."]
    #[inline(always)]
    pub const fn debug_info1(self) -> DEBUG_INFO1 {
        unsafe { <DEBUG_INFO1>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - Debug information register2."]
    #[inline(always)]
    pub const fn debug_info2(self) -> DEBUG_INFO2 {
        unsafe { <DEBUG_INFO2>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - Video A original picture configuration register."]
    #[inline(always)]
    pub const fn a_ori_conf(self) -> A_ORI_CONF {
        unsafe { <A_ORI_CONF>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - Video B original picture configuration register."]
    #[inline(always)]
    pub const fn b_ori_conf(self) -> B_ORI_CONF {
        unsafe { <B_ORI_CONF>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - Original picture debug configuration register."]
    #[inline(always)]
    pub const fn ori_debug_conf(self) -> ORI_DEBUG_CONF {
        unsafe { <ORI_DEBUG_CONF>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - Original picture debug configuration register."]
    #[inline(always)]
    pub const fn mv_merge_debug_conf(self) -> MV_MERGE_DEBUG_CONF {
        unsafe { <MV_MERGE_DEBUG_CONF>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - Encode bitstream debug configuration register"]
    #[inline(always)]
    pub const fn bs_debug_cong(self) -> BS_DEBUG_CONG {
        unsafe { <BS_DEBUG_CONG>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - Deblocking filter write temp debug configuration register"]
    #[inline(always)]
    pub const fn db_wr_temp_debug_cong(self) -> DB_WR_TEMP_DEBUG_CONG {
        unsafe { <DB_WR_TEMP_DEBUG_CONG>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - Deblocking filter read temp debug configuration register"]
    #[inline(always)]
    pub const fn db_rd_temp_debug_cong(self) -> DB_RD_TEMP_DEBUG_CONG {
        unsafe { <DB_RD_TEMP_DEBUG_CONG>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - Deblocking filter final data debug configuration register"]
    #[inline(always)]
    pub const fn db_wr_debug_cong(self) -> DB_WR_DEBUG_CONG {
        unsafe { <DB_WR_DEBUG_CONG>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - Deblocking filter final data debug configuration register"]
    #[inline(always)]
    pub const fn ref_debug_cong(self) -> REF_DEBUG_CONG {
        unsafe { <REF_DEBUG_CONG>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
}
#[doc = "H264 system level control register.\n\nRead-write, reset value `0`. Fields: [`R`](sys_ctrl::R), [`W`](sys_ctrl::W)."]
pub type SYS_CTRL = crate::Reg<sys_ctrl::SYS_CTRL_SPEC>;
#[doc = "H264 system level control register."]
pub mod sys_ctrl;
#[doc = "GOP related configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](gop_conf::R), [`W`](gop_conf::W)."]
pub type GOP_CONF = crate::Reg<gop_conf::GOP_CONF_SPEC>;
#[doc = "GOP related configuration register."]
pub mod gop_conf;
#[doc = "Video A horizontal and vertical MB resolution register.\n\nRead-write, reset value `0`. Fields: [`R`](a_sys_mb_res::R), [`W`](a_sys_mb_res::W)."]
pub type A_SYS_MB_RES = crate::Reg<a_sys_mb_res::A_SYS_MB_RES_SPEC>;
#[doc = "Video A horizontal and vertical MB resolution register."]
pub mod a_sys_mb_res;
#[doc = "Video A system level configuration register.\n\nRead-write, reset value `0x0203`. Fields: [`R`](a_sys_conf::R), [`W`](a_sys_conf::W)."]
pub type A_SYS_CONF = crate::Reg<a_sys_conf::A_SYS_CONF_SPEC>;
#[doc = "Video A system level configuration register."]
pub mod a_sys_conf;
#[doc = "Video A luma and chroma MB decimate score Register.\n\nRead-write, reset value `0`. Fields: [`R`](a_deci_score::R), [`W`](a_deci_score::W)."]
pub type A_DECI_SCORE = crate::Reg<a_deci_score::A_DECI_SCORE_SPEC>;
#[doc = "Video A luma and chroma MB decimate score Register."]
pub mod a_deci_score;
#[doc = "Video A luma and chroma MB decimate score offset Register.\n\nRead-write, reset value `0`. Fields: [`R`](a_deci_score_offset::R), [`W`](a_deci_score_offset::W)."]
pub type A_DECI_SCORE_OFFSET = crate::Reg<a_deci_score_offset::A_DECI_SCORE_OFFSET_SPEC>;
#[doc = "Video A luma and chroma MB decimate score offset Register."]
pub mod a_deci_score_offset;
#[doc = "Video A rate control configuration register0.\n\nRead-write, reset value `0`. Fields: [`R`](a_rc_conf0::R), [`W`](a_rc_conf0::W)."]
pub type A_RC_CONF0 = crate::Reg<a_rc_conf0::A_RC_CONF0_SPEC>;
#[doc = "Video A rate control configuration register0."]
pub mod a_rc_conf0;
#[doc = "Video A rate control configuration register1.\n\nRead-write, reset value `0`. Fields: [`R`](a_rc_conf1::R), [`W`](a_rc_conf1::W)."]
pub type A_RC_CONF1 = crate::Reg<a_rc_conf1::A_RC_CONF1_SPEC>;
#[doc = "Video A rate control configuration register1."]
pub mod a_rc_conf1;
#[doc = "Video A Deblocking bypass register\n\nRead-write, reset value `0`. Fields: [`R`](a_db_bypass::R), [`W`](a_db_bypass::W)."]
pub type A_DB_BYPASS = crate::Reg<a_db_bypass::A_DB_BYPASS_SPEC>;
#[doc = "Video A Deblocking bypass register"]
pub mod a_db_bypass;
#[doc = "Video A H264 ROI region0 range configure register.\n\nRead-write, reset value `0`. Fields: [`R`](a_roi_region0::R), [`W`](a_roi_region0::W)."]
pub type A_ROI_REGION0 = crate::Reg<a_roi_region0::A_ROI_REGION0_SPEC>;
#[doc = "Video A H264 ROI region0 range configure register."]
pub mod a_roi_region0;
#[doc = "Video A H264 ROI region1 range configure register.\n\nRead-write, reset value `0`. Fields: [`R`](a_roi_region1::R), [`W`](a_roi_region1::W)."]
pub type A_ROI_REGION1 = crate::Reg<a_roi_region1::A_ROI_REGION1_SPEC>;
#[doc = "Video A H264 ROI region1 range configure register."]
pub mod a_roi_region1;
#[doc = "Video A H264 ROI region2 range configure register.\n\nRead-write, reset value `0`. Fields: [`R`](a_roi_region2::R), [`W`](a_roi_region2::W)."]
pub type A_ROI_REGION2 = crate::Reg<a_roi_region2::A_ROI_REGION2_SPEC>;
#[doc = "Video A H264 ROI region2 range configure register."]
pub mod a_roi_region2;
#[doc = "Video A H264 ROI region3 range configure register.\n\nRead-write, reset value `0`. Fields: [`R`](a_roi_region3::R), [`W`](a_roi_region3::W)."]
pub type A_ROI_REGION3 = crate::Reg<a_roi_region3::A_ROI_REGION3_SPEC>;
#[doc = "Video A H264 ROI region3 range configure register."]
pub mod a_roi_region3;
#[doc = "Video A H264 ROI region4 range configure register.\n\nRead-write, reset value `0`. Fields: [`R`](a_roi_region4::R), [`W`](a_roi_region4::W)."]
pub type A_ROI_REGION4 = crate::Reg<a_roi_region4::A_ROI_REGION4_SPEC>;
#[doc = "Video A H264 ROI region4 range configure register."]
pub mod a_roi_region4;
#[doc = "Video A H264 ROI region5 range configure register.\n\nRead-write, reset value `0`. Fields: [`R`](a_roi_region5::R), [`W`](a_roi_region5::W)."]
pub type A_ROI_REGION5 = crate::Reg<a_roi_region5::A_ROI_REGION5_SPEC>;
#[doc = "Video A H264 ROI region5 range configure register."]
pub mod a_roi_region5;
#[doc = "Video A H264 ROI region6 range configure register.\n\nRead-write, reset value `0`. Fields: [`R`](a_roi_region6::R), [`W`](a_roi_region6::W)."]
pub type A_ROI_REGION6 = crate::Reg<a_roi_region6::A_ROI_REGION6_SPEC>;
#[doc = "Video A H264 ROI region6 range configure register."]
pub mod a_roi_region6;
#[doc = "Video A H264 ROI region7 range configure register.\n\nRead-write, reset value `0`. Fields: [`R`](a_roi_region7::R), [`W`](a_roi_region7::W)."]
pub type A_ROI_REGION7 = crate::Reg<a_roi_region7::A_ROI_REGION7_SPEC>;
#[doc = "Video A H264 ROI region7 range configure register."]
pub mod a_roi_region7;
#[doc = "Video A H264 ROI region0, region1,region2,region3 QP register.\n\nRead-write, reset value `0`. Fields: [`R`](a_roi_region0_3_qp::R), [`W`](a_roi_region0_3_qp::W)."]
pub type A_ROI_REGION0_3_QP = crate::Reg<a_roi_region0_3_qp::A_ROI_REGION0_3_QP_SPEC>;
#[doc = "Video A H264 ROI region0, region1,region2,region3 QP register."]
pub mod a_roi_region0_3_qp;
#[doc = "Video A H264 ROI region4, region5,region6,region7 QP register.\n\nRead-write, reset value `0`. Fields: [`R`](a_roi_region4_7_qp::R), [`W`](a_roi_region4_7_qp::W)."]
pub type A_ROI_REGION4_7_QP = crate::Reg<a_roi_region4_7_qp::A_ROI_REGION4_7_QP_SPEC>;
#[doc = "Video A H264 ROI region4, region5,region6,region7 QP register."]
pub mod a_roi_region4_7_qp;
#[doc = "Video A H264 no roi region QP register.\n\nRead-write, reset value `0`. Fields: [`R`](a_no_roi_region_qp_offset::R), [`W`](a_no_roi_region_qp_offset::W)."]
pub type A_NO_ROI_REGION_QP_OFFSET =
    crate::Reg<a_no_roi_region_qp_offset::A_NO_ROI_REGION_QP_OFFSET_SPEC>;
#[doc = "Video A H264 no roi region QP register."]
pub mod a_no_roi_region_qp_offset;
#[doc = "Video A H264 ROI configure register.\n\nRead-write, reset value `0`. Fields: [`R`](a_roi_config::R), [`W`](a_roi_config::W)."]
pub type A_ROI_CONFIG = crate::Reg<a_roi_config::A_ROI_CONFIG_SPEC>;
#[doc = "Video A H264 ROI configure register."]
pub mod a_roi_config;
#[doc = "Video B horizontal and vertical MB resolution register.\n\nRead-write, reset value `0`. Fields: [`R`](b_sys_mb_res::R), [`W`](b_sys_mb_res::W)."]
pub type B_SYS_MB_RES = crate::Reg<b_sys_mb_res::B_SYS_MB_RES_SPEC>;
#[doc = "Video B horizontal and vertical MB resolution register."]
pub mod b_sys_mb_res;
#[doc = "Video B system level configuration register.\n\nRead-write, reset value `0x0203`. Fields: [`R`](b_sys_conf::R), [`W`](b_sys_conf::W)."]
pub type B_SYS_CONF = crate::Reg<b_sys_conf::B_SYS_CONF_SPEC>;
#[doc = "Video B system level configuration register."]
pub mod b_sys_conf;
#[doc = "Video B luma and chroma MB decimate score Register.\n\nRead-write, reset value `0`. Fields: [`R`](b_deci_score::R), [`W`](b_deci_score::W)."]
pub type B_DECI_SCORE = crate::Reg<b_deci_score::B_DECI_SCORE_SPEC>;
#[doc = "Video B luma and chroma MB decimate score Register."]
pub mod b_deci_score;
#[doc = "Video B luma and chroma MB decimate score offset Register.\n\nRead-write, reset value `0`. Fields: [`R`](b_deci_score_offset::R), [`W`](b_deci_score_offset::W)."]
pub type B_DECI_SCORE_OFFSET = crate::Reg<b_deci_score_offset::B_DECI_SCORE_OFFSET_SPEC>;
#[doc = "Video B luma and chroma MB decimate score offset Register."]
pub mod b_deci_score_offset;
#[doc = "Video B rate control configuration register0.\n\nRead-write, reset value `0`. Fields: [`R`](b_rc_conf0::R), [`W`](b_rc_conf0::W)."]
pub type B_RC_CONF0 = crate::Reg<b_rc_conf0::B_RC_CONF0_SPEC>;
#[doc = "Video B rate control configuration register0."]
pub mod b_rc_conf0;
#[doc = "Video B rate control configuration register1.\n\nRead-write, reset value `0`. Fields: [`R`](b_rc_conf1::R), [`W`](b_rc_conf1::W)."]
pub type B_RC_CONF1 = crate::Reg<b_rc_conf1::B_RC_CONF1_SPEC>;
#[doc = "Video B rate control configuration register1."]
pub mod b_rc_conf1;
#[doc = "Video B Deblocking bypass register\n\nRead-write, reset value `0`. Fields: [`R`](b_db_bypass::R), [`W`](b_db_bypass::W)."]
pub type B_DB_BYPASS = crate::Reg<b_db_bypass::B_DB_BYPASS_SPEC>;
#[doc = "Video B Deblocking bypass register"]
pub mod b_db_bypass;
#[doc = "Video B H264 ROI region0 range configure register.\n\nRead-write, reset value `0`. Fields: [`R`](b_roi_region0::R), [`W`](b_roi_region0::W)."]
pub type B_ROI_REGION0 = crate::Reg<b_roi_region0::B_ROI_REGION0_SPEC>;
#[doc = "Video B H264 ROI region0 range configure register."]
pub mod b_roi_region0;
#[doc = "Video B H264 ROI region1 range configure register.\n\nRead-write, reset value `0`. Fields: [`R`](b_roi_region1::R), [`W`](b_roi_region1::W)."]
pub type B_ROI_REGION1 = crate::Reg<b_roi_region1::B_ROI_REGION1_SPEC>;
#[doc = "Video B H264 ROI region1 range configure register."]
pub mod b_roi_region1;
#[doc = "Video B H264 ROI region2 range configure register.\n\nRead-write, reset value `0`. Fields: [`R`](b_roi_region2::R), [`W`](b_roi_region2::W)."]
pub type B_ROI_REGION2 = crate::Reg<b_roi_region2::B_ROI_REGION2_SPEC>;
#[doc = "Video B H264 ROI region2 range configure register."]
pub mod b_roi_region2;
#[doc = "Video B H264 ROI region3 range configure register.\n\nRead-write, reset value `0`. Fields: [`R`](b_roi_region3::R), [`W`](b_roi_region3::W)."]
pub type B_ROI_REGION3 = crate::Reg<b_roi_region3::B_ROI_REGION3_SPEC>;
#[doc = "Video B H264 ROI region3 range configure register."]
pub mod b_roi_region3;
#[doc = "Video B H264 ROI region4 range configure register.\n\nRead-write, reset value `0`. Fields: [`R`](b_roi_region4::R), [`W`](b_roi_region4::W)."]
pub type B_ROI_REGION4 = crate::Reg<b_roi_region4::B_ROI_REGION4_SPEC>;
#[doc = "Video B H264 ROI region4 range configure register."]
pub mod b_roi_region4;
#[doc = "Video B H264 ROI region5 range configure register.\n\nRead-write, reset value `0`. Fields: [`R`](b_roi_region5::R), [`W`](b_roi_region5::W)."]
pub type B_ROI_REGION5 = crate::Reg<b_roi_region5::B_ROI_REGION5_SPEC>;
#[doc = "Video B H264 ROI region5 range configure register."]
pub mod b_roi_region5;
#[doc = "Video B H264 ROI region6 range configure register.\n\nRead-write, reset value `0`. Fields: [`R`](b_roi_region6::R), [`W`](b_roi_region6::W)."]
pub type B_ROI_REGION6 = crate::Reg<b_roi_region6::B_ROI_REGION6_SPEC>;
#[doc = "Video B H264 ROI region6 range configure register."]
pub mod b_roi_region6;
#[doc = "Video B H264 ROI region7 range configure register.\n\nRead-write, reset value `0`. Fields: [`R`](b_roi_region7::R), [`W`](b_roi_region7::W)."]
pub type B_ROI_REGION7 = crate::Reg<b_roi_region7::B_ROI_REGION7_SPEC>;
#[doc = "Video B H264 ROI region7 range configure register."]
pub mod b_roi_region7;
#[doc = "Video B H264 ROI region0, region1,region2,region3 QP register.\n\nRead-write, reset value `0`. Fields: [`R`](b_roi_region0_3_qp::R), [`W`](b_roi_region0_3_qp::W)."]
pub type B_ROI_REGION0_3_QP = crate::Reg<b_roi_region0_3_qp::B_ROI_REGION0_3_QP_SPEC>;
#[doc = "Video B H264 ROI region0, region1,region2,region3 QP register."]
pub mod b_roi_region0_3_qp;
#[doc = "Video B H264 ROI region4, region5,region6,region7 QP register.\n\nRead-write, reset value `0`. Fields: [`R`](b_roi_region4_7_qp::R), [`W`](b_roi_region4_7_qp::W)."]
pub type B_ROI_REGION4_7_QP = crate::Reg<b_roi_region4_7_qp::B_ROI_REGION4_7_QP_SPEC>;
#[doc = "Video B H264 ROI region4, region5,region6,region7 QP register."]
pub mod b_roi_region4_7_qp;
#[doc = "Video B H264 no roi region QP register.\n\nRead-write, reset value `0`. Fields: [`R`](b_no_roi_region_qp_offset::R), [`W`](b_no_roi_region_qp_offset::W)."]
pub type B_NO_ROI_REGION_QP_OFFSET =
    crate::Reg<b_no_roi_region_qp_offset::B_NO_ROI_REGION_QP_OFFSET_SPEC>;
#[doc = "Video B H264 no roi region QP register."]
pub mod b_no_roi_region_qp_offset;
#[doc = "Video B H264 ROI configure register.\n\nRead-write, reset value `0`. Fields: [`R`](b_roi_config::R), [`W`](b_roi_config::W)."]
pub type B_ROI_CONFIG = crate::Reg<b_roi_config::B_ROI_CONFIG_SPEC>;
#[doc = "Video B H264 ROI configure register."]
pub mod b_roi_config;
#[doc = "Rate control status register0.\n\nRead-only, reset value `0`. Fields: [`R`](rc_status0::R)."]
pub type RC_STATUS0 = crate::Reg<rc_status0::RC_STATUS0_SPEC>;
#[doc = "Rate control status register0."]
pub mod rc_status0;
#[doc = "Rate control status register1.\n\nRead-only, reset value `0`. Fields: [`R`](rc_status1::R)."]
pub type RC_STATUS1 = crate::Reg<rc_status1::RC_STATUS1_SPEC>;
#[doc = "Rate control status register1."]
pub mod rc_status1;
#[doc = "Rate control status register2.\n\nRead-only, reset value `0`. Fields: [`R`](rc_status2::R)."]
pub type RC_STATUS2 = crate::Reg<rc_status2::RC_STATUS2_SPEC>;
#[doc = "Rate control status register2."]
pub mod rc_status2;
#[doc = "Frame Slice Header remain bit register.\n\nRead-write, reset value `0`. Fields: [`R`](slice_header_remain::R), [`W`](slice_header_remain::W)."]
pub type SLICE_HEADER_REMAIN = crate::Reg<slice_header_remain::SLICE_HEADER_REMAIN_SPEC>;
#[doc = "Frame Slice Header remain bit register."]
pub mod slice_header_remain;
#[doc = "Frame Slice Header byte length register.\n\nRead-write, reset value `0`. Fields: [`R`](slice_header_byte_length::R), [`W`](slice_header_byte_length::W)."]
pub type SLICE_HEADER_BYTE_LENGTH =
    crate::Reg<slice_header_byte_length::SLICE_HEADER_BYTE_LENGTH_SPEC>;
#[doc = "Frame Slice Header byte length register."]
pub mod slice_header_byte_length;
#[doc = "Bitstream buffer overflow threshold register\n\nRead-write, reset value `0x30`. Fields: [`R`](bs_threshold::R), [`W`](bs_threshold::W)."]
pub type BS_THRESHOLD = crate::Reg<bs_threshold::BS_THRESHOLD_SPEC>;
#[doc = "Bitstream buffer overflow threshold register"]
pub mod bs_threshold;
#[doc = "Frame Slice Header byte low 32 bit register.\n\nRead-write, reset value `0`. Fields: [`R`](slice_header_byte0::R), [`W`](slice_header_byte0::W)."]
pub type SLICE_HEADER_BYTE0 = crate::Reg<slice_header_byte0::SLICE_HEADER_BYTE0_SPEC>;
#[doc = "Frame Slice Header byte low 32 bit register."]
pub mod slice_header_byte0;
#[doc = "Frame Slice Header byte high 32 bit register.\n\nRead-write, reset value `0`. Fields: [`R`](slice_header_byte1::R), [`W`](slice_header_byte1::W)."]
pub type SLICE_HEADER_BYTE1 = crate::Reg<slice_header_byte1::SLICE_HEADER_BYTE1_SPEC>;
#[doc = "Frame Slice Header byte high 32 bit register."]
pub mod slice_header_byte1;
#[doc = "Interrupt raw status register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Interrupt raw status register"]
pub mod int_raw;
#[doc = "Interrupt masked status register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Interrupt masked status register"]
pub mod int_st;
#[doc = "Interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt enable register"]
pub mod int_ena;
#[doc = "Interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Interrupt clear register"]
pub mod int_clr;
#[doc = "General configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "General configuration register."]
pub mod conf;
#[doc = "Mv merge configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](mv_merge_config::R), [`W`](mv_merge_config::W)."]
pub type MV_MERGE_CONFIG = crate::Reg<mv_merge_config::MV_MERGE_CONFIG_SPEC>;
#[doc = "Mv merge configuration register."]
pub mod mv_merge_config;
#[doc = "Debug H264 DMA select register\n\nRead-write, reset value `0`. Fields: [`R`](debug_dma_sel::R), [`W`](debug_dma_sel::W)."]
pub type DEBUG_DMA_SEL = crate::Reg<debug_dma_sel::DEBUG_DMA_SEL_SPEC>;
#[doc = "Debug H264 DMA select register"]
pub mod debug_dma_sel;
#[doc = "System status register.\n\nRead-only, reset value `0`. Fields: [`R`](sys_status::R)."]
pub type SYS_STATUS = crate::Reg<sys_status::SYS_STATUS_SPEC>;
#[doc = "System status register."]
pub mod sys_status;
#[doc = "Frame code byte length register.\n\nRead-only, reset value `0`. Fields: [`R`](frame_code_length::R)."]
pub type FRAME_CODE_LENGTH = crate::Reg<frame_code_length::FRAME_CODE_LENGTH_SPEC>;
#[doc = "Frame code byte length register."]
pub mod frame_code_length;
#[doc = "Debug information register0.\n\nRead-only, reset value `0`. Fields: [`R`](debug_info0::R)."]
pub type DEBUG_INFO0 = crate::Reg<debug_info0::DEBUG_INFO0_SPEC>;
#[doc = "Debug information register0."]
pub mod debug_info0;
#[doc = "Debug information register1.\n\nRead-only, reset value `0`. Fields: [`R`](debug_info1::R)."]
pub type DEBUG_INFO1 = crate::Reg<debug_info1::DEBUG_INFO1_SPEC>;
#[doc = "Debug information register1."]
pub mod debug_info1;
#[doc = "Debug information register2.\n\nRead-only, reset value `0`. Fields: [`R`](debug_info2::R)."]
pub type DEBUG_INFO2 = crate::Reg<debug_info2::DEBUG_INFO2_SPEC>;
#[doc = "Debug information register2."]
pub mod debug_info2;
#[doc = "Version control register\n\nRead-write, reset value `0x0241_2300`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
#[doc = "Video A original picture configuration register.\n\nRead-write, reset value `0x04`. Fields: [`R`](a_ori_conf::R), [`W`](a_ori_conf::W)."]
pub type A_ORI_CONF = crate::Reg<a_ori_conf::A_ORI_CONF_SPEC>;
#[doc = "Video A original picture configuration register."]
pub mod a_ori_conf;
#[doc = "Video B original picture configuration register.\n\nRead-write, reset value `0x04`. Fields: [`R`](b_ori_conf::R), [`W`](b_ori_conf::W)."]
pub type B_ORI_CONF = crate::Reg<b_ori_conf::B_ORI_CONF_SPEC>;
#[doc = "Video B original picture configuration register."]
pub mod b_ori_conf;
#[doc = "Original picture debug configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](ori_debug_conf::R), [`W`](ori_debug_conf::W)."]
pub type ORI_DEBUG_CONF = crate::Reg<ori_debug_conf::ORI_DEBUG_CONF_SPEC>;
#[doc = "Original picture debug configuration register."]
pub mod ori_debug_conf;
#[doc = "Original picture debug configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](mv_merge_debug_conf::R), [`W`](mv_merge_debug_conf::W)."]
pub type MV_MERGE_DEBUG_CONF = crate::Reg<mv_merge_debug_conf::MV_MERGE_DEBUG_CONF_SPEC>;
#[doc = "Original picture debug configuration register."]
pub mod mv_merge_debug_conf;
#[doc = "Encode bitstream debug configuration register\n\nRead-write, reset value `0`. Fields: [`R`](bs_debug_cong::R), [`W`](bs_debug_cong::W)."]
pub type BS_DEBUG_CONG = crate::Reg<bs_debug_cong::BS_DEBUG_CONG_SPEC>;
#[doc = "Encode bitstream debug configuration register"]
pub mod bs_debug_cong;
#[doc = "Deblocking filter write temp debug configuration register\n\nRead-write, reset value `0`. Fields: [`R`](db_wr_temp_debug_cong::R), [`W`](db_wr_temp_debug_cong::W)."]
pub type DB_WR_TEMP_DEBUG_CONG = crate::Reg<db_wr_temp_debug_cong::DB_WR_TEMP_DEBUG_CONG_SPEC>;
#[doc = "Deblocking filter write temp debug configuration register"]
pub mod db_wr_temp_debug_cong;
#[doc = "Deblocking filter read temp debug configuration register\n\nRead-write, reset value `0`. Fields: [`R`](db_rd_temp_debug_cong::R), [`W`](db_rd_temp_debug_cong::W)."]
pub type DB_RD_TEMP_DEBUG_CONG = crate::Reg<db_rd_temp_debug_cong::DB_RD_TEMP_DEBUG_CONG_SPEC>;
#[doc = "Deblocking filter read temp debug configuration register"]
pub mod db_rd_temp_debug_cong;
#[doc = "Deblocking filter final data debug configuration register\n\nRead-write, reset value `0`. Fields: [`R`](db_wr_debug_cong::R), [`W`](db_wr_debug_cong::W)."]
pub type DB_WR_DEBUG_CONG = crate::Reg<db_wr_debug_cong::DB_WR_DEBUG_CONG_SPEC>;
#[doc = "Deblocking filter final data debug configuration register"]
pub mod db_wr_debug_cong;
#[doc = "Deblocking filter final data debug configuration register\n\nRead-write, reset value `0`. Fields: [`R`](ref_debug_cong::R), [`W`](ref_debug_cong::W)."]
pub type REF_DEBUG_CONG = crate::Reg<ref_debug_cong::REF_DEBUG_CONG_SPEC>;
#[doc = "Deblocking filter final data debug configuration register"]
pub mod ref_debug_cong;
