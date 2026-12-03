#[doc = "Register `HP_RST_EN2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_RST_EN2` writer"]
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
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn rst_en_intrmtx(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn rst_en_parlio(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn rst_en_parlio_rx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn rst_en_parlio_tx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn rst_en_i2s0_apb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Reserved"]
    #[inline(always)]
    pub fn rst_en_i2s1_apb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Reserved"]
    #[inline(always)]
    pub fn rst_en_i2s2_apb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn rst_en_spi2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn rst_en_spi3(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn rst_en_lcdcam(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn rst_en_adc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Reserved"]
    #[inline(always)]
    pub fn rst_en_bitscrambler(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Reserved"]
    #[inline(always)]
    pub fn rst_en_bitscrambler_rx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Reserved"]
    #[inline(always)]
    pub fn rst_en_bitscrambler_tx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn rst_en_crypto(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn rst_en_sec(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Reserved"]
    #[inline(always)]
    pub fn rst_en_aes(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Reserved"]
    #[inline(always)]
    pub fn rst_en_ds(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn rst_en_sha(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn rst_en_hmac(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn rst_en_ecdsa(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Reserved"]
    #[inline(always)]
    pub fn rst_en_rsa(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn rst_en_ecc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Reserved"]
    #[inline(always)]
    pub fn rst_en_km(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn rst_en_h264(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn rst_en_intrmtx(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn rst_en_parlio(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn rst_en_parlio_rx(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn rst_en_parlio_tx(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn rst_en_i2s0_apb(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Reserved"]
    #[inline(always)]
    pub fn rst_en_i2s1_apb(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Reserved"]
    #[inline(always)]
    pub fn rst_en_i2s2_apb(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn rst_en_spi2(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn rst_en_spi3(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn rst_en_lcdcam(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn rst_en_adc(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Reserved"]
    #[inline(always)]
    pub fn rst_en_bitscrambler(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Reserved"]
    #[inline(always)]
    pub fn rst_en_bitscrambler_rx(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Reserved"]
    #[inline(always)]
    pub fn rst_en_bitscrambler_tx(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn rst_en_crypto(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn rst_en_sec(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Reserved"]
    #[inline(always)]
    pub fn rst_en_aes(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Reserved"]
    #[inline(always)]
    pub fn rst_en_ds(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn rst_en_sha(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn rst_en_hmac(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn rst_en_ecdsa(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Reserved"]
    #[inline(always)]
    pub fn rst_en_rsa(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn rst_en_ecc(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Reserved"]
    #[inline(always)]
    pub fn rst_en_km(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn rst_en_h264(&mut self) -> crate::BitWriter<'_, HP_RST_EN2_SPEC> {
        <crate::BitWriter<'_, HP_RST_EN2_SPEC>>::new(self, 24)
    }
}
#[doc = "`HP_RST_EN2` register"]
pub struct HP_RST_EN2_SPEC;
unsafe impl crate::RegisterSpec for HP_RST_EN2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
