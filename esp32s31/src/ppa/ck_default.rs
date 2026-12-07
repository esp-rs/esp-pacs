#[doc = "Register `CK_DEFAULT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CK_DEFAULT` writer"]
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
    #[doc = "Bits 0:7 - default B channle value of color key"]
    #[inline(always)]
    pub fn colorkey_default_b(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - default G channle value of color key"]
    #[inline(always)]
    pub fn colorkey_default_g(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - default R channle value of color key"]
    #[inline(always)]
    pub fn colorkey_default_r(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24 - when pixel in bg ck range but not in fg ck range, 0: the result is bg, 1: the result is fg"]
    #[inline(always)]
    pub fn colorkey_fg_bg_reverse(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - default B channle value of color key"]
    #[inline(always)]
    pub fn colorkey_default_b(&mut self) -> crate::FieldWriter<'_, CK_DEFAULT_SPEC, 8> {
        <crate::FieldWriter<'_, CK_DEFAULT_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - default G channle value of color key"]
    #[inline(always)]
    pub fn colorkey_default_g(&mut self) -> crate::FieldWriter<'_, CK_DEFAULT_SPEC, 8> {
        <crate::FieldWriter<'_, CK_DEFAULT_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - default R channle value of color key"]
    #[inline(always)]
    pub fn colorkey_default_r(&mut self) -> crate::FieldWriter<'_, CK_DEFAULT_SPEC, 8> {
        <crate::FieldWriter<'_, CK_DEFAULT_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bit 24 - when pixel in bg ck range but not in fg ck range, 0: the result is bg, 1: the result is fg"]
    #[inline(always)]
    pub fn colorkey_fg_bg_reverse(&mut self) -> crate::BitWriter<'_, CK_DEFAULT_SPEC> {
        <crate::BitWriter<'_, CK_DEFAULT_SPEC>>::new(self, 24)
    }
}
#[doc = "`CK_DEFAULT` register"]
pub struct CK_DEFAULT_SPEC;
unsafe impl crate::RegisterSpec for CK_DEFAULT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
