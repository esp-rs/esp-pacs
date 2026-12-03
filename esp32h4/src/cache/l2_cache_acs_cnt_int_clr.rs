#[doc = "Register `L2_CACHE_ACS_CNT_INT_CLR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L2_CACHE_ACS_CNT_INT_CLR` writer"]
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
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn l2_ibus2_ovf_int_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Reserved"]
    #[inline(always)]
    pub fn l2_ibus3_ovf_int_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn l2_dbus2_ovf_int_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn l2_dbus3_ovf_int_clr(&self) -> crate::BitReader {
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
    #[doc = "Bit 8 - The bit is used to clear counters overflow interrupt and counters in L2-Cache due to bus0 accesses L2-Cache."]
    #[inline(always)]
    pub fn l2_ibus0_ovf_int_clr(&mut self) -> crate::BitWriter<'_, L2_CACHE_ACS_CNT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_ACS_CNT_INT_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - The bit is used to clear counters overflow interrupt and counters in L2-Cache due to bus1 accesses L2-Cache."]
    #[inline(always)]
    pub fn l2_ibus1_ovf_int_clr(&mut self) -> crate::BitWriter<'_, L2_CACHE_ACS_CNT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_ACS_CNT_INT_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 12 - The bit is used to clear counters overflow interrupt and counters in L2-Cache due to bus0 accesses L2-Cache."]
    #[inline(always)]
    pub fn l2_dbus0_ovf_int_clr(&mut self) -> crate::BitWriter<'_, L2_CACHE_ACS_CNT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_ACS_CNT_INT_CLR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - The bit is used to clear counters overflow interrupt and counters in L2-Cache due to bus1 accesses L2-Cache."]
    #[inline(always)]
    pub fn l2_dbus1_ovf_int_clr(&mut self) -> crate::BitWriter<'_, L2_CACHE_ACS_CNT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_ACS_CNT_INT_CLR_SPEC>>::new(self, 13)
    }
}
#[doc = "`L2_CACHE_ACS_CNT_INT_CLR` register"]
pub struct L2_CACHE_ACS_CNT_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for L2_CACHE_ACS_CNT_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
