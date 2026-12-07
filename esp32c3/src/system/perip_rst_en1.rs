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
    #[doc = "Bit 1 - reg_crypto_aes_rst"]
    #[inline(always)]
    pub fn crypto_aes_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_crypto_sha_rst"]
    #[inline(always)]
    pub fn crypto_sha_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_crypto_rsa_rst"]
    #[inline(always)]
    pub fn crypto_rsa_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reg_crypto_ds_rst"]
    #[inline(always)]
    pub fn crypto_ds_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - reg_crypto_hmac_rst"]
    #[inline(always)]
    pub fn crypto_hmac_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - reg_dma_rst"]
    #[inline(always)]
    pub fn dma_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_sdio_host_rst"]
    #[inline(always)]
    pub fn sdio_host_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - reg_lcd_cam_rst"]
    #[inline(always)]
    pub fn lcd_cam_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - reg_uart2_rst"]
    #[inline(always)]
    pub fn uart2_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - reg_tsens_rst"]
    #[inline(always)]
    pub fn tsens_rst(&self) -> crate::BitReader {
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
    #[doc = "Bit 1 - reg_crypto_aes_rst"]
    #[inline(always)]
    pub fn crypto_aes_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - reg_crypto_sha_rst"]
    #[inline(always)]
    pub fn crypto_sha_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - reg_crypto_rsa_rst"]
    #[inline(always)]
    pub fn crypto_rsa_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - reg_crypto_ds_rst"]
    #[inline(always)]
    pub fn crypto_ds_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN1_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - reg_crypto_hmac_rst"]
    #[inline(always)]
    pub fn crypto_hmac_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN1_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - reg_dma_rst"]
    #[inline(always)]
    pub fn dma_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN1_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - reg_sdio_host_rst"]
    #[inline(always)]
    pub fn sdio_host_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN1_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - reg_lcd_cam_rst"]
    #[inline(always)]
    pub fn lcd_cam_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN1_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - reg_uart2_rst"]
    #[inline(always)]
    pub fn uart2_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN1_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - reg_tsens_rst"]
    #[inline(always)]
    pub fn tsens_rst(&mut self) -> crate::BitWriter<'_, PERIP_RST_EN1_SPEC> {
        <crate::BitWriter<'_, PERIP_RST_EN1_SPEC>>::new(self, 10)
    }
}
#[doc = "`PERIP_RST_EN1` register"]
pub struct PERIP_RST_EN1_SPEC;
unsafe impl crate::RegisterSpec for PERIP_RST_EN1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01fe;
}
