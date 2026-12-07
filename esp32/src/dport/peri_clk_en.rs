#[doc = "Register `PERI_CLK_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_EN` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn crypto_aes_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn crypto_sha_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn crypto_rsa_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn crypto_aes_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_EN_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_EN_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn crypto_sha_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_EN_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_EN_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn crypto_rsa_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_EN_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_EN_SPEC>>::new(self, 2)
    }
}
#[doc = "`PERI_CLK_EN` register"]
pub struct PERI_CLK_EN_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
