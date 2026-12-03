#[doc = "Register `CACHE_SOURCE_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_SOURCE_1` writer"]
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
    #[doc = "Bit 0 - xx"]
    #[inline(always)]
    pub fn pro_cache_i_source_pro_iram1(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - xx"]
    #[inline(always)]
    pub fn pro_cache_i_source_pro_irom0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - xx"]
    #[inline(always)]
    pub fn pro_cache_i_source_pro_drom0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - xx"]
    #[inline(always)]
    pub fn pro_cache_d_source_pro_dram0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - xx"]
    #[inline(always)]
    pub fn pro_cache_d_source_pro_dport(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - xx"]
    #[inline(always)]
    pub fn pro_cache_d_source_pro_drom0(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - xx"]
    #[inline(always)]
    pub fn pro_cache_i_source_pro_iram1(&mut self) -> crate::BitWriter<'_, CACHE_SOURCE_1_SPEC> {
        <crate::BitWriter<'_, CACHE_SOURCE_1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - xx"]
    #[inline(always)]
    pub fn pro_cache_i_source_pro_irom0(&mut self) -> crate::BitWriter<'_, CACHE_SOURCE_1_SPEC> {
        <crate::BitWriter<'_, CACHE_SOURCE_1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - xx"]
    #[inline(always)]
    pub fn pro_cache_i_source_pro_drom0(&mut self) -> crate::BitWriter<'_, CACHE_SOURCE_1_SPEC> {
        <crate::BitWriter<'_, CACHE_SOURCE_1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - xx"]
    #[inline(always)]
    pub fn pro_cache_d_source_pro_dram0(&mut self) -> crate::BitWriter<'_, CACHE_SOURCE_1_SPEC> {
        <crate::BitWriter<'_, CACHE_SOURCE_1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - xx"]
    #[inline(always)]
    pub fn pro_cache_d_source_pro_dport(&mut self) -> crate::BitWriter<'_, CACHE_SOURCE_1_SPEC> {
        <crate::BitWriter<'_, CACHE_SOURCE_1_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - xx"]
    #[inline(always)]
    pub fn pro_cache_d_source_pro_drom0(&mut self) -> crate::BitWriter<'_, CACHE_SOURCE_1_SPEC> {
        <crate::BitWriter<'_, CACHE_SOURCE_1_SPEC>>::new(self, 5)
    }
}
#[doc = "`CACHE_SOURCE_1` register"]
pub struct CACHE_SOURCE_1_SPEC;
unsafe impl crate::RegisterSpec for CACHE_SOURCE_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
