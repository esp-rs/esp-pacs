#[doc = "Register `L1_CACHE_ACS_CNT_INT_CLR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_CACHE_ACS_CNT_INT_CLR` writer"]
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
    pub fn l1_ibus2_ovf_int_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_ibus3_ovf_int_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 6 - Reserved"]
    #[inline(always)]
    pub fn l1_dbus2_ovf_int_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn l1_dbus3_ovf_int_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The bit is used to clear counters overflow interrupt and counters in L1-ICache0 due to bus0 accesses L1-ICache0."]
    #[inline(always)]
    pub fn l1_ibus0_ovf_int_clr(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to clear counters overflow interrupt and counters in L1-ICache1 due to bus1 accesses L1-ICache1."]
    #[inline(always)]
    pub fn l1_ibus1_ovf_int_clr(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 4 - The bit is used to clear counters overflow interrupt and counters in L1-DCache due to bus0 accesses L1-DCache."]
    #[inline(always)]
    pub fn l1_dbus0_ovf_int_clr(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The bit is used to clear counters overflow interrupt and counters in L1-DCache due to bus1 accesses L1-DCache."]
    #[inline(always)]
    pub fn l1_dbus1_ovf_int_clr(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_INT_CLR_SPEC>>::new(self, 5)
    }
}
#[doc = "`L1_CACHE_ACS_CNT_INT_CLR` register"]
pub struct L1_CACHE_ACS_CNT_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_ACS_CNT_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
