#[doc = "Register `A_DECI_SCORE_OFFSET` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `A_DECI_SCORE_OFFSET` writer"]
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
    #[doc = "Bits 0:5 - Configures video A i16x16 MB decimate score offset. This offset will be added to i16x16 MB score."]
    #[inline(always)]
    pub fn a_i16x16_deci_score_offset(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11 - Configures video A I chroma MB decimate score offset. This offset will be added to I chroma MB score."]
    #[inline(always)]
    pub fn a_i_chroma_deci_score_offset(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bits 12:17 - Configures video A p16x16 MB decimate score offset. This offset will be added to p16x16 MB score."]
    #[inline(always)]
    pub fn a_p16x16_deci_score_offset(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x3f) as u8)
    }
    #[doc = "Bits 18:23 - Configures video A p chroma MB decimate score offset. This offset will be added to p chroma MB score."]
    #[inline(always)]
    pub fn a_p_chroma_deci_score_offset(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - Configures video A i16x16 MB decimate score offset. This offset will be added to i16x16 MB score."]
    #[inline(always)]
    pub fn a_i16x16_deci_score_offset(
        &mut self,
    ) -> crate::FieldWriter<'_, A_DECI_SCORE_OFFSET_SPEC, 6> {
        <crate::FieldWriter<'_, A_DECI_SCORE_OFFSET_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:11 - Configures video A I chroma MB decimate score offset. This offset will be added to I chroma MB score."]
    #[inline(always)]
    pub fn a_i_chroma_deci_score_offset(
        &mut self,
    ) -> crate::FieldWriter<'_, A_DECI_SCORE_OFFSET_SPEC, 6> {
        <crate::FieldWriter<'_, A_DECI_SCORE_OFFSET_SPEC, 6>>::new(self, 6)
    }
    #[doc = "Bits 12:17 - Configures video A p16x16 MB decimate score offset. This offset will be added to p16x16 MB score."]
    #[inline(always)]
    pub fn a_p16x16_deci_score_offset(
        &mut self,
    ) -> crate::FieldWriter<'_, A_DECI_SCORE_OFFSET_SPEC, 6> {
        <crate::FieldWriter<'_, A_DECI_SCORE_OFFSET_SPEC, 6>>::new(self, 12)
    }
    #[doc = "Bits 18:23 - Configures video A p chroma MB decimate score offset. This offset will be added to p chroma MB score."]
    #[inline(always)]
    pub fn a_p_chroma_deci_score_offset(
        &mut self,
    ) -> crate::FieldWriter<'_, A_DECI_SCORE_OFFSET_SPEC, 6> {
        <crate::FieldWriter<'_, A_DECI_SCORE_OFFSET_SPEC, 6>>::new(self, 18)
    }
}
#[doc = "`A_DECI_SCORE_OFFSET` register"]
pub struct A_DECI_SCORE_OFFSET_SPEC;
unsafe impl crate::RegisterSpec for A_DECI_SCORE_OFFSET_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
