#[doc = "Register `PERIP_CLK_EN1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERIP_CLK_EN1` writer"]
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
    #[doc = "Bit 1 - Set 1 to enable ECC clock"]
    #[inline(always)]
    pub fn crypto_ecc_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set 1 to enable SHA clock"]
    #[inline(always)]
    pub fn crypto_sha_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 6 - Set 1 to enable DMA clock"]
    #[inline(always)]
    pub fn dma_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 10 - Set 1 to enable TSENS clock"]
    #[inline(always)]
    pub fn tsens_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - Set 1 to enable ECC clock"]
    #[inline(always)]
    pub fn crypto_ecc_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set 1 to enable SHA clock"]
    #[inline(always)]
    pub fn crypto_sha_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 6 - Set 1 to enable DMA clock"]
    #[inline(always)]
    pub fn dma_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN1_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 10 - Set 1 to enable TSENS clock"]
    #[inline(always)]
    pub fn tsens_clk_en(&mut self) -> crate::BitWriter<'_, PERIP_CLK_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_CLK_EN1_SPEC>>::new(self, 10)
    }
}
#[doc = "`PERIP_CLK_EN1` register"]
pub struct PERIP_CLK_EN1_SPEC;
unsafe impl crate::RegisterSpec for PERIP_CLK_EN1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
