#[doc = "Register `RNG_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RNG_CFG` writer"]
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
    #[doc = "Bit 0 - need des"]
    #[inline(always)]
    pub fn rng_sample_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:8 - need des"]
    #[inline(always)]
    pub fn rng_timer_pscale(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0xff) as u8)
    }
    #[doc = "Bit 9 - need des"]
    #[inline(always)]
    pub fn rng_timer_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:11 - need des"]
    #[inline(always)]
    pub fn rtc_timer_en(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 24:31 - need des"]
    #[inline(always)]
    pub fn rng_sample_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - need des"]
    #[inline(always)]
    pub fn rng_sample_enable(&mut self) -> crate::BitWriter<'_, RNG_CFG_SPEC> {
        <crate::BitWriter<'_, RNG_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:8 - need des"]
    #[inline(always)]
    pub fn rng_timer_pscale(&mut self) -> crate::FieldWriter<'_, RNG_CFG_SPEC, 8> {
        <crate::FieldWriter<'_, RNG_CFG_SPEC, 8>>::new(self, 1)
    }
    #[doc = "Bit 9 - need des"]
    #[inline(always)]
    pub fn rng_timer_en(&mut self) -> crate::BitWriter<'_, RNG_CFG_SPEC> {
        <crate::BitWriter<'_, RNG_CFG_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:11 - need des"]
    #[inline(always)]
    pub fn rtc_timer_en(&mut self) -> crate::FieldWriter<'_, RNG_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, RNG_CFG_SPEC, 2>>::new(self, 10)
    }
}
#[doc = "`RNG_CFG` register"]
pub struct RNG_CFG_SPEC;
unsafe impl crate::RegisterSpec for RNG_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0ffe;
}
