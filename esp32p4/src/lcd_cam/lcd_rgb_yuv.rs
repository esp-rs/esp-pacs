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
#[doc = "0:BT601. 1:BT709.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum YUV_PROTOCOL {
    #[doc = "0: BT.601 conversion standard."]
    Bt601 = 0,
    #[doc = "1: BT.709 conversion standard."]
    Bt709 = 1,
}
impl From<YUV_PROTOCOL> for bool {
    #[inline(always)]
    fn from(variant: YUV_PROTOCOL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<YUV_PROTOCOL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> YUV_PROTOCOL {
        match self.bits {
            false => YUV_PROTOCOL::Bt601,
            true => YUV_PROTOCOL::Bt709,
        }
    }
    #[doc = "BT.601 conversion standard."]
    #[inline(always)]
    pub fn is_bt601(&self) -> bool {
        *self == YUV_PROTOCOL::Bt601
    }
    #[doc = "BT.709 conversion standard."]
    #[inline(always)]
    pub fn is_bt709(&self) -> bool {
        *self == YUV_PROTOCOL::Bt709
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, YUV_PROTOCOL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "BT.601 conversion standard."]
    #[inline(always)]
    pub fn bt601(self) -> &'a mut REG::W {
        self.variant(YUV_PROTOCOL::Bt601)
    }
    #[doc = "BT.709 conversion standard."]
    #[inline(always)]
    pub fn bt709(self) -> &'a mut REG::W {
        self.variant(YUV_PROTOCOL::Bt709)
    }
}
#[doc = "LIMIT or FULL mode of Data out. 0: limit. 1: full\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum COLOR_RANGE {
    #[doc = "0: Limited color range."]
    Limit = 0,
    #[doc = "1: Full color range."]
    Full  = 1,
}
impl From<COLOR_RANGE> for bool {
    #[inline(always)]
    fn from(variant: COLOR_RANGE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<COLOR_RANGE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> COLOR_RANGE {
        match self.bits {
            false => COLOR_RANGE::Limit,
            true => COLOR_RANGE::Full,
        }
    }
    #[doc = "Limited color range."]
    #[inline(always)]
    pub fn is_limit(&self) -> bool {
        *self == COLOR_RANGE::Limit
    }
    #[doc = "Full color range."]
    #[inline(always)]
    pub fn is_full(&self) -> bool {
        *self == COLOR_RANGE::Full
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, COLOR_RANGE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Limited color range."]
    #[inline(always)]
    pub fn limit(self) -> &'a mut REG::W {
        self.variant(COLOR_RANGE::Limit)
    }
    #[doc = "Full color range."]
    #[inline(always)]
    pub fn full(self) -> &'a mut REG::W {
        self.variant(COLOR_RANGE::Full)
    }
}
#[doc = "0: YUV to RGB. 1: RGB to YUV.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TRANS_MODE {
    #[doc = "0: YUV to RGB conversion."]
    YuvToRgb = 0,
    #[doc = "1: RGB to YUV conversion."]
    RgbToYuv = 1,
}
impl From<TRANS_MODE> for bool {
    #[inline(always)]
    fn from(variant: TRANS_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<TRANS_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TRANS_MODE {
        match self.bits {
            false => TRANS_MODE::YuvToRgb,
            true => TRANS_MODE::RgbToYuv,
        }
    }
    #[doc = "YUV to RGB conversion."]
    #[inline(always)]
    pub fn is_yuv_to_rgb(&self) -> bool {
        *self == TRANS_MODE::YuvToRgb
    }
    #[doc = "RGB to YUV conversion."]
    #[inline(always)]
    pub fn is_rgb_to_yuv(&self) -> bool {
        *self == TRANS_MODE::RgbToYuv
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, TRANS_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "YUV to RGB conversion."]
    #[inline(always)]
    pub fn yuv_to_rgb(self) -> &'a mut REG::W {
        self.variant(TRANS_MODE::YuvToRgb)
    }
    #[doc = "RGB to YUV conversion."]
    #[inline(always)]
    pub fn rgb_to_yuv(self) -> &'a mut REG::W {
        self.variant(TRANS_MODE::RgbToYuv)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 18:19 - 0:rgb888 trans to rgb565. 1:rgb565 trans to rgb888.2,3:disabled"]
    #[inline(always)]
    pub fn lcd_conv_rgb2rgb_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bit 20 - 1:invert every two 8bits input data. 2. disabled."]
    #[inline(always)]
    pub fn lcd_conv_8bits_data_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - 0: txtorx mode off. 1: txtorx mode on."]
    #[inline(always)]
    pub fn lcd_conv_txtorx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:23 - 0: to yuv422. 2: to yuv411. 1,3: disabled. To enable yuv2yuv mode, trans_mode must be set to 1."]
    #[inline(always)]
    pub fn lcd_conv_yuv2yuv_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:25 - 0: yuv422. 2: yuv411. When in yuv2yuv mode, yuv_mode decides the yuv mode of Data_in"]
    #[inline(always)]
    pub fn lcd_conv_yuv_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26 - 0:BT601. 1:BT709."]
    #[inline(always)]
    pub fn lcd_conv_protocol_mode(&self) -> crate::BitReader<YUV_PROTOCOL> {
        <crate::BitReader<YUV_PROTOCOL>>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - LIMIT or FULL mode of Data out. 0: limit. 1: full"]
    #[inline(always)]
    pub fn lcd_conv_data_out_mode(&self) -> crate::BitReader<COLOR_RANGE> {
        <crate::BitReader<COLOR_RANGE>>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - LIMIT or FULL mode of Data in. 0: limit. 1: full"]
    #[inline(always)]
    pub fn lcd_conv_data_in_mode(&self) -> crate::BitReader<COLOR_RANGE> {
        <crate::BitReader<COLOR_RANGE>>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - 0: 16bits mode. 1: 8bits mode."]
    #[inline(always)]
    pub fn lcd_conv_mode_8bits_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - 0: YUV to RGB. 1: RGB to YUV."]
    #[inline(always)]
    pub fn lcd_conv_trans_mode(&self) -> crate::BitReader<TRANS_MODE> {
        <crate::BitReader<TRANS_MODE>>::new(((self.bits >> 30) & 1) != 0)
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
    #[doc = "Bits 18:19 - 0:rgb888 trans to rgb565. 1:rgb565 trans to rgb888.2,3:disabled"]
    #[inline(always)]
    pub fn lcd_conv_rgb2rgb_mode(&mut self) -> crate::FieldWriter<'_, LCD_RGB_YUV_SPEC, 2> {
        <crate::FieldWriter<'_, LCD_RGB_YUV_SPEC, 2>>::new(self, 18)
    }
    #[doc = "Bit 20 - 1:invert every two 8bits input data. 2. disabled."]
    #[inline(always)]
    pub fn lcd_conv_8bits_data_inv(&mut self) -> crate::BitWriter<'_, LCD_RGB_YUV_SPEC> {
        <crate::BitWriter<'_, LCD_RGB_YUV_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - 0: txtorx mode off. 1: txtorx mode on."]
    #[inline(always)]
    pub fn lcd_conv_txtorx(&mut self) -> crate::BitWriter<'_, LCD_RGB_YUV_SPEC> {
        <crate::BitWriter<'_, LCD_RGB_YUV_SPEC>>::new(self, 21)
    }
    #[doc = "Bits 22:23 - 0: to yuv422. 2: to yuv411. 1,3: disabled. To enable yuv2yuv mode, trans_mode must be set to 1."]
    #[inline(always)]
    pub fn lcd_conv_yuv2yuv_mode(&mut self) -> crate::FieldWriter<'_, LCD_RGB_YUV_SPEC, 2> {
        <crate::FieldWriter<'_, LCD_RGB_YUV_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bits 24:25 - 0: yuv422. 2: yuv411. When in yuv2yuv mode, yuv_mode decides the yuv mode of Data_in"]
    #[inline(always)]
    pub fn lcd_conv_yuv_mode(&mut self) -> crate::FieldWriter<'_, LCD_RGB_YUV_SPEC, 2> {
        <crate::FieldWriter<'_, LCD_RGB_YUV_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bit 26 - 0:BT601. 1:BT709."]
    #[inline(always)]
    pub fn lcd_conv_protocol_mode(
        &mut self,
    ) -> crate::BitWriter<'_, LCD_RGB_YUV_SPEC, YUV_PROTOCOL> {
        <crate::BitWriter<'_, LCD_RGB_YUV_SPEC, YUV_PROTOCOL>>::new(self, 26)
    }
    #[doc = "Bit 27 - LIMIT or FULL mode of Data out. 0: limit. 1: full"]
    #[inline(always)]
    pub fn lcd_conv_data_out_mode(
        &mut self,
    ) -> crate::BitWriter<'_, LCD_RGB_YUV_SPEC, COLOR_RANGE> {
        <crate::BitWriter<'_, LCD_RGB_YUV_SPEC, COLOR_RANGE>>::new(self, 27)
    }
    #[doc = "Bit 28 - LIMIT or FULL mode of Data in. 0: limit. 1: full"]
    #[inline(always)]
    pub fn lcd_conv_data_in_mode(&mut self) -> crate::BitWriter<'_, LCD_RGB_YUV_SPEC, COLOR_RANGE> {
        <crate::BitWriter<'_, LCD_RGB_YUV_SPEC, COLOR_RANGE>>::new(self, 28)
    }
    #[doc = "Bit 29 - 0: 16bits mode. 1: 8bits mode."]
    #[inline(always)]
    pub fn lcd_conv_mode_8bits_on(&mut self) -> crate::BitWriter<'_, LCD_RGB_YUV_SPEC> {
        <crate::BitWriter<'_, LCD_RGB_YUV_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - 0: YUV to RGB. 1: RGB to YUV."]
    #[inline(always)]
    pub fn lcd_conv_trans_mode(&mut self) -> crate::BitWriter<'_, LCD_RGB_YUV_SPEC, TRANS_MODE> {
        <crate::BitWriter<'_, LCD_RGB_YUV_SPEC, TRANS_MODE>>::new(self, 30)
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
    const RESET_VALUE: u32 = 0x00cc_0000;
}
