#[doc = "Register `DIEPTSIZ` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DIEPTSIZ` writer"]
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
    #[doc = "Bits 0:18"]
    #[inline(always)]
    pub fn xfersize(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0007_ffff)
    }
    #[doc = "Bits 19:28"]
    #[inline(always)]
    pub fn pktcnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 19) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:18"]
    #[inline(always)]
    pub fn xfersize(&mut self) -> crate::FieldWriter<'_, DIEPTSIZ_SPEC, 19, u32, crate::Safe> {
        <crate::FieldWriter<'_, DIEPTSIZ_SPEC, 19, u32, crate::Safe>>::new(self, 0)
    }
    #[doc = "Bits 19:28"]
    #[inline(always)]
    pub fn pktcnt(&mut self) -> crate::FieldWriter<'_, DIEPTSIZ_SPEC, 10, u16, crate::Safe> {
        <crate::FieldWriter<'_, DIEPTSIZ_SPEC, 10, u16, crate::Safe>>::new(self, 19)
    }
}
#[doc = "`DIEPTSIZ` register"]
pub struct DIEPTSIZ_SPEC;
unsafe impl crate::RegisterSpec for DIEPTSIZ_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
