#[doc = "Register `INTERNAL_SRAM_USAGE_3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INTERNAL_SRAM_USAGE_3` writer"]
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
    #[doc = "Bits 0:2 - internal_sram_usage_mac_dump_sram"]
    #[inline(always)]
    pub fn internal_sram_usage_mac_dump_sram(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - internal_sram_alloc_mac_dump"]
    #[inline(always)]
    pub fn internal_sram_alloc_mac_dump(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:2 - internal_sram_usage_mac_dump_sram"]
    #[inline(always)]
    pub fn internal_sram_usage_mac_dump_sram(
        &mut self,
    ) -> crate::FieldWriter<'_, INTERNAL_SRAM_USAGE_3_SPEC, 3> {
        <crate::FieldWriter<'_, INTERNAL_SRAM_USAGE_3_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bit 3 - internal_sram_alloc_mac_dump"]
    #[inline(always)]
    pub fn internal_sram_alloc_mac_dump(
        &mut self,
    ) -> crate::BitWriter<'_, INTERNAL_SRAM_USAGE_3_SPEC> {
        <crate::BitWriter<'_, INTERNAL_SRAM_USAGE_3_SPEC>>::new(self, 3)
    }
}
#[doc = "`INTERNAL_SRAM_USAGE_3` register"]
pub struct INTERNAL_SRAM_USAGE_3_SPEC;
unsafe impl crate::RegisterSpec for INTERNAL_SRAM_USAGE_3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
