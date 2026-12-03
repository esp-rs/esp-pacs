#[doc = "Register `INTERNAL_SRAM_USAGE_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INTERNAL_SRAM_USAGE_1` writer"]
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
    #[doc = "Bit 0 - internal_sram_usage_cpu_cache"]
    #[inline(always)]
    pub fn internal_sram_usage_cpu_cache(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:3 - internal_sram_usage_cpu_sram"]
    #[inline(always)]
    pub fn internal_sram_usage_cpu_sram(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - internal_sram_usage_cpu_cache"]
    #[inline(always)]
    pub fn internal_sram_usage_cpu_cache(
        &mut self,
    ) -> crate::BitWriter<'_, INTERNAL_SRAM_USAGE_1_SPEC> {
        <crate::BitWriter<'_, INTERNAL_SRAM_USAGE_1_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:3 - internal_sram_usage_cpu_sram"]
    #[inline(always)]
    pub fn internal_sram_usage_cpu_sram(
        &mut self,
    ) -> crate::FieldWriter<'_, INTERNAL_SRAM_USAGE_1_SPEC, 3> {
        <crate::FieldWriter<'_, INTERNAL_SRAM_USAGE_1_SPEC, 3>>::new(self, 1)
    }
}
#[doc = "`INTERNAL_SRAM_USAGE_1` register"]
pub struct INTERNAL_SRAM_USAGE_1_SPEC;
unsafe impl crate::RegisterSpec for INTERNAL_SRAM_USAGE_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0f;
}
