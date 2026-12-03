#[doc = "Register `CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE` writer"]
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
    #[doc = "Bit 0 - Reserved."]
    #[inline(always)]
    pub fn record_disable_db_encrypt(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved."]
    #[inline(always)]
    pub fn record_disable_g0cb_decrypt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Reserved."]
    #[inline(always)]
    pub fn record_disable_db_encrypt(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE_SPEC> {
        <crate::BitWriter<'_, CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Reserved."]
    #[inline(always)]
    pub fn record_disable_g0cb_decrypt(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE_SPEC> {
        <crate::BitWriter<'_, CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE_SPEC>>::new(self, 1)
    }
}
#[doc = "`CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE` register"]
pub struct CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE_SPEC;
unsafe impl crate::RegisterSpec for CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
