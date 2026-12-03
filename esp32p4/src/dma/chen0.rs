#[doc = "Register `CHEN0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CHEN0` writer"]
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn ch1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn ch2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn ch3_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn ch4_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn ch1_susp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - NA"]
    #[inline(always)]
    pub fn ch2_susp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - NA"]
    #[inline(always)]
    pub fn ch3_susp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - NA"]
    #[inline(always)]
    pub fn ch4_susp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn ch1_en(&mut self) -> crate::BitWriter<'_, CHEN0_SPEC> {
        <crate::BitWriter<'_, CHEN0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn ch2_en(&mut self) -> crate::BitWriter<'_, CHEN0_SPEC> {
        <crate::BitWriter<'_, CHEN0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn ch3_en(&mut self) -> crate::BitWriter<'_, CHEN0_SPEC> {
        <crate::BitWriter<'_, CHEN0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn ch4_en(&mut self) -> crate::BitWriter<'_, CHEN0_SPEC> {
        <crate::BitWriter<'_, CHEN0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn ch1_en_we(&mut self) -> crate::BitWriter<'_, CHEN0_SPEC> {
        <crate::BitWriter<'_, CHEN0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn ch2_en_we(&mut self) -> crate::BitWriter<'_, CHEN0_SPEC> {
        <crate::BitWriter<'_, CHEN0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn ch3_en_we(&mut self) -> crate::BitWriter<'_, CHEN0_SPEC> {
        <crate::BitWriter<'_, CHEN0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn ch4_en_we(&mut self) -> crate::BitWriter<'_, CHEN0_SPEC> {
        <crate::BitWriter<'_, CHEN0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn ch1_susp(&mut self) -> crate::BitWriter<'_, CHEN0_SPEC> {
        <crate::BitWriter<'_, CHEN0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - NA"]
    #[inline(always)]
    pub fn ch2_susp(&mut self) -> crate::BitWriter<'_, CHEN0_SPEC> {
        <crate::BitWriter<'_, CHEN0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - NA"]
    #[inline(always)]
    pub fn ch3_susp(&mut self) -> crate::BitWriter<'_, CHEN0_SPEC> {
        <crate::BitWriter<'_, CHEN0_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - NA"]
    #[inline(always)]
    pub fn ch4_susp(&mut self) -> crate::BitWriter<'_, CHEN0_SPEC> {
        <crate::BitWriter<'_, CHEN0_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 24 - NA"]
    #[inline(always)]
    pub fn ch1_susp_we(&mut self) -> crate::BitWriter<'_, CHEN0_SPEC> {
        <crate::BitWriter<'_, CHEN0_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - NA"]
    #[inline(always)]
    pub fn ch2_susp_we(&mut self) -> crate::BitWriter<'_, CHEN0_SPEC> {
        <crate::BitWriter<'_, CHEN0_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - NA"]
    #[inline(always)]
    pub fn ch3_susp_we(&mut self) -> crate::BitWriter<'_, CHEN0_SPEC> {
        <crate::BitWriter<'_, CHEN0_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - NA"]
    #[inline(always)]
    pub fn ch4_susp_we(&mut self) -> crate::BitWriter<'_, CHEN0_SPEC> {
        <crate::BitWriter<'_, CHEN0_SPEC>>::new(self, 27)
    }
}
#[doc = "`CHEN0` register"]
pub struct CHEN0_SPEC;
unsafe impl crate::RegisterSpec for CHEN0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
