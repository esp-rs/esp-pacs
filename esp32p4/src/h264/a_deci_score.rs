#[doc = "Register `A_DECI_SCORE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `A_DECI_SCORE` writer"]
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
    #[doc = "Bits 0:9 - Configures video A chroma MB decimate score. When chroma score is smaller than it, chroma decimate will be enable."]
    #[inline(always)]
    pub fn a_c_deci_score(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:19 - Configures video A luma MB decimate score. When luma score is smaller than it, luma decimate will be enable."]
    #[inline(always)]
    pub fn a_l_deci_score(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 10) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - Configures video A chroma MB decimate score. When chroma score is smaller than it, chroma decimate will be enable."]
    #[inline(always)]
    pub fn a_c_deci_score(&mut self) -> crate::FieldWriter<'_, A_DECI_SCORE_SPEC, 10, u16> {
        <crate::FieldWriter<'_, A_DECI_SCORE_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bits 10:19 - Configures video A luma MB decimate score. When luma score is smaller than it, luma decimate will be enable."]
    #[inline(always)]
    pub fn a_l_deci_score(&mut self) -> crate::FieldWriter<'_, A_DECI_SCORE_SPEC, 10, u16> {
        <crate::FieldWriter<'_, A_DECI_SCORE_SPEC, 10, u16>>::new(self, 10)
    }
}
#[doc = "`A_DECI_SCORE` register"]
pub struct A_DECI_SCORE_SPEC;
unsafe impl crate::RegisterSpec for A_DECI_SCORE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
