#[doc = "Register `A_RC_CONF1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `A_RC_CONF1` writer"]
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
    #[doc = "Bits 0:2 - Configures video A chroma DC QP offset based on Chroma QP. Chroma DC QP = Chroma QP(after map) + reg_chroma_dc_qp_delta."]
    #[inline(always)]
    pub fn a_chroma_dc_qp_delta(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:6 - Configures video A chroma QP offset based on luma QP. Chroma QP(before map) = Luma QP + reg_chroma_qp_delta."]
    #[inline(always)]
    pub fn a_chroma_qp_delta(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x0f) as u8)
    }
    #[doc = "Bits 7:12 - Configures video A allowed luma QP min value."]
    #[inline(always)]
    pub fn a_qp_min(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x3f) as u8)
    }
    #[doc = "Bits 13:18 - Configures video A allowed luma QP max value."]
    #[inline(always)]
    pub fn a_qp_max(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0x3f) as u8)
    }
    #[doc = "Bits 19:30 - Configures vdieo A frame level predicted MB MAD value."]
    #[inline(always)]
    pub fn a_mad_frame_pred(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 19) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Configures video A chroma DC QP offset based on Chroma QP. Chroma DC QP = Chroma QP(after map) + reg_chroma_dc_qp_delta."]
    #[inline(always)]
    pub fn a_chroma_dc_qp_delta(&mut self) -> crate::FieldWriter<'_, A_RC_CONF1_SPEC, 3> {
        <crate::FieldWriter<'_, A_RC_CONF1_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:6 - Configures video A chroma QP offset based on luma QP. Chroma QP(before map) = Luma QP + reg_chroma_qp_delta."]
    #[inline(always)]
    pub fn a_chroma_qp_delta(&mut self) -> crate::FieldWriter<'_, A_RC_CONF1_SPEC, 4> {
        <crate::FieldWriter<'_, A_RC_CONF1_SPEC, 4>>::new(self, 3)
    }
    #[doc = "Bits 7:12 - Configures video A allowed luma QP min value."]
    #[inline(always)]
    pub fn a_qp_min(&mut self) -> crate::FieldWriter<'_, A_RC_CONF1_SPEC, 6> {
        <crate::FieldWriter<'_, A_RC_CONF1_SPEC, 6>>::new(self, 7)
    }
    #[doc = "Bits 13:18 - Configures video A allowed luma QP max value."]
    #[inline(always)]
    pub fn a_qp_max(&mut self) -> crate::FieldWriter<'_, A_RC_CONF1_SPEC, 6> {
        <crate::FieldWriter<'_, A_RC_CONF1_SPEC, 6>>::new(self, 13)
    }
    #[doc = "Bits 19:30 - Configures vdieo A frame level predicted MB MAD value."]
    #[inline(always)]
    pub fn a_mad_frame_pred(&mut self) -> crate::FieldWriter<'_, A_RC_CONF1_SPEC, 12, u16> {
        <crate::FieldWriter<'_, A_RC_CONF1_SPEC, 12, u16>>::new(self, 19)
    }
}
#[doc = "`A_RC_CONF1` register"]
pub struct A_RC_CONF1_SPEC;
unsafe impl crate::RegisterSpec for A_RC_CONF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
