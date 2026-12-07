#[doc = "Register `TRACE_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TRACE_ENA` writer"]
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
    #[doc = "Bit 0 - Configures whether to enable the L1 cache trace for the performance counter and failure tracer.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_cache_trace_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to enable L2-Cache trace for the performance counter and fail tracer"]
    #[inline(always)]
    pub fn l2_cache_trace_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to enable the L1 cache trace for the performance counter and failure tracer.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_cache_trace_ena(&mut self) -> crate::BitWriter<'_, TRACE_ENA_SPEC> {
        <crate::BitWriter<'_, TRACE_ENA_SPEC>>::new(self, 0)
    }
}
#[doc = "`TRACE_ENA` register"]
pub struct TRACE_ENA_SPEC;
unsafe impl crate::RegisterSpec for TRACE_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
