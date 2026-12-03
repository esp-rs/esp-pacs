#[doc = "Register `CACHE_ACS_CNT_INT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_ACS_CNT_INT_ENA` writer"]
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
    pub fn ibus2_ovf_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn ibus3_ovf_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The bit is used to enable interrupt of one of counters overflow that occurs in DCache due to bus0 accesses DCache."]
    #[inline(always)]
    pub fn bus0_ovf_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The bit is used to enable interrupt of one of counters overflow that occurs in DCache due to bus1 accesses DCache."]
    #[inline(always)]
    pub fn bus1_ovf_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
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
    pub fn ibus2_ovf_int_ena(&mut self) -> crate::BitWriter<'_, CACHE_ACS_CNT_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CACHE_ACS_CNT_INT_ENA_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn ibus3_ovf_int_ena(&mut self) -> crate::BitWriter<'_, CACHE_ACS_CNT_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CACHE_ACS_CNT_INT_ENA_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The bit is used to enable interrupt of one of counters overflow that occurs in DCache due to bus0 accesses DCache."]
    #[inline(always)]
    pub fn bus0_ovf_int_ena(&mut self) -> crate::BitWriter<'_, CACHE_ACS_CNT_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CACHE_ACS_CNT_INT_ENA_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The bit is used to enable interrupt of one of counters overflow that occurs in DCache due to bus1 accesses DCache."]
    #[inline(always)]
    pub fn bus1_ovf_int_ena(&mut self) -> crate::BitWriter<'_, CACHE_ACS_CNT_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CACHE_ACS_CNT_INT_ENA_SPEC>>::new(self, 5)
    }
}
#[doc = "`CACHE_ACS_CNT_INT_ENA` register"]
pub struct CACHE_ACS_CNT_INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for CACHE_ACS_CNT_INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
