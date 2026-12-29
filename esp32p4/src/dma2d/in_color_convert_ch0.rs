#[doc = "Register `IN_COLOR_CONVERT_CH0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IN_COLOR_CONVERT_CH0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Set final color convert process and output type 0: RGB888 to RGB565 1: output directly 2: YUV444 to YUV422 3: YUV444 to YUV420\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum IN_COLOR_OUTPUT_SEL {
    #[doc = "0: RGB888 to RGB565."]
    Rgb888toRgb565 = 0,
    #[doc = "1: Direct output."]
    Direct         = 1,
    #[doc = "2: YUV444 to YUV422."]
    Yuv444toYuv422 = 2,
    #[doc = "3: YUV444 to YUV420."]
    Yuv444toYuv420 = 3,
}
impl From<IN_COLOR_OUTPUT_SEL> for u8 {
    #[inline(always)]
    fn from(variant: IN_COLOR_OUTPUT_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for IN_COLOR_OUTPUT_SEL {
    type Ux = u8;
}
impl crate::IsEnum for IN_COLOR_OUTPUT_SEL {}
impl crate::FieldReader<IN_COLOR_OUTPUT_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> IN_COLOR_OUTPUT_SEL {
        match self.bits {
            0 => IN_COLOR_OUTPUT_SEL::Rgb888toRgb565,
            1 => IN_COLOR_OUTPUT_SEL::Direct,
            2 => IN_COLOR_OUTPUT_SEL::Yuv444toYuv422,
            3 => IN_COLOR_OUTPUT_SEL::Yuv444toYuv420,
            _ => unreachable!(),
        }
    }
    #[doc = "RGB888 to RGB565."]
    #[inline(always)]
    pub fn is_rgb888to_rgb565(&self) -> bool {
        *self == IN_COLOR_OUTPUT_SEL::Rgb888toRgb565
    }
    #[doc = "Direct output."]
    #[inline(always)]
    pub fn is_direct(&self) -> bool {
        *self == IN_COLOR_OUTPUT_SEL::Direct
    }
    #[doc = "YUV444 to YUV422."]
    #[inline(always)]
    pub fn is_yuv444to_yuv422(&self) -> bool {
        *self == IN_COLOR_OUTPUT_SEL::Yuv444toYuv422
    }
    #[doc = "YUV444 to YUV420."]
    #[inline(always)]
    pub fn is_yuv444to_yuv420(&self) -> bool {
        *self == IN_COLOR_OUTPUT_SEL::Yuv444toYuv420
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, IN_COLOR_OUTPUT_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "RGB888 to RGB565."]
    #[inline(always)]
    pub fn rgb888to_rgb565(self) -> &'a mut REG::W {
        self.variant(IN_COLOR_OUTPUT_SEL::Rgb888toRgb565)
    }
    #[doc = "Direct output."]
    #[inline(always)]
    pub fn direct(self) -> &'a mut REG::W {
        self.variant(IN_COLOR_OUTPUT_SEL::Direct)
    }
    #[doc = "YUV444 to YUV422."]
    #[inline(always)]
    pub fn yuv444to_yuv422(self) -> &'a mut REG::W {
        self.variant(IN_COLOR_OUTPUT_SEL::Yuv444toYuv422)
    }
    #[doc = "YUV444 to YUV420."]
    #[inline(always)]
    pub fn yuv444to_yuv420(self) -> &'a mut REG::W {
        self.variant(IN_COLOR_OUTPUT_SEL::Yuv444toYuv420)
    }
}
#[doc = "Set first color convert process and input color type 0: YUV422/420 to YUV444 1: YUV422 2: YUV444/420 7: disable color space convert\n\nValue on reset: 7"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum IN_COLOR_INPUT_SEL {
    #[doc = "0: YUV422 or YUV420 to YUV444."]
    Yuv422or420toYuv444 = 0,
    #[doc = "1: YUV422 input."]
    Yuv422              = 1,
    #[doc = "2: YUV444 or YUV420 input."]
    Yuv444or420         = 2,
    #[doc = "7: Color conversion disabled."]
    Disabled            = 7,
}
impl From<IN_COLOR_INPUT_SEL> for u8 {
    #[inline(always)]
    fn from(variant: IN_COLOR_INPUT_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for IN_COLOR_INPUT_SEL {
    type Ux = u8;
}
impl crate::IsEnum for IN_COLOR_INPUT_SEL {}
impl crate::FieldReader<IN_COLOR_INPUT_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<IN_COLOR_INPUT_SEL> {
        match self.bits {
            0 => Some(IN_COLOR_INPUT_SEL::Yuv422or420toYuv444),
            1 => Some(IN_COLOR_INPUT_SEL::Yuv422),
            2 => Some(IN_COLOR_INPUT_SEL::Yuv444or420),
            7 => Some(IN_COLOR_INPUT_SEL::Disabled),
            _ => None,
        }
    }
    #[doc = "YUV422 or YUV420 to YUV444."]
    #[inline(always)]
    pub fn is_yuv422or420to_yuv444(&self) -> bool {
        *self == IN_COLOR_INPUT_SEL::Yuv422or420toYuv444
    }
    #[doc = "YUV422 input."]
    #[inline(always)]
    pub fn is_yuv422(&self) -> bool {
        *self == IN_COLOR_INPUT_SEL::Yuv422
    }
    #[doc = "YUV444 or YUV420 input."]
    #[inline(always)]
    pub fn is_yuv444or420(&self) -> bool {
        *self == IN_COLOR_INPUT_SEL::Yuv444or420
    }
    #[doc = "Color conversion disabled."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == IN_COLOR_INPUT_SEL::Disabled
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, IN_COLOR_INPUT_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "YUV422 or YUV420 to YUV444."]
    #[inline(always)]
    pub fn yuv422or420to_yuv444(self) -> &'a mut REG::W {
        self.variant(IN_COLOR_INPUT_SEL::Yuv422or420toYuv444)
    }
    #[doc = "YUV422 input."]
    #[inline(always)]
    pub fn yuv422(self) -> &'a mut REG::W {
        self.variant(IN_COLOR_INPUT_SEL::Yuv422)
    }
    #[doc = "YUV444 or YUV420 input."]
    #[inline(always)]
    pub fn yuv444or420(self) -> &'a mut REG::W {
        self.variant(IN_COLOR_INPUT_SEL::Yuv444or420)
    }
    #[doc = "Color conversion disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut REG::W {
        self.variant(IN_COLOR_INPUT_SEL::Disabled)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Set final color convert process and output type 0: RGB888 to RGB565 1: output directly 2: YUV444 to YUV422 3: YUV444 to YUV420"]
    #[inline(always)]
    pub fn in_color_output_sel_ch(&self) -> crate::FieldReader<IN_COLOR_OUTPUT_SEL> {
        <crate::FieldReader<IN_COLOR_OUTPUT_SEL>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Enable generic color convert modlue between color input & color output, need to configure parameter."]
    #[inline(always)]
    pub fn in_color_3b_proc_en_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:5 - Set first color convert process and input color type 0: YUV422/420 to YUV444 1: YUV422 2: YUV444/420 7: disable color space convert"]
    #[inline(always)]
    pub fn in_color_input_sel_ch(&self) -> crate::FieldReader<IN_COLOR_INPUT_SEL> {
        <crate::FieldReader<IN_COLOR_INPUT_SEL>>::new(((self.bits >> 3) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Set final color convert process and output type 0: RGB888 to RGB565 1: output directly 2: YUV444 to YUV422 3: YUV444 to YUV420"]
    #[inline(always)]
    pub fn in_color_output_sel_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, IN_COLOR_CONVERT_CH0_SPEC, 2, IN_COLOR_OUTPUT_SEL, crate::Safe>
    {
        < crate :: FieldWriter < '_ , IN_COLOR_CONVERT_CH0_SPEC , 2 , IN_COLOR_OUTPUT_SEL , crate :: Safe > > :: new (self , 0)
    }
    #[doc = "Bit 2 - Enable generic color convert modlue between color input & color output, need to configure parameter."]
    #[inline(always)]
    pub fn in_color_3b_proc_en_ch(&mut self) -> crate::BitWriter<'_, IN_COLOR_CONVERT_CH0_SPEC> {
        <crate::BitWriter<'_, IN_COLOR_CONVERT_CH0_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:5 - Set first color convert process and input color type 0: YUV422/420 to YUV444 1: YUV422 2: YUV444/420 7: disable color space convert"]
    #[inline(always)]
    pub fn in_color_input_sel_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, IN_COLOR_CONVERT_CH0_SPEC, 3, IN_COLOR_INPUT_SEL> {
        <crate::FieldWriter<'_, IN_COLOR_CONVERT_CH0_SPEC, 3, IN_COLOR_INPUT_SEL>>::new(self, 3)
    }
}
#[doc = "`IN_COLOR_CONVERT_CH0` register"]
pub struct IN_COLOR_CONVERT_CH0_SPEC;
unsafe impl crate::RegisterSpec for IN_COLOR_CONVERT_CH0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x38;
}
