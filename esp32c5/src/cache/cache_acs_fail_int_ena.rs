#[doc = "Register `CACHE_ACS_FAIL_INT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_ACS_FAIL_INT_ENA` writer"]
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
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn icache2_fail_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - The bit is used to enable interrupt of access fail that occurs in DCache due to cpu accesses DCache."]
    #[inline(always)]
    pub fn cache_fail_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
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
    pub fn icache2_fail_int_ena(&mut self) -> crate::BitWriter<'_, CACHE_ACS_FAIL_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CACHE_ACS_FAIL_INT_ENA_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 4 - The bit is used to enable interrupt of access fail that occurs in DCache due to cpu accesses DCache."]
    #[inline(always)]
    pub fn cache_fail_int_ena(&mut self) -> crate::BitWriter<'_, CACHE_ACS_FAIL_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CACHE_ACS_FAIL_INT_ENA_SPEC>>::new(self, 4)
    }
}
#[doc = "`CACHE_ACS_FAIL_INT_ENA` register"]
pub struct CACHE_ACS_FAIL_INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for CACHE_ACS_FAIL_INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
