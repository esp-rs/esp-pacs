#[doc = "Register `TOUCH_FILTER2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_FILTER2` writer"]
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
    #[doc = "Bits 15:29 - need_des"]
    #[inline(always)]
    pub fn touch_outen(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 15) & 0x7fff) as u16)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn touch_bypass_noise_thres(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn touch_bypass_neg_noise_thres(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 15:29 - need_des"]
    #[inline(always)]
    pub fn touch_outen(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER2_SPEC, 15, u16> {
        <crate::FieldWriter<'_, TOUCH_FILTER2_SPEC, 15, u16>>::new(self, 15)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn touch_bypass_noise_thres(&mut self) -> crate::BitWriter<'_, TOUCH_FILTER2_SPEC> {
        <crate::BitWriter<'_, TOUCH_FILTER2_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn touch_bypass_neg_noise_thres(&mut self) -> crate::BitWriter<'_, TOUCH_FILTER2_SPEC> {
        <crate::BitWriter<'_, TOUCH_FILTER2_SPEC>>::new(self, 31)
    }
}
#[doc = "`TOUCH_FILTER2` register"]
pub struct TOUCH_FILTER2_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_FILTER2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1fff_8000;
}
