#[doc = "Register `PERI_CLK_CTRL25` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL25` writer"]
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
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group2_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group3_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group4_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:13 - Reserved"]
    #[inline(always)]
    pub fn crypto_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn crypto_aes_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn crypto_ds_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Reserved"]
    #[inline(always)]
    pub fn crypto_ecc_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Reserved"]
    #[inline(always)]
    pub fn crypto_hmac_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn crypto_rsa_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn crypto_sec_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn crypto_sha_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Reserved"]
    #[inline(always)]
    pub fn crypto_ecdsa_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn crypto_km_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:24 - Reserved"]
    #[inline(always)]
    pub fn isp_clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn isp_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group_clk_div_num(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL25_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL25_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group1_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group2_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group3_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group4_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 11)
    }
    #[doc = "Bits 12:13 - Reserved"]
    #[inline(always)]
    pub fn crypto_clk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL25_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL25_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn crypto_aes_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn crypto_ds_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Reserved"]
    #[inline(always)]
    pub fn crypto_ecc_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Reserved"]
    #[inline(always)]
    pub fn crypto_hmac_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn crypto_rsa_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn crypto_sec_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn crypto_sha_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Reserved"]
    #[inline(always)]
    pub fn crypto_ecdsa_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn crypto_km_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:24 - Reserved"]
    #[inline(always)]
    pub fn isp_clk_src_sel(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL25_SPEC, 2> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL25_SPEC, 2>>::new(self, 23)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn isp_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 25)
    }
}
#[doc = "`PERI_CLK_CTRL25` register"]
pub struct PERI_CLK_CTRL25_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL25_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x007f_c000;
}
