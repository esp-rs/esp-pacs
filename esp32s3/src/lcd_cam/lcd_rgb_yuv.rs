#[doc = "Register `LCD_RGB_YUV` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCD_RGB_YUV` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 20 - Swap every two 8-bit input data. 1: Enabled. 0: Disabled."]
    #[inline(always)]
    pub fn lcd_conv_8bits_data_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 22:23 - In YUV-to-YUV mode, 0: data is converted to YUV422 format. 1: data is converted to YUV420 format. 2: data is converted to YUV411 format. 3: disabled. To enable YUV-to-YUV mode, LCD_CAM_LCD_CONV_TRANS_MODE must be set to 1."]
    #[inline(always)]
    pub fn lcd_conv_yuv2yuv_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:25 - In YUV-to-YUV mode and YUV-to-RGB mode, LCD_CAM_LCD_CONV_YUV_MODE decides the YUV mode of input data. 0: input data is in YUV422 format. 1: input data is in YUV420 format. 2: input data is in YUV411 format. In RGB-to-YUV mode, 0: data is converted to YUV422 format. 1: data is converted to YUV420 format. 2: data is converted to YUV411 format."]
    #[inline(always)]
    pub fn lcd_conv_yuv_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26 - 0: BT601. 1: BT709."]
    #[inline(always)]
    pub fn lcd_conv_protocol_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Configure color range for output data. 0: limited color range. 1: full color range."]
    #[inline(always)]
    pub fn lcd_conv_data_out_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Configure color range for input data. 0: limited color range. 1: full color range."]
    #[inline(always)]
    pub fn lcd_conv_data_in_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - 0: 16-bit mode. 1: 8-bit mode."]
    #[inline(always)]
    pub fn lcd_conv_mode_8bits_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - 0: converted to RGB format. 1: converted to YUV format."]
    #[inline(always)]
    pub fn lcd_conv_trans_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - 0: Bypass converter. 1: Enable converter."]
    #[inline(always)]
    pub fn lcd_conv_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 20 - Swap every two 8-bit input data. 1: Enabled. 0: Disabled."]
    #[inline(always)]
    pub fn lcd_conv_8bits_data_inv(&mut self) -> crate::BitWriter<'_, LCD_RGB_YUV_SPEC> {
        <crate::BitWriter<'_, LCD_RGB_YUV_SPEC>>::new(self, 20)
    }
    #[doc = "Bits 22:23 - In YUV-to-YUV mode, 0: data is converted to YUV422 format. 1: data is converted to YUV420 format. 2: data is converted to YUV411 format. 3: disabled. To enable YUV-to-YUV mode, LCD_CAM_LCD_CONV_TRANS_MODE must be set to 1."]
    #[inline(always)]
    pub fn lcd_conv_yuv2yuv_mode(&mut self) -> crate::FieldWriter<'_, LCD_RGB_YUV_SPEC, 2> {
        <crate::FieldWriter<'_, LCD_RGB_YUV_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bits 24:25 - In YUV-to-YUV mode and YUV-to-RGB mode, LCD_CAM_LCD_CONV_YUV_MODE decides the YUV mode of input data. 0: input data is in YUV422 format. 1: input data is in YUV420 format. 2: input data is in YUV411 format. In RGB-to-YUV mode, 0: data is converted to YUV422 format. 1: data is converted to YUV420 format. 2: data is converted to YUV411 format."]
    #[inline(always)]
    pub fn lcd_conv_yuv_mode(&mut self) -> crate::FieldWriter<'_, LCD_RGB_YUV_SPEC, 2> {
        <crate::FieldWriter<'_, LCD_RGB_YUV_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bit 26 - 0: BT601. 1: BT709."]
    #[inline(always)]
    pub fn lcd_conv_protocol_mode(&mut self) -> crate::BitWriter<'_, LCD_RGB_YUV_SPEC> {
        <crate::BitWriter<'_, LCD_RGB_YUV_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Configure color range for output data. 0: limited color range. 1: full color range."]
    #[inline(always)]
    pub fn lcd_conv_data_out_mode(&mut self) -> crate::BitWriter<'_, LCD_RGB_YUV_SPEC> {
        <crate::BitWriter<'_, LCD_RGB_YUV_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Configure color range for input data. 0: limited color range. 1: full color range."]
    #[inline(always)]
    pub fn lcd_conv_data_in_mode(&mut self) -> crate::BitWriter<'_, LCD_RGB_YUV_SPEC> {
        <crate::BitWriter<'_, LCD_RGB_YUV_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - 0: 16-bit mode. 1: 8-bit mode."]
    #[inline(always)]
    pub fn lcd_conv_mode_8bits_on(&mut self) -> crate::BitWriter<'_, LCD_RGB_YUV_SPEC> {
        <crate::BitWriter<'_, LCD_RGB_YUV_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - 0: converted to RGB format. 1: converted to YUV format."]
    #[inline(always)]
    pub fn lcd_conv_trans_mode(&mut self) -> crate::BitWriter<'_, LCD_RGB_YUV_SPEC> {
        <crate::BitWriter<'_, LCD_RGB_YUV_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - 0: Bypass converter. 1: Enable converter."]
    #[inline(always)]
    pub fn lcd_conv_enable(&mut self) -> crate::BitWriter<'_, LCD_RGB_YUV_SPEC> {
        <crate::BitWriter<'_, LCD_RGB_YUV_SPEC>>::new(self, 31)
    }
}
#[doc = "`LCD_RGB_YUV` register"]
pub struct LCD_RGB_YUV_SPEC;
unsafe impl crate::RegisterSpec for LCD_RGB_YUV_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
