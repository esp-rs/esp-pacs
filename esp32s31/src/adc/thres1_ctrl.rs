#[doc = "Register `THRES1_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `THRES1_CTRL` writer"]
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
    #[doc = "Bits 0:4 - need_des"]
    #[inline(always)]
    pub fn thres1_channel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn thres1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - need_des"]
    #[inline(always)]
    pub fn thres1_channel(&mut self) -> crate::FieldWriter<'_, THRES1_CTRL_SPEC, 5> {
        <crate::FieldWriter<'_, THRES1_CTRL_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn thres1_en(&mut self) -> crate::BitWriter<'_, THRES1_CTRL_SPEC> {
        <crate::BitWriter<'_, THRES1_CTRL_SPEC>>::new(self, 5)
    }
}
#[doc = "`THRES1_CTRL` register"]
pub struct THRES1_CTRL_SPEC;
unsafe impl crate::RegisterSpec for THRES1_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0d;
}
