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
    #[doc = "0x00 - LCD clock configuration register"]
    #[inline(always)]
    pub const fn lcd_clock(self) -> LCD_CLOCK {
        unsafe { <LCD_CLOCK>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Camera clock configuration register"]
    #[inline(always)]
    pub const fn cam_ctrl(self) -> CAM_CTRL {
        unsafe { <CAM_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Camera control register"]
    #[inline(always)]
    pub const fn cam_ctrl1(self) -> CAM_CTRL1 {
        unsafe { <CAM_CTRL1>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Camera data format conversion register"]
    #[inline(always)]
    pub const fn cam_rgb_yuv(self) -> CAM_RGB_YUV {
        unsafe { <CAM_RGB_YUV>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - LCD data format conversion register"]
    #[inline(always)]
    pub const fn lcd_rgb_yuv(self) -> LCD_RGB_YUV {
        unsafe { <LCD_RGB_YUV>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - LCD user configuration register"]
    #[inline(always)]
    pub const fn lcd_user(self) -> LCD_USER {
        unsafe { <LCD_USER>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - LCD MISC configuration register"]
    #[inline(always)]
    pub const fn lcd_misc(self) -> LCD_MISC {
        unsafe { <LCD_MISC>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - LCD signal configuration register"]
    #[inline(always)]
    pub const fn lcd_ctrl(self) -> LCD_CTRL {
        unsafe { <LCD_CTRL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - LCD signal configuration register 1"]
    #[inline(always)]
    pub const fn lcd_ctrl1(self) -> LCD_CTRL1 {
        unsafe { <LCD_CTRL1>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - LCD signal configuration register 2"]
    #[inline(always)]
    pub const fn lcd_ctrl2(self) -> LCD_CTRL2 {
        unsafe { <LCD_CTRL2>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - LCD command value configuration register"]
    #[inline(always)]
    pub const fn lcd_cmd_val(self) -> LCD_CMD_VAL {
        unsafe { <LCD_CMD_VAL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x30 - LCD signal delay configuration register"]
    #[inline(always)]
    pub const fn lcd_dly_mode(self) -> LCD_DLY_MODE {
        unsafe { <LCD_DLY_MODE>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x38 - LCD data delay configuration register"]
    #[inline(always)]
    pub const fn lcd_data_dout_mode(self) -> LCD_DATA_DOUT_MODE {
        unsafe { <LCD_DATA_DOUT_MODE>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x64 - LCD_CAM GDMA interrupt enable register"]
    #[inline(always)]
    pub const fn lc_dma_int_ena(self) -> LC_DMA_INT_ENA {
        unsafe { <LC_DMA_INT_ENA>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - LCD_CAM GDMA raw interrupt status register"]
    #[inline(always)]
    pub const fn lc_dma_int_raw(self) -> LC_DMA_INT_RAW {
        unsafe { <LC_DMA_INT_RAW>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - LCD_CAM GDMA masked interrupt status register"]
    #[inline(always)]
    pub const fn lc_dma_int_st(self) -> LC_DMA_INT_ST {
        unsafe { <LC_DMA_INT_ST>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - LCD_CAM GDMA interrupt clear register"]
    #[inline(always)]
    pub const fn lc_dma_int_clr(self) -> LC_DMA_INT_CLR {
        unsafe { <LC_DMA_INT_CLR>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0xfc - Version control register"]
    #[inline(always)]
    pub const fn lc_reg_date(self) -> LC_REG_DATE {
        unsafe { <LC_REG_DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "LCD clock configuration register\n\nRead-write, reset value `0`. Fields: [`R`](lcd_clock::R), [`W`](lcd_clock::W)."]
pub type LCD_CLOCK = crate::Reg<lcd_clock::LCD_CLOCK_SPEC>;
#[doc = "LCD clock configuration register"]
pub mod lcd_clock;
#[doc = "Camera clock configuration register\n\nRead-write, reset value `0`. Fields: [`R`](cam_ctrl::R), [`W`](cam_ctrl::W)."]
pub type CAM_CTRL = crate::Reg<cam_ctrl::CAM_CTRL_SPEC>;
#[doc = "Camera clock configuration register"]
pub mod cam_ctrl;
#[doc = "Camera control register\n\nRead-write, reset value `0`. Fields: [`R`](cam_ctrl1::R), [`W`](cam_ctrl1::W)."]
pub type CAM_CTRL1 = crate::Reg<cam_ctrl1::CAM_CTRL1_SPEC>;
#[doc = "Camera control register"]
pub mod cam_ctrl1;
#[doc = "Camera data format conversion register\n\nRead-write, reset value `0`. Fields: [`R`](cam_rgb_yuv::R), [`W`](cam_rgb_yuv::W)."]
pub type CAM_RGB_YUV = crate::Reg<cam_rgb_yuv::CAM_RGB_YUV_SPEC>;
#[doc = "Camera data format conversion register"]
pub mod cam_rgb_yuv;
#[doc = "LCD data format conversion register\n\nRead-write, reset value `0`. Fields: [`R`](lcd_rgb_yuv::R), [`W`](lcd_rgb_yuv::W)."]
pub type LCD_RGB_YUV = crate::Reg<lcd_rgb_yuv::LCD_RGB_YUV_SPEC>;
#[doc = "LCD data format conversion register"]
pub mod lcd_rgb_yuv;
#[doc = "LCD user configuration register\n\nRead-write, reset value `0`. Fields: [`R`](lcd_user::R), [`W`](lcd_user::W)."]
pub type LCD_USER = crate::Reg<lcd_user::LCD_USER_SPEC>;
#[doc = "LCD user configuration register"]
pub mod lcd_user;
#[doc = "LCD MISC configuration register\n\nRead-write, reset value `0x22`. Fields: [`R`](lcd_misc::R), [`W`](lcd_misc::W)."]
pub type LCD_MISC = crate::Reg<lcd_misc::LCD_MISC_SPEC>;
#[doc = "LCD MISC configuration register"]
pub mod lcd_misc;
#[doc = "LCD signal configuration register\n\nRead-write, reset value `0`. Fields: [`R`](lcd_ctrl::R), [`W`](lcd_ctrl::W)."]
pub type LCD_CTRL = crate::Reg<lcd_ctrl::LCD_CTRL_SPEC>;
#[doc = "LCD signal configuration register"]
pub mod lcd_ctrl;
#[doc = "LCD signal configuration register 1\n\nRead-write, reset value `0`. Fields: [`R`](lcd_ctrl1::R), [`W`](lcd_ctrl1::W)."]
pub type LCD_CTRL1 = crate::Reg<lcd_ctrl1::LCD_CTRL1_SPEC>;
#[doc = "LCD signal configuration register 1"]
pub mod lcd_ctrl1;
#[doc = "LCD signal configuration register 2\n\nRead-write, reset value `0`. Fields: [`R`](lcd_ctrl2::R), [`W`](lcd_ctrl2::W)."]
pub type LCD_CTRL2 = crate::Reg<lcd_ctrl2::LCD_CTRL2_SPEC>;
#[doc = "LCD signal configuration register 2"]
pub mod lcd_ctrl2;
#[doc = "LCD command value configuration register\n\nRead-write, reset value `0`. Fields: [`R`](lcd_cmd_val::R), [`W`](lcd_cmd_val::W)."]
pub type LCD_CMD_VAL = crate::Reg<lcd_cmd_val::LCD_CMD_VAL_SPEC>;
#[doc = "LCD command value configuration register"]
pub mod lcd_cmd_val;
#[doc = "LCD signal delay configuration register\n\nRead-write, reset value `0`. Fields: [`R`](lcd_dly_mode::R), [`W`](lcd_dly_mode::W)."]
pub type LCD_DLY_MODE = crate::Reg<lcd_dly_mode::LCD_DLY_MODE_SPEC>;
#[doc = "LCD signal delay configuration register"]
pub mod lcd_dly_mode;
#[doc = "LCD data delay configuration register\n\nRead-write, reset value `0`. Fields: [`R`](lcd_data_dout_mode::R), [`W`](lcd_data_dout_mode::W)."]
pub type LCD_DATA_DOUT_MODE = crate::Reg<lcd_data_dout_mode::LCD_DATA_DOUT_MODE_SPEC>;
#[doc = "LCD data delay configuration register"]
pub mod lcd_data_dout_mode;
#[doc = "LCD_CAM GDMA interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](lc_dma_int_ena::R), [`W`](lc_dma_int_ena::W)."]
pub type LC_DMA_INT_ENA = crate::Reg<lc_dma_int_ena::LC_DMA_INT_ENA_SPEC>;
#[doc = "LCD_CAM GDMA interrupt enable register"]
pub mod lc_dma_int_ena;
#[doc = "LCD_CAM GDMA raw interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](lc_dma_int_raw::R)."]
pub type LC_DMA_INT_RAW = crate::Reg<lc_dma_int_raw::LC_DMA_INT_RAW_SPEC>;
#[doc = "LCD_CAM GDMA raw interrupt status register"]
pub mod lc_dma_int_raw;
#[doc = "LCD_CAM GDMA masked interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](lc_dma_int_st::R)."]
pub type LC_DMA_INT_ST = crate::Reg<lc_dma_int_st::LC_DMA_INT_ST_SPEC>;
#[doc = "LCD_CAM GDMA masked interrupt status register"]
pub mod lc_dma_int_st;
#[doc = "LCD_CAM GDMA interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](lc_dma_int_clr::W)."]
pub type LC_DMA_INT_CLR = crate::Reg<lc_dma_int_clr::LC_DMA_INT_CLR_SPEC>;
#[doc = "LCD_CAM GDMA interrupt clear register"]
pub mod lc_dma_int_clr;
pub use crate::aes::{date as lc_reg_date, DATE as LC_REG_DATE};
