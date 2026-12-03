#[doc = "Register `INTERNAL_SRAM_USAGE_4` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INTERNAL_SRAM_USAGE_4` writer"]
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
    #[doc = "Bits 0:6 - Set 1 to someone bit means corresponding internal SRAM level can be accessed by log bus."]
    #[inline(always)]
    pub fn internal_sram_log_usage(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:6 - Set 1 to someone bit means corresponding internal SRAM level can be accessed by log bus."]
    #[inline(always)]
    pub fn internal_sram_log_usage(
        &mut self,
    ) -> crate::FieldWriter<'_, INTERNAL_SRAM_USAGE_4_SPEC, 7> {
        <crate::FieldWriter<'_, INTERNAL_SRAM_USAGE_4_SPEC, 7>>::new(self, 0)
    }
}
#[doc = "`INTERNAL_SRAM_USAGE_4` register"]
pub struct INTERNAL_SRAM_USAGE_4_SPEC;
unsafe impl crate::RegisterSpec for INTERNAL_SRAM_USAGE_4_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
