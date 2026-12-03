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
    #[doc = "Bits 0:3 - Set 1 to someone bit means corresponding internal SRAM level can be accessed by mac dump."]
    #[inline(always)]
    pub fn internal_sram_mac_dump_usage(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Set 1 to someone bit means corresponding internal SRAM level can be accessed by mac dump."]
    #[inline(always)]
    pub fn internal_sram_mac_dump_usage(
        &mut self,
    ) -> crate::FieldWriter<'_, INTERNAL_SRAM_USAGE_3_SPEC, 4> {
        <crate::FieldWriter<'_, INTERNAL_SRAM_USAGE_3_SPEC, 4>>::new(self, 0)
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
