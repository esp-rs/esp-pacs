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
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Set final color convert process and output type 0: RGB888 to RGB565 1: output directly 2: YUV444 to YUV422 3: YUV444 to YUV420"]
    #[inline(always)]
    pub fn in_color_output_sel_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Enable generic color convert modlue between color input & color output, need to configure parameter."]
    #[inline(always)]
    pub fn in_color_3b_proc_en_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:5 - Set first color convert process and input color type 0: YUV422/420 to YUV444 1: YUV422 2: YUV444/420 7: disable color space convert"]
    #[inline(always)]
    pub fn in_color_input_sel_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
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
    ) -> crate::FieldWriter<'_, IN_COLOR_CONVERT_CH0_SPEC, 2> {
        <crate::FieldWriter<'_, IN_COLOR_CONVERT_CH0_SPEC, 2>>::new(self, 0)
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
    ) -> crate::FieldWriter<'_, IN_COLOR_CONVERT_CH0_SPEC, 3> {
        <crate::FieldWriter<'_, IN_COLOR_CONVERT_CH0_SPEC, 3>>::new(self, 3)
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
