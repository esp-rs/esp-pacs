#[doc = "Register `DURATION%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DURATION%s` writer"]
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
    #[doc = "Bits 0:15 - Duration, low half"]
    #[inline(always)]
    pub fn duration(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Duplicate of DURATION"]
    #[inline(always)]
    pub fn duration_copy(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Duration, low half"]
    #[inline(always)]
    pub fn duration(&mut self) -> crate::FieldWriter<'_, DURATION_SPEC, 16, u16> {
        <crate::FieldWriter<'_, DURATION_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - Duplicate of DURATION"]
    #[inline(always)]
    pub fn duration_copy(&mut self) -> crate::FieldWriter<'_, DURATION_SPEC, 16, u16> {
        <crate::FieldWriter<'_, DURATION_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`DURATION%s` register"]
pub struct DURATION_SPEC;
unsafe impl crate::RegisterSpec for DURATION_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
