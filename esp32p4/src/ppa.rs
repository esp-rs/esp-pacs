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
    #[doc = "0x00 - CLUT sram data read/write register in background plane of blender"]
    #[inline(always)]
    pub const fn blend0_clut_data(self) -> BLEND0_CLUT_DATA {
        unsafe { <BLEND0_CLUT_DATA>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - CLUT sram data read/write register in foreground plane of blender"]
    #[inline(always)]
    pub const fn blend1_clut_data(self) -> BLEND1_CLUT_DATA {
        unsafe { <BLEND1_CLUT_DATA>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x0c - CLUT configure register"]
    #[inline(always)]
    pub const fn clut_conf(self) -> CLUT_CONF {
        unsafe { <CLUT_CONF>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Raw status interrupt"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Masked interrupt"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Interrupt enable bits"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Interrupt clear bits"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Scaling and rotating engine color mode register"]
    #[inline(always)]
    pub const fn srm_color_mode(self) -> SRM_COLOR_MODE {
        unsafe { <SRM_COLOR_MODE>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - blending engine color mode register"]
    #[inline(always)]
    pub const fn blend_color_mode(self) -> BLEND_COLOR_MODE {
        unsafe { <BLEND_COLOR_MODE>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Scaling and rotating engine byte order register"]
    #[inline(always)]
    pub const fn srm_byte_order(self) -> SRM_BYTE_ORDER {
        unsafe { <SRM_BYTE_ORDER>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Blending engine byte order register"]
    #[inline(always)]
    pub const fn blend_byte_order(self) -> BLEND_BYTE_ORDER {
        unsafe { <BLEND_BYTE_ORDER>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x34 - Blending engine mode configure register"]
    #[inline(always)]
    pub const fn blend_trans_mode(self) -> BLEND_TRANS_MODE {
        unsafe { <BLEND_TRANS_MODE>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Scaling and rotating engine alpha override register"]
    #[inline(always)]
    pub const fn srm_fix_alpha(self) -> SRM_FIX_ALPHA {
        unsafe { <SRM_FIX_ALPHA>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Fix pixel filling mode image size register"]
    #[inline(always)]
    pub const fn blend_tx_size(self) -> BLEND_TX_SIZE {
        unsafe { <BLEND_TX_SIZE>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Blending engine alpha override register"]
    #[inline(always)]
    pub const fn blend_fix_alpha(self) -> BLEND_FIX_ALPHA {
        unsafe { <BLEND_FIX_ALPHA>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x48 - RGB color register"]
    #[inline(always)]
    pub const fn blend_rgb(self) -> BLEND_RGB {
        unsafe { <BLEND_RGB>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Blending engine fix pixel register"]
    #[inline(always)]
    pub const fn blend_fix_pixel(self) -> BLEND_FIX_PIXEL {
        unsafe { <BLEND_FIX_PIXEL>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - foreground color key lower threshold"]
    #[inline(always)]
    pub const fn ck_fg_low(self) -> CK_FG_LOW {
        unsafe { <CK_FG_LOW>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - foreground color key higher threshold"]
    #[inline(always)]
    pub const fn ck_fg_high(self) -> CK_FG_HIGH {
        unsafe { <CK_FG_HIGH>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - background color key lower threshold"]
    #[inline(always)]
    pub const fn ck_bg_low(self) -> CK_BG_LOW {
        unsafe { <CK_BG_LOW>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - background color key higher threshold"]
    #[inline(always)]
    pub const fn ck_bg_high(self) -> CK_BG_HIGH {
        unsafe { <CK_BG_HIGH>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - default value when foreground and background both in color key range"]
    #[inline(always)]
    pub const fn ck_default(self) -> CK_DEFAULT {
        unsafe { <CK_DEFAULT>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Scaling and rotating coefficient register"]
    #[inline(always)]
    pub const fn srm_scal_rotate(self) -> SRM_SCAL_ROTATE {
        unsafe { <SRM_SCAL_ROTATE>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - SR memory power done register"]
    #[inline(always)]
    pub const fn srm_mem_pd(self) -> SRM_MEM_PD {
        unsafe { <SRM_MEM_PD>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - Register clock enable register"]
    #[inline(always)]
    pub const fn reg_conf(self) -> REG_CONF {
        unsafe { <REG_CONF>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - BLEND CLUT write counter register"]
    #[inline(always)]
    pub const fn clut_cnt(self) -> CLUT_CNT {
        unsafe { <CLUT_CNT>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - Blending engine status register"]
    #[inline(always)]
    pub const fn blend_st(self) -> BLEND_ST {
        unsafe { <BLEND_ST>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - Scaling and rotating coefficient error register"]
    #[inline(always)]
    pub const fn srm_param_err_st(self) -> SRM_PARAM_ERR_ST {
        unsafe { <SRM_PARAM_ERR_ST>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - SR FSM register"]
    #[inline(always)]
    pub const fn srm_status(self) -> SRM_STATUS {
        unsafe { <SRM_STATUS>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - Reserved."]
    #[inline(always)]
    pub const fn eco_low(self) -> ECO_LOW {
        unsafe { <ECO_LOW>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - Reserved."]
    #[inline(always)]
    pub const fn eco_high(self) -> ECO_HIGH {
        unsafe { <ECO_HIGH>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - Reserved."]
    #[inline(always)]
    pub const fn eco_cell_ctrl(self) -> ECO_CELL_CTRL {
        unsafe { <ECO_CELL_CTRL>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - PPA SRAM Control Register"]
    #[inline(always)]
    pub const fn sram_ctrl(self) -> SRAM_CTRL {
        unsafe { <SRAM_CTRL>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - debug register"]
    #[inline(always)]
    pub const fn debug_ctrl0(self) -> DEBUG_CTRL0 {
        unsafe { <DEBUG_CTRL0>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - debug register"]
    #[inline(always)]
    pub const fn debug_ctrl1(self) -> DEBUG_CTRL1 {
        unsafe { <DEBUG_CTRL1>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - rgb2gray register"]
    #[inline(always)]
    pub const fn rgb2gray(self) -> RGB2GRAY {
        unsafe { <RGB2GRAY>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x100 - PPA Version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
}
#[doc = "CLUT sram data read/write register in background plane of blender\n\nRead-write, reset value `0`. Fields: [`R`](blend0_clut_data::R), [`W`](blend0_clut_data::W)."]
pub type BLEND0_CLUT_DATA = crate::Reg<blend0_clut_data::BLEND0_CLUT_DATA_SPEC>;
#[doc = "CLUT sram data read/write register in background plane of blender"]
pub mod blend0_clut_data;
#[doc = "CLUT sram data read/write register in foreground plane of blender\n\nRead-write, reset value `0`. Fields: [`R`](blend1_clut_data::R), [`W`](blend1_clut_data::W)."]
pub type BLEND1_CLUT_DATA = crate::Reg<blend1_clut_data::BLEND1_CLUT_DATA_SPEC>;
#[doc = "CLUT sram data read/write register in foreground plane of blender"]
pub mod blend1_clut_data;
#[doc = "CLUT configure register\n\nRead-write, reset value `0`. Fields: [`R`](clut_conf::R), [`W`](clut_conf::W)."]
pub type CLUT_CONF = crate::Reg<clut_conf::CLUT_CONF_SPEC>;
#[doc = "CLUT configure register"]
pub mod clut_conf;
#[doc = "Raw status interrupt\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Raw status interrupt"]
pub mod int_raw;
#[doc = "Masked interrupt\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Masked interrupt"]
pub mod int_st;
#[doc = "Interrupt enable bits\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt enable bits"]
pub mod int_ena;
#[doc = "Interrupt clear bits\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Interrupt clear bits"]
pub mod int_clr;
#[doc = "Scaling and rotating engine color mode register\n\nRead-write, reset value `0`. Fields: [`R`](srm_color_mode::R), [`W`](srm_color_mode::W)."]
pub type SRM_COLOR_MODE = crate::Reg<srm_color_mode::SRM_COLOR_MODE_SPEC>;
#[doc = "Scaling and rotating engine color mode register"]
pub mod srm_color_mode;
#[doc = "blending engine color mode register\n\nRead-write, reset value `0`. Fields: [`R`](blend_color_mode::R), [`W`](blend_color_mode::W)."]
pub type BLEND_COLOR_MODE = crate::Reg<blend_color_mode::BLEND_COLOR_MODE_SPEC>;
#[doc = "blending engine color mode register"]
pub mod blend_color_mode;
#[doc = "Scaling and rotating engine byte order register\n\nRead-write, reset value `0`. Fields: [`R`](srm_byte_order::R), [`W`](srm_byte_order::W)."]
pub type SRM_BYTE_ORDER = crate::Reg<srm_byte_order::SRM_BYTE_ORDER_SPEC>;
#[doc = "Scaling and rotating engine byte order register"]
pub mod srm_byte_order;
#[doc = "Blending engine byte order register\n\nRead-write, reset value `0`. Fields: [`R`](blend_byte_order::R), [`W`](blend_byte_order::W)."]
pub type BLEND_BYTE_ORDER = crate::Reg<blend_byte_order::BLEND_BYTE_ORDER_SPEC>;
#[doc = "Blending engine byte order register"]
pub mod blend_byte_order;
#[doc = "Blending engine mode configure register\n\nRead-write, reset value `0`. Fields: [`R`](blend_trans_mode::R), [`W`](blend_trans_mode::W)."]
pub type BLEND_TRANS_MODE = crate::Reg<blend_trans_mode::BLEND_TRANS_MODE_SPEC>;
#[doc = "Blending engine mode configure register"]
pub mod blend_trans_mode;
#[doc = "Scaling and rotating engine alpha override register\n\nRead-write, reset value `0x80`. Fields: [`R`](srm_fix_alpha::R), [`W`](srm_fix_alpha::W)."]
pub type SRM_FIX_ALPHA = crate::Reg<srm_fix_alpha::SRM_FIX_ALPHA_SPEC>;
#[doc = "Scaling and rotating engine alpha override register"]
pub mod srm_fix_alpha;
#[doc = "Fix pixel filling mode image size register\n\nRead-write, reset value `0`. Fields: [`R`](blend_tx_size::R), [`W`](blend_tx_size::W)."]
pub type BLEND_TX_SIZE = crate::Reg<blend_tx_size::BLEND_TX_SIZE_SPEC>;
#[doc = "Fix pixel filling mode image size register"]
pub mod blend_tx_size;
#[doc = "Blending engine alpha override register\n\nRead-write, reset value `0x8080`. Fields: [`R`](blend_fix_alpha::R), [`W`](blend_fix_alpha::W)."]
pub type BLEND_FIX_ALPHA = crate::Reg<blend_fix_alpha::BLEND_FIX_ALPHA_SPEC>;
#[doc = "Blending engine alpha override register"]
pub mod blend_fix_alpha;
#[doc = "RGB color register\n\nRead-write, reset value `0x0080_8080`. Fields: [`R`](blend_rgb::R), [`W`](blend_rgb::W)."]
pub type BLEND_RGB = crate::Reg<blend_rgb::BLEND_RGB_SPEC>;
#[doc = "RGB color register"]
pub mod blend_rgb;
#[doc = "Blending engine fix pixel register\n\nRead-write, reset value `0`. Fields: [`R`](blend_fix_pixel::R), [`W`](blend_fix_pixel::W)."]
pub type BLEND_FIX_PIXEL = crate::Reg<blend_fix_pixel::BLEND_FIX_PIXEL_SPEC>;
#[doc = "Blending engine fix pixel register"]
pub mod blend_fix_pixel;
#[doc = "foreground color key lower threshold\n\nRead-write, reset value `0x00ff_ffff`. Fields: [`R`](ck_fg_low::R), [`W`](ck_fg_low::W)."]
pub type CK_FG_LOW = crate::Reg<ck_fg_low::CK_FG_LOW_SPEC>;
#[doc = "foreground color key lower threshold"]
pub mod ck_fg_low;
#[doc = "foreground color key higher threshold\n\nRead-write, reset value `0`. Fields: [`R`](ck_fg_high::R), [`W`](ck_fg_high::W)."]
pub type CK_FG_HIGH = crate::Reg<ck_fg_high::CK_FG_HIGH_SPEC>;
#[doc = "foreground color key higher threshold"]
pub mod ck_fg_high;
#[doc = "background color key lower threshold\n\nRead-write, reset value `0x00ff_ffff`. Fields: [`R`](ck_bg_low::R), [`W`](ck_bg_low::W)."]
pub type CK_BG_LOW = crate::Reg<ck_bg_low::CK_BG_LOW_SPEC>;
#[doc = "background color key lower threshold"]
pub mod ck_bg_low;
#[doc = "background color key higher threshold\n\nRead-write, reset value `0`. Fields: [`R`](ck_bg_high::R), [`W`](ck_bg_high::W)."]
pub type CK_BG_HIGH = crate::Reg<ck_bg_high::CK_BG_HIGH_SPEC>;
#[doc = "background color key higher threshold"]
pub mod ck_bg_high;
#[doc = "default value when foreground and background both in color key range\n\nRead-write, reset value `0`. Fields: [`R`](ck_default::R), [`W`](ck_default::W)."]
pub type CK_DEFAULT = crate::Reg<ck_default::CK_DEFAULT_SPEC>;
#[doc = "default value when foreground and background both in color key range"]
pub mod ck_default;
#[doc = "Scaling and rotating coefficient register\n\nRead-write, reset value `0x1001`. Fields: [`R`](srm_scal_rotate::R), [`W`](srm_scal_rotate::W)."]
pub type SRM_SCAL_ROTATE = crate::Reg<srm_scal_rotate::SRM_SCAL_ROTATE_SPEC>;
#[doc = "Scaling and rotating coefficient register"]
pub mod srm_scal_rotate;
#[doc = "SR memory power done register\n\nRead-write, reset value `0`. Fields: [`R`](srm_mem_pd::R), [`W`](srm_mem_pd::W)."]
pub type SRM_MEM_PD = crate::Reg<srm_mem_pd::SRM_MEM_PD_SPEC>;
#[doc = "SR memory power done register"]
pub mod srm_mem_pd;
#[doc = "Register clock enable register\n\nRead-write, reset value `0`. Fields: [`R`](reg_conf::R), [`W`](reg_conf::W)."]
pub type REG_CONF = crate::Reg<reg_conf::REG_CONF_SPEC>;
#[doc = "Register clock enable register"]
pub mod reg_conf;
#[doc = "BLEND CLUT write counter register\n\nRead-only, reset value `0`. Fields: [`R`](clut_cnt::R)."]
pub type CLUT_CNT = crate::Reg<clut_cnt::CLUT_CNT_SPEC>;
#[doc = "BLEND CLUT write counter register"]
pub mod clut_cnt;
#[doc = "Blending engine status register\n\nRead-only, reset value `0`. Fields: [`R`](blend_st::R)."]
pub type BLEND_ST = crate::Reg<blend_st::BLEND_ST_SPEC>;
#[doc = "Blending engine status register"]
pub mod blend_st;
#[doc = "Scaling and rotating coefficient error register\n\nRead-only, reset value `0`. Fields: [`R`](srm_param_err_st::R)."]
pub type SRM_PARAM_ERR_ST = crate::Reg<srm_param_err_st::SRM_PARAM_ERR_ST_SPEC>;
#[doc = "Scaling and rotating coefficient error register"]
pub mod srm_param_err_st;
#[doc = "SR FSM register\n\nRead-only, reset value `0`. Fields: [`R`](srm_status::R)."]
pub type SRM_STATUS = crate::Reg<srm_status::SRM_STATUS_SPEC>;
#[doc = "SR FSM register"]
pub mod srm_status;
#[doc = "Reserved.\n\nRead-write, reset value `0`. Fields: [`R`](eco_low::R), [`W`](eco_low::W)."]
pub type ECO_LOW = crate::Reg<eco_low::ECO_LOW_SPEC>;
#[doc = "Reserved."]
pub mod eco_low;
#[doc = "Reserved.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](eco_high::R), [`W`](eco_high::W)."]
pub type ECO_HIGH = crate::Reg<eco_high::ECO_HIGH_SPEC>;
#[doc = "Reserved."]
pub mod eco_high;
#[doc = "Reserved.\n\nRead-write, reset value `0`. Fields: [`R`](eco_cell_ctrl::R), [`W`](eco_cell_ctrl::W)."]
pub type ECO_CELL_CTRL = crate::Reg<eco_cell_ctrl::ECO_CELL_CTRL_SPEC>;
#[doc = "Reserved."]
pub mod eco_cell_ctrl;
#[doc = "PPA SRAM Control Register\n\nRead-write, reset value `0x1320`. Fields: [`R`](sram_ctrl::R), [`W`](sram_ctrl::W)."]
pub type SRAM_CTRL = crate::Reg<sram_ctrl::SRAM_CTRL_SPEC>;
#[doc = "PPA SRAM Control Register"]
pub mod sram_ctrl;
#[doc = "debug register\n\nRead-write, reset value `0`. Fields: [`R`](debug_ctrl0::R), [`W`](debug_ctrl0::W)."]
pub type DEBUG_CTRL0 = crate::Reg<debug_ctrl0::DEBUG_CTRL0_SPEC>;
#[doc = "debug register"]
pub mod debug_ctrl0;
#[doc = "debug register\n\nRead-write, reset value `0`. Fields: [`R`](debug_ctrl1::R), [`W`](debug_ctrl1::W)."]
pub type DEBUG_CTRL1 = crate::Reg<debug_ctrl1::DEBUG_CTRL1_SPEC>;
#[doc = "debug register"]
pub mod debug_ctrl1;
#[doc = "rgb2gray register\n\nRead-write, reset value `0x0055_5655`. Fields: [`R`](rgb2gray::R), [`W`](rgb2gray::W)."]
pub type RGB2GRAY = crate::Reg<rgb2gray::RGB2GRAY_SPEC>;
#[doc = "rgb2gray register"]
pub mod rgb2gray;
#[doc = "PPA Version register\n\nRead-write, reset value `0x2024_1220`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "PPA Version register"]
pub mod date;
