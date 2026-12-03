#[doc = "Register `B_ROI_CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `B_ROI_CONFIG` writer"]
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
    #[doc = "Bit 0 - Configure whether or not to enable ROI in video B.\\\\0:not enable ROI\\\\1:enable ROI."]
    #[inline(always)]
    pub fn b_roi_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configure the mode of ROI in video B.\\\\0:fixed qp\\\\1:delta qp."]
    #[inline(always)]
    pub fn b_roi_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configure whether or not to enable ROI in video B.\\\\0:not enable ROI\\\\1:enable ROI."]
    #[inline(always)]
    pub fn b_roi_en(&mut self) -> crate::BitWriter<'_, B_ROI_CONFIG_SPEC> {
        <crate::BitWriter<'_, B_ROI_CONFIG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configure the mode of ROI in video B.\\\\0:fixed qp\\\\1:delta qp."]
    #[inline(always)]
    pub fn b_roi_mode(&mut self) -> crate::BitWriter<'_, B_ROI_CONFIG_SPEC> {
        <crate::BitWriter<'_, B_ROI_CONFIG_SPEC>>::new(self, 1)
    }
}
#[doc = "`B_ROI_CONFIG` register"]
pub struct B_ROI_CONFIG_SPEC;
unsafe impl crate::RegisterSpec for B_ROI_CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
