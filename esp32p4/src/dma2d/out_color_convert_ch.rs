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
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Set final color convert process and output type 0: RGB888 to RGB565 1: YUV444 to YUV422 2: output directly"]
    #[inline(always)]
    pub fn out_color_output_sel_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Enable generic color convert modlue between color input & color output, need to configure parameter."]
    #[inline(always)]
    pub fn out_color_3b_proc_en_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:5 - Set first color convert process and input color type 0: RGB565 to RGB888 1: YUV422 to YUV444 2: Other 2byte/pixel type 3: Other 3byte/pixel type 7: disable color space convert"]
    #[inline(always)]
    pub fn out_color_input_sel_ch(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:1 - Set final color convert process and output type 0: RGB888 to RGB565 1: YUV444 to YUV422 2: output directly"]
    #[inline(always)]
    pub fn out_color_output_sel_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, OUT_COLOR_CONVERT_CH_SPEC, 2> {
        <crate::FieldWriter<'_, OUT_COLOR_CONVERT_CH_SPEC, 2>>::new(self, 0)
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
    ) -> crate::FieldWriter<'_, OUT_COLOR_CONVERT_CH_SPEC, 3> {
        <crate::FieldWriter<'_, OUT_COLOR_CONVERT_CH_SPEC, 3>>::new(self, 3)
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
