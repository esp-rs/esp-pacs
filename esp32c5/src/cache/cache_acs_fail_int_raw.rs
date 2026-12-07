#[doc = "Register `CACHE_ACS_FAIL_INT_RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_ACS_FAIL_INT_RAW` writer"]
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
    #[doc = "Bit 2 - The raw bit of the interrupt of access fail that occurs in ICache2."]
    #[inline(always)]
    pub fn icache2_fail_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - The raw bit of the interrupt of access fail that occurs in DCache."]
    #[inline(always)]
    pub fn cache_fail_int_raw(&self) -> crate::BitReader {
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
    #[doc = "Bit 2 - The raw bit of the interrupt of access fail that occurs in ICache2."]
    #[inline(always)]
    pub fn icache2_fail_int_raw(&mut self) -> crate::BitWriter<'_, CACHE_ACS_FAIL_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CACHE_ACS_FAIL_INT_RAW_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 4 - The raw bit of the interrupt of access fail that occurs in DCache."]
    #[inline(always)]
    pub fn cache_fail_int_raw(&mut self) -> crate::BitWriter<'_, CACHE_ACS_FAIL_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CACHE_ACS_FAIL_INT_RAW_SPEC>>::new(self, 4)
    }
}
#[doc = "`CACHE_ACS_FAIL_INT_RAW` register"]
pub struct CACHE_ACS_FAIL_INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for CACHE_ACS_FAIL_INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
