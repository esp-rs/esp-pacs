#[doc = "Register `HFIR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HFIR` writer"]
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
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn frint(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn hfirrldctrl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn frint(&mut self) -> crate::FieldWriter<'_, HFIR_SPEC, 16, u16> {
        <crate::FieldWriter<'_, HFIR_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn hfirrldctrl(&mut self) -> crate::BitWriter<'_, HFIR_SPEC> {
        <crate::BitWriter<'_, HFIR_SPEC>>::new(self, 16)
    }
}
#[doc = "`HFIR` register"]
pub struct HFIR_SPEC;
unsafe impl crate::RegisterSpec for HFIR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x17d7;
}
