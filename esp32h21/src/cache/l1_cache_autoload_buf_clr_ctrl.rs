#[doc = "Register `L1_CACHE_AUTOLOAD_BUF_CLR_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_CACHE_AUTOLOAD_BUF_CLR_CTRL` writer"]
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
    #[doc = "Bit 0 - set this bit to clear autoload-buffer inside L1-ICache0. If this bit is active, autoload will not work in L1-ICache0. This bit should not be active when autoload works in L1-ICache0."]
    #[inline(always)]
    pub fn l1_icache0_ald_buf_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - set this bit to clear autoload-buffer inside L1-ICache1. If this bit is active, autoload will not work in L1-ICache1. This bit should not be active when autoload works in L1-ICache1."]
    #[inline(always)]
    pub fn l1_icache1_ald_buf_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_ald_buf_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_ald_buf_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether to clear the autoloading buffer inside the L1 cache. \\\\ 0: Not clear the buffer. Recommended when autoloading of L1 cache is used.\\\\ 1: Clear the buffer. Once set, autoloading of L1 cache will stop working. \\\\"]
    #[inline(always)]
    pub fn l1_cache_ald_buf_clr(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - set this bit to clear autoload-buffer inside L1-ICache0. If this bit is active, autoload will not work in L1-ICache0. This bit should not be active when autoload works in L1-ICache0."]
    #[inline(always)]
    pub fn l1_icache0_ald_buf_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - set this bit to clear autoload-buffer inside L1-ICache1. If this bit is active, autoload will not work in L1-ICache1. This bit should not be active when autoload works in L1-ICache1."]
    #[inline(always)]
    pub fn l1_icache1_ald_buf_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_ald_buf_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_ald_buf_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether to clear the autoloading buffer inside the L1 cache. \\\\ 0: Not clear the buffer. Recommended when autoloading of L1 cache is used.\\\\ 1: Clear the buffer. Once set, autoloading of L1 cache will stop working. \\\\"]
    #[inline(always)]
    pub fn l1_cache_ald_buf_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC>>::new(self, 4)
    }
}
#[doc = "`L1_CACHE_AUTOLOAD_BUF_CLR_CTRL` register"]
pub struct L1_CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_AUTOLOAD_BUF_CLR_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
