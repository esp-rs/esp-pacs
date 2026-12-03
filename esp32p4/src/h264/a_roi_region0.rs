#[doc = "Register `A_ROI_REGION0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `A_ROI_REGION0` writer"]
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
    #[doc = "Bits 0:6 - Configures the horizontal start macroblocks of region 0 in Video A."]
    #[inline(always)]
    pub fn x(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:13 - Configures the vertical start macroblocks of region 0 in Video A."]
    #[inline(always)]
    pub fn y(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x7f) as u8)
    }
    #[doc = "Bits 14:20 - Configures the number of macroblocks in horizontal direction of the region 0 in Video A."]
    #[inline(always)]
    pub fn x_len(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x7f) as u8)
    }
    #[doc = "Bits 21:27 - Configures the number of macroblocks in vertical direction of the region 0 in Video A."]
    #[inline(always)]
    pub fn y_len(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 0x7f) as u8)
    }
    #[doc = "Bit 28 - Configures whether or not to open Video A ROI of region 0 .\\\\0:Close ROI\\\\1:Open ROI."]
    #[inline(always)]
    pub fn en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:6 - Configures the horizontal start macroblocks of region 0 in Video A."]
    #[inline(always)]
    pub fn x(&mut self) -> crate::FieldWriter<'_, A_ROI_REGION0_SPEC, 7> {
        <crate::FieldWriter<'_, A_ROI_REGION0_SPEC, 7>>::new(self, 0)
    }
    #[doc = "Bits 7:13 - Configures the vertical start macroblocks of region 0 in Video A."]
    #[inline(always)]
    pub fn y(&mut self) -> crate::FieldWriter<'_, A_ROI_REGION0_SPEC, 7> {
        <crate::FieldWriter<'_, A_ROI_REGION0_SPEC, 7>>::new(self, 7)
    }
    #[doc = "Bits 14:20 - Configures the number of macroblocks in horizontal direction of the region 0 in Video A."]
    #[inline(always)]
    pub fn x_len(&mut self) -> crate::FieldWriter<'_, A_ROI_REGION0_SPEC, 7> {
        <crate::FieldWriter<'_, A_ROI_REGION0_SPEC, 7>>::new(self, 14)
    }
    #[doc = "Bits 21:27 - Configures the number of macroblocks in vertical direction of the region 0 in Video A."]
    #[inline(always)]
    pub fn y_len(&mut self) -> crate::FieldWriter<'_, A_ROI_REGION0_SPEC, 7> {
        <crate::FieldWriter<'_, A_ROI_REGION0_SPEC, 7>>::new(self, 21)
    }
    #[doc = "Bit 28 - Configures whether or not to open Video A ROI of region 0 .\\\\0:Close ROI\\\\1:Open ROI."]
    #[inline(always)]
    pub fn en(&mut self) -> crate::BitWriter<'_, A_ROI_REGION0_SPEC> {
        <crate::BitWriter<'_, A_ROI_REGION0_SPEC>>::new(self, 28)
    }
}
#[doc = "`A_ROI_REGION0` register"]
pub struct A_ROI_REGION0_SPEC;
unsafe impl crate::RegisterSpec for A_ROI_REGION0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
