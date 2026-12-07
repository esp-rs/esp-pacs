#[doc = "Register `PERIP_RST_EN1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERIP_RST_EN1` writer"]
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
    #[doc = "Bit 1 - Set this bit to reset cryptography AES."]
    #[inline(always)]
    pub fn crypto_aes_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to reset cryptography SHA."]
    #[inline(always)]
    pub fn crypto_sha_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to reset cryptography RSA."]
    #[inline(always)]
    pub fn crypto_rsa_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to reset cryptography digital signature."]
    #[inline(always)]
    pub fn crypto_ds_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set this bit to reset cryptography HMAC."]
    #[inline(always)]
    pub fn crypto_hmac_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set this bit to reset cryptography DMA."]
    #[inline(always)]
    pub fn crypto_dma_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - Set this bit to reset cryptography AES."]
    #[inline(always)]
    pub fn crypto_aes_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to reset cryptography SHA."]
    #[inline(always)]
    pub fn crypto_sha_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to reset cryptography RSA."]
    #[inline(always)]
    pub fn crypto_rsa_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to reset cryptography digital signature."]
    #[inline(always)]
    pub fn crypto_ds_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN1_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set this bit to reset cryptography HMAC."]
    #[inline(always)]
    pub fn crypto_hmac_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN1_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to reset cryptography DMA."]
    #[inline(always)]
    pub fn crypto_dma_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN1_SPEC>>::new(self, 6)
    }
}
#[doc = "`PERIP_RST_EN1` register"]
pub struct PERIP_RST_EN1_SPEC;
unsafe impl crate::RegisterSpec for PERIP_RST_EN1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x7e;
}
