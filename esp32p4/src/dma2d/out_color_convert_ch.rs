#[doc = "Register `OUT_COLOR_CONVERT_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_COLOR_CONVERT_CH%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Set final color convert process and output type 0: RGB888 to RGB565 1: YUV444 to YUV422 2: output directly\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum OUT_COLOR_OUTPUT_SEL {
    #[doc = "0: RGB888 to RGB565."]
    Rgb888toRgb565 = 0,
    #[doc = "1: YUV444 to YUV422."]
    Yuv444toYuv422 = 1,
    #[doc = "2: Direct output."]
    Direct         = 2,
}
impl From<OUT_COLOR_OUTPUT_SEL> for u8 {
    #[inline(always)]
    fn from(variant: OUT_COLOR_OUTPUT_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for OUT_COLOR_OUTPUT_SEL {
    type Ux = u8;
}
impl crate::IsEnum for OUT_COLOR_OUTPUT_SEL {}
impl crate::FieldReader<OUT_COLOR_OUTPUT_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<OUT_COLOR_OUTPUT_SEL> {
        match self.bits {
            0 => Some(OUT_COLOR_OUTPUT_SEL::Rgb888toRgb565),
            1 => Some(OUT_COLOR_OUTPUT_SEL::Yuv444toYuv422),
            2 => Some(OUT_COLOR_OUTPUT_SEL::Direct),
            _ => None,
        }
    }
    #[doc = "RGB888 to RGB565."]
    #[inline(always)]
    pub fn is_rgb888to_rgb565(&self) -> bool {
        *self == OUT_COLOR_OUTPUT_SEL::Rgb888toRgb565
    }
    #[doc = "YUV444 to YUV422."]
    #[inline(always)]
    pub fn is_yuv444to_yuv422(&self) -> bool {
        *self == OUT_COLOR_OUTPUT_SEL::Yuv444toYuv422
    }
    #[doc = "Direct output."]
    #[inline(always)]
    pub fn is_direct(&self) -> bool {
        *self == OUT_COLOR_OUTPUT_SEL::Direct
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, OUT_COLOR_OUTPUT_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "RGB888 to RGB565."]
    #[inline(always)]
    pub fn rgb888to_rgb565(self) -> &'a mut REG::W {
        self.variant(OUT_COLOR_OUTPUT_SEL::Rgb888toRgb565)
    }
    #[doc = "YUV444 to YUV422."]
    #[inline(always)]
    pub fn yuv444to_yuv422(self) -> &'a mut REG::W {
        self.variant(OUT_COLOR_OUTPUT_SEL::Yuv444toYuv422)
    }
    #[doc = "Direct output."]
    #[inline(always)]
    pub fn direct(self) -> &'a mut REG::W {
        self.variant(OUT_COLOR_OUTPUT_SEL::Direct)
    }
}
#[doc = "Set first color convert process and input color type 0: RGB565 to RGB888 1: YUV422 to YUV444 2: Other 2byte/pixel type 3: Other 3byte/pixel type 7: disable color space convert\n\nValue on reset: 7"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum OUT_COLOR_INPUT_SEL {
    #[doc = "0: RGB565 to RGB888."]
    Rgb565toRgb888 = 0,
    #[doc = "1: YUV422 to YUV444."]
    Yuv422toYuv444 = 1,
    #[doc = "2: Other 2-byte input."]
    Other2byte     = 2,
    #[doc = "3: Other 3-byte input."]
    Other3byte     = 3,
    #[doc = "7: Color conversion disabled."]
    Disabled       = 7,
}
impl From<OUT_COLOR_INPUT_SEL> for u8 {
    #[inline(always)]
    fn from(variant: OUT_COLOR_INPUT_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for OUT_COLOR_INPUT_SEL {
    type Ux = u8;
}
impl crate::IsEnum for OUT_COLOR_INPUT_SEL {}
impl crate::FieldReader<OUT_COLOR_INPUT_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<OUT_COLOR_INPUT_SEL> {
        match self.bits {
            0 => Some(OUT_COLOR_INPUT_SEL::Rgb565toRgb888),
            1 => Some(OUT_COLOR_INPUT_SEL::Yuv422toYuv444),
            2 => Some(OUT_COLOR_INPUT_SEL::Other2byte),
            3 => Some(OUT_COLOR_INPUT_SEL::Other3byte),
            7 => Some(OUT_COLOR_INPUT_SEL::Disabled),
            _ => None,
        }
    }
    #[doc = "RGB565 to RGB888."]
    #[inline(always)]
    pub fn is_rgb565to_rgb888(&self) -> bool {
        *self == OUT_COLOR_INPUT_SEL::Rgb565toRgb888
    }
    #[doc = "YUV422 to YUV444."]
    #[inline(always)]
    pub fn is_yuv422to_yuv444(&self) -> bool {
        *self == OUT_COLOR_INPUT_SEL::Yuv422toYuv444
    }
    #[doc = "Other 2-byte input."]
    #[inline(always)]
    pub fn is_other2byte(&self) -> bool {
        *self == OUT_COLOR_INPUT_SEL::Other2byte
    }
    #[doc = "Other 3-byte input."]
    #[inline(always)]
    pub fn is_other3byte(&self) -> bool {
        *self == OUT_COLOR_INPUT_SEL::Other3byte
    }
    #[doc = "Color conversion disabled."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == OUT_COLOR_INPUT_SEL::Disabled
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, OUT_COLOR_INPUT_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "RGB565 to RGB888."]
    #[inline(always)]
    pub fn rgb565to_rgb888(self) -> &'a mut REG::W {
        self.variant(OUT_COLOR_INPUT_SEL::Rgb565toRgb888)
    }
    #[doc = "YUV422 to YUV444."]
    #[inline(always)]
    pub fn yuv422to_yuv444(self) -> &'a mut REG::W {
        self.variant(OUT_COLOR_INPUT_SEL::Yuv422toYuv444)
    }
    #[doc = "Other 2-byte input."]
    #[inline(always)]
    pub fn other2byte(self) -> &'a mut REG::W {
        self.variant(OUT_COLOR_INPUT_SEL::Other2byte)
    }
    #[doc = "Other 3-byte input."]
    #[inline(always)]
    pub fn other3byte(self) -> &'a mut REG::W {
        self.variant(OUT_COLOR_INPUT_SEL::Other3byte)
    }
    #[doc = "Color conversion disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut REG::W {
        self.variant(OUT_COLOR_INPUT_SEL::Disabled)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Set final color convert process and output type 0: RGB888 to RGB565 1: YUV444 to YUV422 2: output directly"]
    #[inline(always)]
    pub fn out_color_output_sel_ch(&self) -> crate::FieldReader<OUT_COLOR_OUTPUT_SEL> {
        <crate::FieldReader<OUT_COLOR_OUTPUT_SEL>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Enable generic color convert modlue between color input & color output, need to configure parameter."]
    #[inline(always)]
    pub fn out_color_3b_proc_en_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:5 - Set first color convert process and input color type 0: RGB565 to RGB888 1: YUV422 to YUV444 2: Other 2byte/pixel type 3: Other 3byte/pixel type 7: disable color space convert"]
    #[inline(always)]
    pub fn out_color_input_sel_ch(&self) -> crate::FieldReader<OUT_COLOR_INPUT_SEL> {
        <crate::FieldReader<OUT_COLOR_INPUT_SEL>>::new(((self.bits >> 3) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Set final color convert process and output type 0: RGB888 to RGB565 1: YUV444 to YUV422 2: output directly"]
    #[inline(always)]
    pub fn out_color_output_sel_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, OUT_COLOR_CONVERT_CH_SPEC, 2, OUT_COLOR_OUTPUT_SEL> {
        <crate::FieldWriter<'_, OUT_COLOR_CONVERT_CH_SPEC, 2, OUT_COLOR_OUTPUT_SEL>>::new(self, 0)
    }
    #[doc = "Bit 2 - Enable generic color convert modlue between color input & color output, need to configure parameter."]
    #[inline(always)]
    pub fn out_color_3b_proc_en_ch(&mut self) -> crate::BitWriter<'_, OUT_COLOR_CONVERT_CH_SPEC> {
        <crate::BitWriter<'_, OUT_COLOR_CONVERT_CH_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:5 - Set first color convert process and input color type 0: RGB565 to RGB888 1: YUV422 to YUV444 2: Other 2byte/pixel type 3: Other 3byte/pixel type 7: disable color space convert"]
    #[inline(always)]
    pub fn out_color_input_sel_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, OUT_COLOR_CONVERT_CH_SPEC, 3, OUT_COLOR_INPUT_SEL> {
        <crate::FieldWriter<'_, OUT_COLOR_CONVERT_CH_SPEC, 3, OUT_COLOR_INPUT_SEL>>::new(self, 3)
    }
}
#[doc = "`OUT_COLOR_CONVERT_CH%s` register"]
pub struct OUT_COLOR_CONVERT_CH_SPEC;
unsafe impl crate::RegisterSpec for OUT_COLOR_CONVERT_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x38;
}
