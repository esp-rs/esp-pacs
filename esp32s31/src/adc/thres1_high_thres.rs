#[doc = "Register `THRES1_HIGH_THRES` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `THRES1_HIGH_THRES` writer"]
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
    #[doc = "Bits 0:16 - need_des"]
    #[inline(always)]
    pub fn thres1_high(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0001_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:16 - need_des"]
    #[inline(always)]
    pub fn thres1_high(&mut self) -> crate::FieldWriter<'_, THRES1_HIGH_THRES_SPEC, 17, u32> {
        <crate::FieldWriter<'_, THRES1_HIGH_THRES_SPEC, 17, u32>>::new(self, 0)
    }
}
#[doc = "`THRES1_HIGH_THRES` register"]
pub struct THRES1_HIGH_THRES_SPEC;
unsafe impl crate::RegisterSpec for THRES1_HIGH_THRES_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xff;
}
