#[doc = "Register `HP_FORCE_NORST1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_FORCE_NORST1` writer"]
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
    pub fn force_norst_i3cslv(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn force_norst_i2c1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn force_norst_i2c0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn force_norst_rmt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn force_norst_pwm0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Reserved"]
    #[inline(always)]
    pub fn force_norst_pwm1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Reserved"]
    #[inline(always)]
    pub fn force_norst_can0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn force_norst_can1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn force_norst_can2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn force_norst_ledc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn force_norst_pcnt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Reserved"]
    #[inline(always)]
    pub fn force_norst_etm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Reserved"]
    #[inline(always)]
    pub fn force_norst_intrmtx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Reserved"]
    #[inline(always)]
    pub fn force_norst_parlio(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn force_norst_parlio_rx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn force_norst_parlio_tx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Reserved"]
    #[inline(always)]
    pub fn force_norst_i2s0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Reserved"]
    #[inline(always)]
    pub fn force_norst_i2s1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn force_norst_i2s2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn force_norst_spi2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn force_norst_spi3(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Reserved"]
    #[inline(always)]
    pub fn force_norst_lcdcam(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn force_norst_adc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Reserved"]
    #[inline(always)]
    pub fn force_norst_bitscrambler(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn force_norst_bitscrambler_rx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn force_norst_bitscrambler_tx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn force_norst_h264(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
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
    pub fn force_norst_i3cslv(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn force_norst_i2c1(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn force_norst_i2c0(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn force_norst_rmt(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn force_norst_pwm0(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Reserved"]
    #[inline(always)]
    pub fn force_norst_pwm1(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Reserved"]
    #[inline(always)]
    pub fn force_norst_can0(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn force_norst_can1(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn force_norst_can2(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn force_norst_ledc(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn force_norst_pcnt(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Reserved"]
    #[inline(always)]
    pub fn force_norst_etm(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Reserved"]
    #[inline(always)]
    pub fn force_norst_intrmtx(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Reserved"]
    #[inline(always)]
    pub fn force_norst_parlio(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn force_norst_parlio_rx(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn force_norst_parlio_tx(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Reserved"]
    #[inline(always)]
    pub fn force_norst_i2s0(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Reserved"]
    #[inline(always)]
    pub fn force_norst_i2s1(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn force_norst_i2s2(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn force_norst_spi2(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn force_norst_spi3(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Reserved"]
    #[inline(always)]
    pub fn force_norst_lcdcam(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn force_norst_adc(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Reserved"]
    #[inline(always)]
    pub fn force_norst_bitscrambler(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn force_norst_bitscrambler_rx(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn force_norst_bitscrambler_tx(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn force_norst_h264(&mut self) -> crate::BitWriter<'_, HP_FORCE_NORST1_SPEC> {
        <crate::BitWriter<'_, HP_FORCE_NORST1_SPEC>>::new(self, 26)
    }
}
#[doc = "`HP_FORCE_NORST1` register"]
pub struct HP_FORCE_NORST1_SPEC;
unsafe impl crate::RegisterSpec for HP_FORCE_NORST1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
