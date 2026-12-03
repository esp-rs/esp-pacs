#[doc = "Register `PERI_RST_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_RST_EN` writer"]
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
    #[doc = "Bit 0 - Set the bit to reset AES module. Clear the bit to release AES module."]
    #[inline(always)]
    pub fn crypto_aes_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set the bit to reset SHA module. Clear the bit to release SHA module."]
    #[inline(always)]
    pub fn crypto_sha_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set the bit to reset RSA module. Clear the bit to release RSA module."]
    #[inline(always)]
    pub fn crypto_rsa_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set the bit to reset AES module. Clear the bit to release AES module."]
    #[inline(always)]
    pub fn crypto_aes_rst(&mut self) -> crate::BitWriter<'_, PERI_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERI_RST_EN_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set the bit to reset SHA module. Clear the bit to release SHA module."]
    #[inline(always)]
    pub fn crypto_sha_rst(&mut self) -> crate::BitWriter<'_, PERI_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERI_RST_EN_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set the bit to reset RSA module. Clear the bit to release RSA module."]
    #[inline(always)]
    pub fn crypto_rsa_rst(&mut self) -> crate::BitWriter<'_, PERI_RST_EN_SPEC> {
        <crate::BitWriter<'_, PERI_RST_EN_SPEC>>::new(self, 2)
    }
}
#[doc = "`PERI_RST_EN` register"]
pub struct PERI_RST_EN_SPEC;
unsafe impl crate::RegisterSpec for PERI_RST_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
