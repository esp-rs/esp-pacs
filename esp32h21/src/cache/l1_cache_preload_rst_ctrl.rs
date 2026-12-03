#[doc = "Register `L1_CACHE_PRELOAD_RST_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_CACHE_PRELOAD_RST_CTRL` writer"]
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
    #[doc = "Bit 0 - set this bit to reset preload-logic inside L1-ICache0. Recommend that this should only be used to initialize preload-logic when some fatal error of preload-logic occurs."]
    #[inline(always)]
    pub fn l1_icache0_pld_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - set this bit to reset preload-logic inside L1-ICache1. Recommend that this should only be used to initialize preload-logic when some fatal error of preload-logic occurs."]
    #[inline(always)]
    pub fn l1_icache1_pld_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_pld_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_pld_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether to reset the preloading logic inside the L1 cache.\\\\ 0: Not reset\\\\ 1: Reset\\\\ It is recommended that this field should only be used when a fatal error of the preloading logic occurs. \\\\"]
    #[inline(always)]
    pub fn l1_cache_pld_rst(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - set this bit to reset preload-logic inside L1-ICache0. Recommend that this should only be used to initialize preload-logic when some fatal error of preload-logic occurs."]
    #[inline(always)]
    pub fn l1_icache0_pld_rst(&mut self) -> crate::BitWriter<'_, L1_CACHE_PRELOAD_RST_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_PRELOAD_RST_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - set this bit to reset preload-logic inside L1-ICache1. Recommend that this should only be used to initialize preload-logic when some fatal error of preload-logic occurs."]
    #[inline(always)]
    pub fn l1_icache1_pld_rst(&mut self) -> crate::BitWriter<'_, L1_CACHE_PRELOAD_RST_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_PRELOAD_RST_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_pld_rst(&mut self) -> crate::BitWriter<'_, L1_CACHE_PRELOAD_RST_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_PRELOAD_RST_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_pld_rst(&mut self) -> crate::BitWriter<'_, L1_CACHE_PRELOAD_RST_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_PRELOAD_RST_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether to reset the preloading logic inside the L1 cache.\\\\ 0: Not reset\\\\ 1: Reset\\\\ It is recommended that this field should only be used when a fatal error of the preloading logic occurs. \\\\"]
    #[inline(always)]
    pub fn l1_cache_pld_rst(&mut self) -> crate::BitWriter<'_, L1_CACHE_PRELOAD_RST_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_PRELOAD_RST_CTRL_SPEC>>::new(self, 4)
    }
}
#[doc = "`L1_CACHE_PRELOAD_RST_CTRL` register"]
pub struct L1_CACHE_PRELOAD_RST_CTRL_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_PRELOAD_RST_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
