#[doc = "Register `OUT_COLOR_PARAM2_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_COLOR_PARAM2_CH%s` writer"]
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
    #[doc = "Bits 0:20 - Set first 2 parameter of midium significant byte of pending 3 bytes"]
    #[inline(always)]
    pub fn out_color_param_m0_ch(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x001f_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:20 - Set first 2 parameter of midium significant byte of pending 3 bytes"]
    #[inline(always)]
    pub fn out_color_param_m0_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, OUT_COLOR_PARAM2_CH_SPEC, 21, u32> {
        <crate::FieldWriter<'_, OUT_COLOR_PARAM2_CH_SPEC, 21, u32>>::new(self, 0)
    }
}
#[doc = "`OUT_COLOR_PARAM2_CH%s` register"]
pub struct OUT_COLOR_PARAM2_CH_SPEC;
unsafe impl crate::RegisterSpec for OUT_COLOR_PARAM2_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x001e_712a;
}
