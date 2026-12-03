#[doc = "Register `CACHE_TRACE_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_TRACE_ENA` writer"]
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
    #[doc = "Bit 0 - The bit is used to enable L1-Cache trace for the performance counter and fail tracer"]
    #[inline(always)]
    pub fn cache_trace_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to enable L2-Cache trace for the performance counter and fail tracer"]
    #[inline(always)]
    pub fn cache_l2_cache_trace_ena(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - The bit is used to enable L1-Cache trace for the performance counter and fail tracer"]
    #[inline(always)]
    pub fn cache_trace_ena(&mut self) -> crate::BitWriter<'_, CACHE_TRACE_ENA_SPEC> {
        <crate::BitWriter<'_, CACHE_TRACE_ENA_SPEC>>::new(self, 0)
    }
}
#[doc = "`CACHE_TRACE_ENA` register"]
pub struct CACHE_TRACE_ENA_SPEC;
unsafe impl crate::RegisterSpec for CACHE_TRACE_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
