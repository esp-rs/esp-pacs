#[doc = "Register `CRYPTO_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CRYPTO_CTRL` writer"]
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn reg_enable_spi_manual_encrypt(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn reg_enable_download_db_encrypt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn reg_enable_download_g0cb_decrypt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn reg_enable_download_manual_encrypt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn reg_enable_spi_manual_encrypt(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn reg_enable_download_db_encrypt(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn reg_enable_download_g0cb_decrypt(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn reg_enable_download_manual_encrypt(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL_SPEC>>::new(self, 3)
    }
}
#[doc = "`CRYPTO_CTRL` register"]
pub struct CRYPTO_CTRL_SPEC;
unsafe impl crate::RegisterSpec for CRYPTO_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
