#[doc = "Register `CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CFG` writer"]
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
    #[doc = "Bit 0 - reserved"]
    #[inline(always)]
    pub fn sample_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:8 - configure rng timer clk div"]
    #[inline(always)]
    pub fn timer_pscale(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0xff) as u8)
    }
    #[doc = "Bit 9 - enable rng xor async rng timer"]
    #[inline(always)]
    pub fn timer_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:11 - reserved"]
    #[inline(always)]
    pub fn rtc_timer_en(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 24:31 - reserved"]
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
    #[doc = "Bit 0 - reserved"]
    #[inline(always)]
    pub fn sample_enable(&mut self) -> crate::BitWriter<'_, CFG_SPEC> {
        <crate::BitWriter<'_, CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:8 - configure rng timer clk div"]
    #[inline(always)]
    pub fn timer_pscale(&mut self) -> crate::FieldWriter<'_, CFG_SPEC, 8> {
        <crate::FieldWriter<'_, CFG_SPEC, 8>>::new(self, 1)
    }
    #[doc = "Bit 9 - enable rng xor async rng timer"]
    #[inline(always)]
    pub fn timer_en(&mut self) -> crate::BitWriter<'_, CFG_SPEC> {
        <crate::BitWriter<'_, CFG_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:11 - reserved"]
    #[inline(always)]
    pub fn rtc_timer_en(&mut self) -> crate::FieldWriter<'_, CFG_SPEC, 2> {
        <crate::FieldWriter<'_, CFG_SPEC, 2>>::new(self, 10)
    }
}
#[doc = "`CFG` register"]
pub struct CFG_SPEC;
unsafe impl crate::RegisterSpec for CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0ffe;
}
