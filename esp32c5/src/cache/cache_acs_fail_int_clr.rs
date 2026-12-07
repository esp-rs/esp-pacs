#[doc = "Register `CACHE_ACS_FAIL_INT_CLR` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn icache2_fail_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_ACS_FAIL_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_ACS_FAIL_INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 4 - The bit is used to clear interrupt of access fail that occurs in DCache due to cpu accesses DCache."]
    #[inline(always)]
    pub fn cache_fail_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_ACS_FAIL_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_ACS_FAIL_INT_CLR_SPEC>>::new(self, 4)
    }
}
#[doc = "`CACHE_ACS_FAIL_INT_CLR` register"]
pub struct CACHE_ACS_FAIL_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for CACHE_ACS_FAIL_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
