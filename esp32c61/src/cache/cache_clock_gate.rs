#[doc = "Register `CACHE_CLOCK_GATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_CLOCK_GATE` writer"]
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
    #[doc = "Bit 0 - The bit is used to enable clock gate when access all registers in this module."]
    #[inline(always)]
    pub fn cache_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The bit is used to enable clock gate when access all registers in this module."]
    #[inline(always)]
    pub fn cache_clk_en(&mut self) -> crate::BitWriter<'_, CACHE_CLOCK_GATE_SPEC> {
        <crate::BitWriter<'_, CACHE_CLOCK_GATE_SPEC>>::new(self, 0)
    }
}
#[doc = "`CACHE_CLOCK_GATE` register"]
pub struct CACHE_CLOCK_GATE_SPEC;
unsafe impl crate::RegisterSpec for CACHE_CLOCK_GATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
