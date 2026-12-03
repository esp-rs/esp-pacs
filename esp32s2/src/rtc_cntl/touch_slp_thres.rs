#[doc = "Register `TOUCH_SLP_THRES` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_SLP_THRES` writer"]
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
    #[doc = "Bits 0:21 - Set the threshold for touch sleep pad."]
    #[inline(always)]
    pub fn touch_slp_th(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
    #[doc = "Bit 26 - Enable the proximity mode of touch sleep pad."]
    #[inline(always)]
    pub fn touch_slp_approach_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:31 - Select sleep pad."]
    #[inline(always)]
    pub fn touch_slp_pad(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:21 - Set the threshold for touch sleep pad."]
    #[inline(always)]
    pub fn touch_slp_th(&mut self) -> crate::FieldWriter<'_, TOUCH_SLP_THRES_SPEC, 22, u32> {
        <crate::FieldWriter<'_, TOUCH_SLP_THRES_SPEC, 22, u32>>::new(self, 0)
    }
    #[doc = "Bit 26 - Enable the proximity mode of touch sleep pad."]
    #[inline(always)]
    pub fn touch_slp_approach_en(&mut self) -> crate::BitWriter<'_, TOUCH_SLP_THRES_SPEC> {
        <crate::BitWriter<'_, TOUCH_SLP_THRES_SPEC>>::new(self, 26)
    }
    #[doc = "Bits 27:31 - Select sleep pad."]
    #[inline(always)]
    pub fn touch_slp_pad(&mut self) -> crate::FieldWriter<'_, TOUCH_SLP_THRES_SPEC, 5> {
        <crate::FieldWriter<'_, TOUCH_SLP_THRES_SPEC, 5>>::new(self, 27)
    }
}
#[doc = "`TOUCH_SLP_THRES` register"]
pub struct TOUCH_SLP_THRES_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_SLP_THRES_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x7800_0000;
}
