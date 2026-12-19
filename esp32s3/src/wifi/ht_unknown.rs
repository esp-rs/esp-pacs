#[doc = "Register `HT_UNKNOWN%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HT_UNKNOWN%s` writer"]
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
    #[doc = "Bits 0:15 - Length"]
    #[inline(always)]
    pub fn length(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 28:30 - Rate index low 3 bits"]
    #[inline(always)]
    pub fn mcs(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Length"]
    #[inline(always)]
    pub fn length(&mut self) -> crate::FieldWriter<'_, HT_UNKNOWN_SPEC, 16, u16> {
        <crate::FieldWriter<'_, HT_UNKNOWN_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 28:30 - Rate index low 3 bits"]
    #[inline(always)]
    pub fn mcs(&mut self) -> crate::FieldWriter<'_, HT_UNKNOWN_SPEC, 3> {
        <crate::FieldWriter<'_, HT_UNKNOWN_SPEC, 3>>::new(self, 28)
    }
}
#[doc = "`HT_UNKNOWN%s` register"]
pub struct HT_UNKNOWN_SPEC;
unsafe impl crate::RegisterSpec for HT_UNKNOWN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
