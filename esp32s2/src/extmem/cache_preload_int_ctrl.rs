#[doc = "Register `CACHE_PRELOAD_INT_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_PRELOAD_INT_CTRL` writer"]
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
    #[doc = "Bit 0 - The bit is used to indicate the interrupt by icache pre-load done."]
    #[inline(always)]
    pub fn pro_icache_preload_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to enable the interrupt by icache pre-load done."]
    #[inline(always)]
    pub fn pro_icache_preload_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3 - The bit is used to indicate the interrupt by dcache pre-load done."]
    #[inline(always)]
    pub fn pro_dcache_preload_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The bit is used to enable the interrupt by dcache pre-load done."]
    #[inline(always)]
    pub fn pro_dcache_preload_int_ena(&self) -> crate::BitReader {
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
    #[doc = "Bit 1 - The bit is used to enable the interrupt by icache pre-load done."]
    #[inline(always)]
    pub fn pro_icache_preload_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_PRELOAD_INT_CTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_PRELOAD_INT_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The bit is used to clear the interrupt by icache pre-load done."]
    #[inline(always)]
    pub fn pro_icache_preload_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_PRELOAD_INT_CTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_PRELOAD_INT_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 4 - The bit is used to enable the interrupt by dcache pre-load done."]
    #[inline(always)]
    pub fn pro_dcache_preload_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_PRELOAD_INT_CTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_PRELOAD_INT_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The bit is used to clear the interrupt by dcache pre-load done."]
    #[inline(always)]
    pub fn pro_dcache_preload_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_PRELOAD_INT_CTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_PRELOAD_INT_CTRL_SPEC>>::new(self, 5)
    }
}
#[doc = "`CACHE_PRELOAD_INT_CTRL` register"]
pub struct CACHE_PRELOAD_INT_CTRL_SPEC;
unsafe impl crate::RegisterSpec for CACHE_PRELOAD_INT_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
