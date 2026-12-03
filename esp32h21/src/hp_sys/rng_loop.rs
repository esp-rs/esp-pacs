#[doc = "Register `RNG_LOOP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RNG_LOOP` writer"]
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
    #[doc = "Bit 0 - enable rng digital ring count"]
    #[inline(always)]
    pub fn rng_sample_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 24:31 - This field get rng ring count"]
    #[inline(always)]
    pub fn sample_cnt(&self) -> crate::FieldReader {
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
    #[doc = "Bit 0 - enable rng digital ring count"]
    #[inline(always)]
    pub fn rng_sample_enable(&mut self) -> crate::BitWriter<'_, RNG_LOOP_SPEC> {
        <crate::BitWriter<'_, RNG_LOOP_SPEC>>::new(self, 0)
    }
}
#[doc = "`RNG_LOOP` register"]
pub struct RNG_LOOP_SPEC;
unsafe impl crate::RegisterSpec for RNG_LOOP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
