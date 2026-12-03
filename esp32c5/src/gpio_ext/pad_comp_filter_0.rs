#[doc = "Register `PAD_COMP_FILTER_0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PAD_COMP_FILTER_0` writer"]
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
    #[doc = "Bits 0:31 - Configures the period of masking new interrupt source foe analog PAD voltage comparator.\\\\ Measurement unit: IO MUX operating clock cycle\\\\"]
    #[inline(always)]
    pub fn zero_det_filter_cnt_0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - Configures the period of masking new interrupt source foe analog PAD voltage comparator.\\\\ Measurement unit: IO MUX operating clock cycle\\\\"]
    #[inline(always)]
    pub fn zero_det_filter_cnt_0(
        &mut self,
    ) -> crate::FieldWriter<'_, PAD_COMP_FILTER_0_SPEC, 32, u32> {
        <crate::FieldWriter<'_, PAD_COMP_FILTER_0_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`PAD_COMP_FILTER_0` register"]
pub struct PAD_COMP_FILTER_0_SPEC;
unsafe impl crate::RegisterSpec for PAD_COMP_FILTER_0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
