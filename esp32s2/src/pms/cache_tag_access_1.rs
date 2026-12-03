#[doc = "Register `CACHE_TAG_ACCESS_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_TAG_ACCESS_1` writer"]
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
    #[doc = "Bit 0 - Setting to 1 permits read access to Icache tag memory."]
    #[inline(always)]
    pub fn pro_i_tag_rd_acs(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Setting to 1 permits write access to Icache tag memory."]
    #[inline(always)]
    pub fn pro_i_tag_wr_acs(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Setting to 1 permits read access to Dcache tag memory."]
    #[inline(always)]
    pub fn pro_d_tag_rd_acs(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Setting to 1 permits write access to Dcache tag memory."]
    #[inline(always)]
    pub fn pro_d_tag_wr_acs(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Setting to 1 permits read access to Icache tag memory."]
    #[inline(always)]
    pub fn pro_i_tag_rd_acs(&mut self) -> crate::BitWriter<'_, CACHE_TAG_ACCESS_1_SPEC> {
        <crate::BitWriter<'_, CACHE_TAG_ACCESS_1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Setting to 1 permits write access to Icache tag memory."]
    #[inline(always)]
    pub fn pro_i_tag_wr_acs(&mut self) -> crate::BitWriter<'_, CACHE_TAG_ACCESS_1_SPEC> {
        <crate::BitWriter<'_, CACHE_TAG_ACCESS_1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Setting to 1 permits read access to Dcache tag memory."]
    #[inline(always)]
    pub fn pro_d_tag_rd_acs(&mut self) -> crate::BitWriter<'_, CACHE_TAG_ACCESS_1_SPEC> {
        <crate::BitWriter<'_, CACHE_TAG_ACCESS_1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Setting to 1 permits write access to Dcache tag memory."]
    #[inline(always)]
    pub fn pro_d_tag_wr_acs(&mut self) -> crate::BitWriter<'_, CACHE_TAG_ACCESS_1_SPEC> {
        <crate::BitWriter<'_, CACHE_TAG_ACCESS_1_SPEC>>::new(self, 3)
    }
}
#[doc = "`CACHE_TAG_ACCESS_1` register"]
pub struct CACHE_TAG_ACCESS_1_SPEC;
unsafe impl crate::RegisterSpec for CACHE_TAG_ACCESS_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
