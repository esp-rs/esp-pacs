#[doc = "Register `CACHE_L2_CACHE_ACS_CNT_INT_RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_L2_CACHE_ACS_CNT_INT_RAW` writer"]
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
    #[doc = "Bit 8 - The raw bit of the interrupt of one of counters overflow that occurs in L2-Cache due to bus0 accesses L2-ICache0."]
    #[inline(always)]
    pub fn cache_l2_ibus0_ovf_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - The raw bit of the interrupt of one of counters overflow that occurs in L2-Cache due to bus1 accesses L2-ICache1."]
    #[inline(always)]
    pub fn cache_l2_ibus1_ovf_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - The raw bit of the interrupt of one of counters overflow that occurs in L2-Cache due to bus2 accesses L2-ICache2."]
    #[inline(always)]
    pub fn cache_l2_ibus2_ovf_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - The raw bit of the interrupt of one of counters overflow that occurs in L2-Cache due to bus3 accesses L2-ICache3."]
    #[inline(always)]
    pub fn cache_l2_ibus3_ovf_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - The raw bit of the interrupt of one of counters overflow that occurs in L2-Cache due to bus0 accesses L2-DCache."]
    #[inline(always)]
    pub fn cache_l2_dbus0_ovf_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - The raw bit of the interrupt of one of counters overflow that occurs in L2-Cache due to bus1 accesses L2-DCache."]
    #[inline(always)]
    pub fn cache_l2_dbus1_ovf_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - The raw bit of the interrupt of one of counters overflow that occurs in L2-Cache due to bus2 accesses L2-DCache."]
    #[inline(always)]
    pub fn cache_l2_dbus2_ovf_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - The raw bit of the interrupt of one of counters overflow that occurs in L2-Cache due to bus3 accesses L2-DCache."]
    #[inline(always)]
    pub fn cache_l2_dbus3_ovf_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 8 - The raw bit of the interrupt of one of counters overflow that occurs in L2-Cache due to bus0 accesses L2-ICache0."]
    #[inline(always)]
    pub fn cache_l2_ibus0_ovf_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - The raw bit of the interrupt of one of counters overflow that occurs in L2-Cache due to bus1 accesses L2-ICache1."]
    #[inline(always)]
    pub fn cache_l2_ibus1_ovf_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - The raw bit of the interrupt of one of counters overflow that occurs in L2-Cache due to bus2 accesses L2-ICache2."]
    #[inline(always)]
    pub fn cache_l2_ibus2_ovf_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - The raw bit of the interrupt of one of counters overflow that occurs in L2-Cache due to bus3 accesses L2-ICache3."]
    #[inline(always)]
    pub fn cache_l2_ibus3_ovf_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - The raw bit of the interrupt of one of counters overflow that occurs in L2-Cache due to bus0 accesses L2-DCache."]
    #[inline(always)]
    pub fn cache_l2_dbus0_ovf_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - The raw bit of the interrupt of one of counters overflow that occurs in L2-Cache due to bus1 accesses L2-DCache."]
    #[inline(always)]
    pub fn cache_l2_dbus1_ovf_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - The raw bit of the interrupt of one of counters overflow that occurs in L2-Cache due to bus2 accesses L2-DCache."]
    #[inline(always)]
    pub fn cache_l2_dbus2_ovf_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - The raw bit of the interrupt of one of counters overflow that occurs in L2-Cache due to bus3 accesses L2-DCache."]
    #[inline(always)]
    pub fn cache_l2_dbus3_ovf_int_raw(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC> {
        <crate::BitWriter<'_, CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC>>::new(self, 15)
    }
}
#[doc = "`CACHE_L2_CACHE_ACS_CNT_INT_RAW` register"]
pub struct CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_CACHE_ACS_CNT_INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
