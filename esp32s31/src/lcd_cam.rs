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
    #[doc = "0x00 - LCD clock config register."]
    #[inline(always)]
    pub const fn lcd_clock(self) -> LCD_CLOCK {
        unsafe { <LCD_CLOCK>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - CAM config register."]
    #[inline(always)]
    pub const fn cam_ctrl(self) -> CAM_CTRL {
        unsafe { <CAM_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - CAM config register."]
    #[inline(always)]
    pub const fn cam_ctrl1(self) -> CAM_CTRL1 {
        unsafe { <CAM_CTRL1>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - CAM YUV/RGB converter configuration register."]
    #[inline(always)]
    pub const fn cam_rgb_yuv(self) -> CAM_RGB_YUV {
        unsafe { <CAM_RGB_YUV>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - LCD YUV/RGB converter configuration register."]
    #[inline(always)]
    pub const fn lcd_rgb_yuv(self) -> LCD_RGB_YUV {
        unsafe { <LCD_RGB_YUV>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - LCD config register."]
    #[inline(always)]
    pub const fn lcd_user(self) -> LCD_USER {
        unsafe { <LCD_USER>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - LCD config register."]
    #[inline(always)]
    pub const fn lcd_misc(self) -> LCD_MISC {
        unsafe { <LCD_MISC>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - LCD config register."]
    #[inline(always)]
    pub const fn lcd_rgb_vertical(self) -> LCD_RGB_VERTICAL {
        unsafe { <LCD_RGB_VERTICAL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - LCD config register."]
    #[inline(always)]
    pub const fn lcd_rgb_horizontal(self) -> LCD_RGB_HORIZONTAL {
        unsafe { <LCD_RGB_HORIZONTAL>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - LCD config register."]
    #[inline(always)]
    pub const fn lcd_rgb_blank(self) -> LCD_RGB_BLANK {
        unsafe { <LCD_RGB_BLANK>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - LCD config register."]
    #[inline(always)]
    pub const fn lcd_rgb_ctrl(self) -> LCD_RGB_CTRL {
        unsafe { <LCD_RGB_CTRL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - LCD config register."]
    #[inline(always)]
    pub const fn lcd_first_cmd_val(self) -> LCD_FIRST_CMD_VAL {
        unsafe { <LCD_FIRST_CMD_VAL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - LCD config register."]
    #[inline(always)]
    pub const fn lcd_latter_cmd_val(self) -> LCD_LATTER_CMD_VAL {
        unsafe { <LCD_LATTER_CMD_VAL>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - LCD config register."]
    #[inline(always)]
    pub const fn lcd_dly_mode_cfg1(self) -> LCD_DLY_MODE_CFG1 {
        unsafe { <LCD_DLY_MODE_CFG1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - LCD config register."]
    #[inline(always)]
    pub const fn lcd_dly_mode_cfg2(self) -> LCD_DLY_MODE_CFG2 {
        unsafe { <LCD_DLY_MODE_CFG2>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - LCD trans buffer register"]
    #[inline(always)]
    pub const fn lcd_trans_buff_cfg(self) -> LCD_TRANS_BUFF_CFG {
        unsafe { <LCD_TRANS_BUFF_CFG>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - LCDCAM LCD debug data register"]
    #[inline(always)]
    pub const fn lcd_data_dbg(self) -> LCD_DATA_DBG {
        unsafe { <LCD_DATA_DBG>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - LCDCAM LCD monitor bandwidth debug register"]
    #[inline(always)]
    pub const fn lcd_bw_monitor_dbg(self) -> LCD_BW_MONITOR_DBG {
        unsafe { <LCD_BW_MONITOR_DBG>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - LCDCAM CAM debug data register"]
    #[inline(always)]
    pub const fn cam_data_dbg(self) -> CAM_DATA_DBG {
        unsafe { <CAM_DATA_DBG>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x64 - LCDCAM interrupt enable register."]
    #[inline(always)]
    pub const fn lc_dma_int_ena(self) -> LC_DMA_INT_ENA {
        unsafe { <LC_DMA_INT_ENA>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - LCDCAM interrupt raw register, valid in level."]
    #[inline(always)]
    pub const fn lc_dma_int_raw(self) -> LC_DMA_INT_RAW {
        unsafe { <LC_DMA_INT_RAW>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - LCDCAM interrupt status register."]
    #[inline(always)]
    pub const fn lc_dma_int_st(self) -> LC_DMA_INT_ST {
        unsafe { <LC_DMA_INT_ST>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - LCDCAM interrupt clear register."]
    #[inline(always)]
    pub const fn lc_dma_int_clr(self) -> LC_DMA_INT_CLR {
        unsafe { <LC_DMA_INT_CLR>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0xfc - Version register"]
    #[inline(always)]
    pub const fn lc_reg_date(self) -> LC_REG_DATE {
        unsafe { <LC_REG_DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "LCD clock config register.\n\nRead-write, reset value `0x0843`. Fields: [`R`](lcd_clock::R), [`W`](lcd_clock::W)."]
pub type LCD_CLOCK = crate::Reg<lcd_clock::LCD_CLOCK_SPEC>;
#[doc = "LCD clock config register."]
pub mod lcd_clock;
#[doc = "CAM config register.\n\nRead-write, reset value `0x0800`. Fields: [`R`](cam_ctrl::R), [`W`](cam_ctrl::W)."]
pub type CAM_CTRL = crate::Reg<cam_ctrl::CAM_CTRL_SPEC>;
#[doc = "CAM config register."]
pub mod cam_ctrl;
#[doc = "CAM config register.\n\nRead-write, reset value `0`. Fields: [`R`](cam_ctrl1::R), [`W`](cam_ctrl1::W)."]
pub type CAM_CTRL1 = crate::Reg<cam_ctrl1::CAM_CTRL1_SPEC>;
#[doc = "CAM config register."]
pub mod cam_ctrl1;
#[doc = "CAM YUV/RGB converter configuration register.\n\nRead-write, reset value `0x00c0_0000`. Fields: [`R`](cam_rgb_yuv::R), [`W`](cam_rgb_yuv::W)."]
pub type CAM_RGB_YUV = crate::Reg<cam_rgb_yuv::CAM_RGB_YUV_SPEC>;
#[doc = "CAM YUV/RGB converter configuration register."]
pub mod cam_rgb_yuv;
#[doc = "LCD YUV/RGB converter configuration register.\n\nRead-write, reset value `0x00e0_0000`. Fields: [`R`](lcd_rgb_yuv::R), [`W`](lcd_rgb_yuv::W)."]
pub type LCD_RGB_YUV = crate::Reg<lcd_rgb_yuv::LCD_RGB_YUV_SPEC>;
#[doc = "LCD YUV/RGB converter configuration register."]
pub mod lcd_rgb_yuv;
#[doc = "LCD config register.\n\nRead-write, reset value `0x01`. Fields: [`R`](lcd_user::R), [`W`](lcd_user::W)."]
pub type LCD_USER = crate::Reg<lcd_user::LCD_USER_SPEC>;
#[doc = "LCD config register."]
pub mod lcd_user;
#[doc = "LCD config register.\n\nRead-write, reset value `0xc0`. Fields: [`R`](lcd_misc::R), [`W`](lcd_misc::W)."]
pub type LCD_MISC = crate::Reg<lcd_misc::LCD_MISC_SPEC>;
#[doc = "LCD config register."]
pub mod lcd_misc;
#[doc = "LCD config register.\n\nRead-write, reset value `0`. Fields: [`R`](lcd_rgb_vertical::R), [`W`](lcd_rgb_vertical::W)."]
pub type LCD_RGB_VERTICAL = crate::Reg<lcd_rgb_vertical::LCD_RGB_VERTICAL_SPEC>;
#[doc = "LCD config register."]
pub mod lcd_rgb_vertical;
#[doc = "LCD config register.\n\nRead-write, reset value `0`. Fields: [`R`](lcd_rgb_horizontal::R), [`W`](lcd_rgb_horizontal::W)."]
pub type LCD_RGB_HORIZONTAL = crate::Reg<lcd_rgb_horizontal::LCD_RGB_HORIZONTAL_SPEC>;
#[doc = "LCD config register."]
pub mod lcd_rgb_horizontal;
#[doc = "LCD config register.\n\nRead-write, reset value `0`. Fields: [`R`](lcd_rgb_blank::R), [`W`](lcd_rgb_blank::W)."]
pub type LCD_RGB_BLANK = crate::Reg<lcd_rgb_blank::LCD_RGB_BLANK_SPEC>;
#[doc = "LCD config register."]
pub mod lcd_rgb_blank;
#[doc = "LCD config register.\n\nRead-write, reset value `0x0001_0001`. Fields: [`R`](lcd_rgb_ctrl::R), [`W`](lcd_rgb_ctrl::W)."]
pub type LCD_RGB_CTRL = crate::Reg<lcd_rgb_ctrl::LCD_RGB_CTRL_SPEC>;
#[doc = "LCD config register."]
pub mod lcd_rgb_ctrl;
#[doc = "LCD config register.\n\nRead-write, reset value `0`. Fields: [`R`](lcd_first_cmd_val::R), [`W`](lcd_first_cmd_val::W)."]
pub type LCD_FIRST_CMD_VAL = crate::Reg<lcd_first_cmd_val::LCD_FIRST_CMD_VAL_SPEC>;
#[doc = "LCD config register."]
pub mod lcd_first_cmd_val;
#[doc = "LCD config register.\n\nRead-write, reset value `0`. Fields: [`R`](lcd_latter_cmd_val::R), [`W`](lcd_latter_cmd_val::W)."]
pub type LCD_LATTER_CMD_VAL = crate::Reg<lcd_latter_cmd_val::LCD_LATTER_CMD_VAL_SPEC>;
#[doc = "LCD config register."]
pub mod lcd_latter_cmd_val;
#[doc = "LCD config register.\n\nRead-write, reset value `0`. Fields: [`R`](lcd_dly_mode_cfg1::R), [`W`](lcd_dly_mode_cfg1::W)."]
pub type LCD_DLY_MODE_CFG1 = crate::Reg<lcd_dly_mode_cfg1::LCD_DLY_MODE_CFG1_SPEC>;
#[doc = "LCD config register."]
pub mod lcd_dly_mode_cfg1;
#[doc = "LCD config register.\n\nRead-write, reset value `0`. Fields: [`R`](lcd_dly_mode_cfg2::R), [`W`](lcd_dly_mode_cfg2::W)."]
pub type LCD_DLY_MODE_CFG2 = crate::Reg<lcd_dly_mode_cfg2::LCD_DLY_MODE_CFG2_SPEC>;
#[doc = "LCD config register."]
pub mod lcd_dly_mode_cfg2;
#[doc = "LCD trans buffer register\n\nRead-write, reset value `0`. Fields: [`R`](lcd_trans_buff_cfg::R), [`W`](lcd_trans_buff_cfg::W)."]
pub type LCD_TRANS_BUFF_CFG = crate::Reg<lcd_trans_buff_cfg::LCD_TRANS_BUFF_CFG_SPEC>;
#[doc = "LCD trans buffer register"]
pub mod lcd_trans_buff_cfg;
#[doc = "LCDCAM LCD debug data register\n\nRead-write, reset value `0`. Fields: [`R`](lcd_data_dbg::R), [`W`](lcd_data_dbg::W)."]
pub type LCD_DATA_DBG = crate::Reg<lcd_data_dbg::LCD_DATA_DBG_SPEC>;
#[doc = "LCDCAM LCD debug data register"]
pub mod lcd_data_dbg;
#[doc = "LCDCAM LCD monitor bandwidth debug register\n\nRead-write, reset value `0`. Fields: [`R`](lcd_bw_monitor_dbg::R), [`W`](lcd_bw_monitor_dbg::W)."]
pub type LCD_BW_MONITOR_DBG = crate::Reg<lcd_bw_monitor_dbg::LCD_BW_MONITOR_DBG_SPEC>;
#[doc = "LCDCAM LCD monitor bandwidth debug register"]
pub mod lcd_bw_monitor_dbg;
#[doc = "LCDCAM CAM debug data register\n\nRead-write, reset value `0`. Fields: [`R`](cam_data_dbg::R), [`W`](cam_data_dbg::W)."]
pub type CAM_DATA_DBG = crate::Reg<cam_data_dbg::CAM_DATA_DBG_SPEC>;
#[doc = "LCDCAM CAM debug data register"]
pub mod cam_data_dbg;
#[doc = "LCDCAM interrupt enable register.\n\nRead-write, reset value `0`. Fields: [`R`](lc_dma_int_ena::R), [`W`](lc_dma_int_ena::W)."]
pub type LC_DMA_INT_ENA = crate::Reg<lc_dma_int_ena::LC_DMA_INT_ENA_SPEC>;
#[doc = "LCDCAM interrupt enable register."]
pub mod lc_dma_int_ena;
#[doc = "LCDCAM interrupt raw register, valid in level.\n\nRead-only, reset value `0`. Fields: [`R`](lc_dma_int_raw::R)."]
pub type LC_DMA_INT_RAW = crate::Reg<lc_dma_int_raw::LC_DMA_INT_RAW_SPEC>;
#[doc = "LCDCAM interrupt raw register, valid in level."]
pub mod lc_dma_int_raw;
#[doc = "LCDCAM interrupt status register.\n\nRead-only, reset value `0`. Fields: [`R`](lc_dma_int_st::R)."]
pub type LC_DMA_INT_ST = crate::Reg<lc_dma_int_st::LC_DMA_INT_ST_SPEC>;
#[doc = "LCDCAM interrupt status register."]
pub mod lc_dma_int_st;
#[doc = "LCDCAM interrupt clear register.\n\nWrite-only, reset value `0`. Fields: [`W`](lc_dma_int_clr::W)."]
pub type LC_DMA_INT_CLR = crate::Reg<lc_dma_int_clr::LC_DMA_INT_CLR_SPEC>;
#[doc = "LCDCAM interrupt clear register."]
pub mod lc_dma_int_clr;
#[doc = "Version register\n\nRead-write, reset value `0x0250_4210`. Fields: [`R`](lc_reg_date::R), [`W`](lc_reg_date::W)."]
pub type LC_REG_DATE = crate::Reg<lc_reg_date::LC_REG_DATE_SPEC>;
#[doc = "Version register"]
pub mod lc_reg_date;
