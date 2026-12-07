#[doc = "Register `B_ROI_REGION4_7_QP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `B_ROI_REGION4_7_QP` writer"]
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
    #[doc = "Bits 0:6 - Configure H264 ROI region4 qp in video B,fixed qp or delta qp."]
    #[inline(always)]
    pub fn b_roi_region4_qp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:13 - Configure H264 ROI region5 qp in video B,fixed qp or delta qp."]
    #[inline(always)]
    pub fn b_roi_region5_qp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x7f) as u8)
    }
    #[doc = "Bits 14:20 - Configure H264 ROI region6 qp in video B,fixed qp or delta qp."]
    #[inline(always)]
    pub fn b_roi_region6_qp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x7f) as u8)
    }
    #[doc = "Bits 21:27 - Configure H264 ROI region7 qp in video B,fixed qp or delta qp."]
    #[inline(always)]
    pub fn b_roi_region7_qp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:6 - Configure H264 ROI region4 qp in video B,fixed qp or delta qp."]
    #[inline(always)]
    pub fn b_roi_region4_qp(&mut self) -> crate::FieldWriter<'_, B_ROI_REGION4_7_QP_SPEC, 7> {
        <crate::FieldWriter<'_, B_ROI_REGION4_7_QP_SPEC, 7>>::new(self, 0)
    }
    #[doc = "Bits 7:13 - Configure H264 ROI region5 qp in video B,fixed qp or delta qp."]
    #[inline(always)]
    pub fn b_roi_region5_qp(&mut self) -> crate::FieldWriter<'_, B_ROI_REGION4_7_QP_SPEC, 7> {
        <crate::FieldWriter<'_, B_ROI_REGION4_7_QP_SPEC, 7>>::new(self, 7)
    }
    #[doc = "Bits 14:20 - Configure H264 ROI region6 qp in video B,fixed qp or delta qp."]
    #[inline(always)]
    pub fn b_roi_region6_qp(&mut self) -> crate::FieldWriter<'_, B_ROI_REGION4_7_QP_SPEC, 7> {
        <crate::FieldWriter<'_, B_ROI_REGION4_7_QP_SPEC, 7>>::new(self, 14)
    }
    #[doc = "Bits 21:27 - Configure H264 ROI region7 qp in video B,fixed qp or delta qp."]
    #[inline(always)]
    pub fn b_roi_region7_qp(&mut self) -> crate::FieldWriter<'_, B_ROI_REGION4_7_QP_SPEC, 7> {
        <crate::FieldWriter<'_, B_ROI_REGION4_7_QP_SPEC, 7>>::new(self, 21)
    }
}
#[doc = "`B_ROI_REGION4_7_QP` register"]
pub struct B_ROI_REGION4_7_QP_SPEC;
unsafe impl crate::RegisterSpec for B_ROI_REGION4_7_QP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
