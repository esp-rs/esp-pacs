#[doc = "Register `CK_BG_HIGH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CK_BG_HIGH` writer"]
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
    #[doc = "Bits 0:7 - color key higher threshold of background b channel"]
    #[inline(always)]
    pub fn colorkey_bg_b_high(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - color key higher threshold of background g channel"]
    #[inline(always)]
    pub fn colorkey_bg_g_high(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - color key higher threshold of background r channel"]
    #[inline(always)]
    pub fn colorkey_bg_r_high(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - color key higher threshold of background b channel"]
    #[inline(always)]
    pub fn colorkey_bg_b_high(&mut self) -> crate::FieldWriter<'_, CK_BG_HIGH_SPEC, 8> {
        <crate::FieldWriter<'_, CK_BG_HIGH_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - color key higher threshold of background g channel"]
    #[inline(always)]
    pub fn colorkey_bg_g_high(&mut self) -> crate::FieldWriter<'_, CK_BG_HIGH_SPEC, 8> {
        <crate::FieldWriter<'_, CK_BG_HIGH_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - color key higher threshold of background r channel"]
    #[inline(always)]
    pub fn colorkey_bg_r_high(&mut self) -> crate::FieldWriter<'_, CK_BG_HIGH_SPEC, 8> {
        <crate::FieldWriter<'_, CK_BG_HIGH_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`CK_BG_HIGH` register"]
pub struct CK_BG_HIGH_SPEC;
unsafe impl crate::RegisterSpec for CK_BG_HIGH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
