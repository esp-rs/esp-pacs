#[doc = "Register `L1_CACHE_ACS_FAIL_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_CACHE_ACS_FAIL_CTRL` writer"]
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
    #[doc = "Bit 0 - The bit is used to configure l1 icache0 access fail check mode. 0: the access fail is not propagated to the request, 1: the access fail is propagated to the request"]
    #[inline(always)]
    pub fn l1_icache0_acs_fail_check_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to configure l1 icache1 access fail check mode. 0: the access fail is not propagated to the request, 1: the access fail is propagated to the request"]
    #[inline(always)]
    pub fn l1_icache1_acs_fail_check_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The bit is used to configure l1 icache2 access fail check mode. 0: the access fail is not propagated to the request, 1: the access fail is propagated to the request"]
    #[inline(always)]
    pub fn l1_icache2_acs_fail_check_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The bit is used to configure l1 icache3 access fail check mode. 0: the access fail is not propagated to the request, 1: the access fail is propagated to the request"]
    #[inline(always)]
    pub fn l1_icache3_acs_fail_check_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The bit is used to configure l1 dcache access fail check mode. 0: the access fail is not propagated to the request, 1: the access fail is propagated to the request"]
    #[inline(always)]
    pub fn l1_dcache_acs_fail_check_mode(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - The bit is used to configure l1 icache0 access fail check mode. 0: the access fail is not propagated to the request, 1: the access fail is propagated to the request"]
    #[inline(always)]
    pub fn l1_icache0_acs_fail_check_mode(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_ACS_FAIL_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_FAIL_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to configure l1 icache1 access fail check mode. 0: the access fail is not propagated to the request, 1: the access fail is propagated to the request"]
    #[inline(always)]
    pub fn l1_icache1_acs_fail_check_mode(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_ACS_FAIL_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_FAIL_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The bit is used to configure l1 icache2 access fail check mode. 0: the access fail is not propagated to the request, 1: the access fail is propagated to the request"]
    #[inline(always)]
    pub fn l1_icache2_acs_fail_check_mode(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_ACS_FAIL_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_FAIL_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The bit is used to configure l1 icache3 access fail check mode. 0: the access fail is not propagated to the request, 1: the access fail is propagated to the request"]
    #[inline(always)]
    pub fn l1_icache3_acs_fail_check_mode(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_ACS_FAIL_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_FAIL_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The bit is used to configure l1 dcache access fail check mode. 0: the access fail is not propagated to the request, 1: the access fail is propagated to the request"]
    #[inline(always)]
    pub fn l1_dcache_acs_fail_check_mode(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_ACS_FAIL_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_FAIL_CTRL_SPEC>>::new(self, 4)
    }
}
#[doc = "`L1_CACHE_ACS_FAIL_CTRL` register"]
pub struct L1_CACHE_ACS_FAIL_CTRL_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_ACS_FAIL_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
