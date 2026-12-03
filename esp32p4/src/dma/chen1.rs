#[doc = "Register `CHEN1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CHEN1` writer"]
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
    pub fn ch1_abort(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn ch2_abort(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn ch3_abort(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn ch4_abort(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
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
    pub fn ch1_abort(&mut self) -> crate::BitWriter<'_, CHEN1_SPEC> {
        <crate::BitWriter<'_, CHEN1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn ch2_abort(&mut self) -> crate::BitWriter<'_, CHEN1_SPEC> {
        <crate::BitWriter<'_, CHEN1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn ch3_abort(&mut self) -> crate::BitWriter<'_, CHEN1_SPEC> {
        <crate::BitWriter<'_, CHEN1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn ch4_abort(&mut self) -> crate::BitWriter<'_, CHEN1_SPEC> {
        <crate::BitWriter<'_, CHEN1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn ch1_abort_we(&mut self) -> crate::BitWriter<'_, CHEN1_SPEC> {
        <crate::BitWriter<'_, CHEN1_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn ch2_abort_we(&mut self) -> crate::BitWriter<'_, CHEN1_SPEC> {
        <crate::BitWriter<'_, CHEN1_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn ch3_abort_we(&mut self) -> crate::BitWriter<'_, CHEN1_SPEC> {
        <crate::BitWriter<'_, CHEN1_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn ch4_abort_we(&mut self) -> crate::BitWriter<'_, CHEN1_SPEC> {
        <crate::BitWriter<'_, CHEN1_SPEC>>::new(self, 11)
    }
}
#[doc = "`CHEN1` register"]
pub struct CHEN1_SPEC;
unsafe impl crate::RegisterSpec for CHEN1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
