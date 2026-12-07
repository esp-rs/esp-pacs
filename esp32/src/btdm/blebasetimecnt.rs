#[doc = "Register `BLEBASETIMECNT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLEBASETIMECNT` writer"]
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
    #[doc = "Bits 0:26 - Base time counter value"]
    #[inline(always)]
    pub fn basetimecnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x07ff_ffff)
    }
    #[doc = "Bit 31 - Sample the base time counter"]
    #[inline(always)]
    pub fn samp(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:26 - Base time counter value"]
    #[inline(always)]
    pub fn basetimecnt(&mut self) -> crate::FieldWriter<'_, BLEBASETIMECNT_SPEC, 27, u32> {
        <crate::FieldWriter<'_, BLEBASETIMECNT_SPEC, 27, u32>>::new(self, 0)
    }
    #[doc = "Bit 31 - Sample the base time counter"]
    #[inline(always)]
    pub fn samp(&mut self) -> crate::BitWriter<'_, BLEBASETIMECNT_SPEC> {
        <crate::BitWriter<'_, BLEBASETIMECNT_SPEC>>::new(self, 31)
    }
}
#[doc = "`BLEBASETIMECNT` register"]
pub struct BLEBASETIMECNT_SPEC;
unsafe impl crate::RegisterSpec for BLEBASETIMECNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
