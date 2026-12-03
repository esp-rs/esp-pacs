#[doc = "Register `LPCPU_REJECT_SRC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LPCPU_REJECT_SRC` writer"]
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
    #[doc = "Bits 0:30 - reject source enable signal for lpcpu"]
    #[inline(always)]
    pub fn lpcpu_reject_source_en(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x7fff_ffff)
    }
    #[doc = "Bit 31 - 1: sleep request can be rejected 0: sleep request cannot be rejected"]
    #[inline(always)]
    pub fn lpcpu_sleep_reject_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:30 - reject source enable signal for lpcpu"]
    #[inline(always)]
    pub fn lpcpu_reject_source_en(
        &mut self,
    ) -> crate::FieldWriter<'_, LPCPU_REJECT_SRC_SPEC, 31, u32> {
        <crate::FieldWriter<'_, LPCPU_REJECT_SRC_SPEC, 31, u32>>::new(self, 0)
    }
    #[doc = "Bit 31 - 1: sleep request can be rejected 0: sleep request cannot be rejected"]
    #[inline(always)]
    pub fn lpcpu_sleep_reject_en(&mut self) -> crate::BitWriter<'_, LPCPU_REJECT_SRC_SPEC> {
        <crate::BitWriter<'_, LPCPU_REJECT_SRC_SPEC>>::new(self, 31)
    }
}
#[doc = "`LPCPU_REJECT_SRC` register"]
pub struct LPCPU_REJECT_SRC_SPEC;
unsafe impl crate::RegisterSpec for LPCPU_REJECT_SRC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
