#[doc = "Register `INTERFACE_CRYPTO_CONTROL%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INTERFACE_CRYPTO_CONTROL%s` writer"]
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
    #[doc = "Bit 9 - Enable Signaling and Payload Protection (SPP) for A-MSDUs"]
    #[inline(always)]
    pub fn spp_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 17 - Disable Protected Management Frames (PMF)"]
    #[inline(always)]
    pub fn pmf_disable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 28 - Does the cipher employ Authenticated Encryption with Associated Data (AEAD)"]
    #[inline(always)]
    pub fn aead_cipher(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 31 - Cipher is SMS4"]
    #[inline(always)]
    pub fn sms4(&self) -> crate::BitReader {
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
    #[doc = "Bit 9 - Enable Signaling and Payload Protection (SPP) for A-MSDUs"]
    #[inline(always)]
    pub fn spp_enable(&mut self) -> crate::BitWriter<'_, INTERFACE_CRYPTO_CONTROL_SPEC> {
        <crate::BitWriter<'_, INTERFACE_CRYPTO_CONTROL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 17 - Disable Protected Management Frames (PMF)"]
    #[inline(always)]
    pub fn pmf_disable(&mut self) -> crate::BitWriter<'_, INTERFACE_CRYPTO_CONTROL_SPEC> {
        <crate::BitWriter<'_, INTERFACE_CRYPTO_CONTROL_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 28 - Does the cipher employ Authenticated Encryption with Associated Data (AEAD)"]
    #[inline(always)]
    pub fn aead_cipher(&mut self) -> crate::BitWriter<'_, INTERFACE_CRYPTO_CONTROL_SPEC> {
        <crate::BitWriter<'_, INTERFACE_CRYPTO_CONTROL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 31 - Cipher is SMS4"]
    #[inline(always)]
    pub fn sms4(&mut self) -> crate::BitWriter<'_, INTERFACE_CRYPTO_CONTROL_SPEC> {
        <crate::BitWriter<'_, INTERFACE_CRYPTO_CONTROL_SPEC>>::new(self, 31)
    }
}
#[doc = "`INTERFACE_CRYPTO_CONTROL%s` register"]
pub struct INTERFACE_CRYPTO_CONTROL_SPEC;
unsafe impl crate::RegisterSpec for INTERFACE_CRYPTO_CONTROL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
