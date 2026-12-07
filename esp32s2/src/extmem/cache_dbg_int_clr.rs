#[doc = "Register `CACHE_DBG_INT_CLR` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The bit is used to clear interrupt by cpu access icache while the corresponding ibus is disabled or icache is disabled which include speculative access."]
    #[inline(always)]
    pub fn ibus_acs_msk_ic_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to clear interrupt by ibus counter overflow."]
    #[inline(always)]
    pub fn ibus_cnt_ovf_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The bit is used to clear interrupt by manual sync configurations fault."]
    #[inline(always)]
    pub fn ic_sync_size_fault_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The bit is used to clear interrupt by manual pre-load configurations fault."]
    #[inline(always)]
    pub fn ic_preload_size_fault_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The bit is used to clear interrupt by authentication fail."]
    #[inline(always)]
    pub fn icache_reject_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The bit is used to clear interrupt by illegal writing lock registers of icache while icache is busy to issue lock,sync or pre-load operations."]
    #[inline(always)]
    pub fn icache_set_ilg_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - The bit is used to clear interrupt by cpu access dcache while the corresponding dbus is disabled or dcache is disabled which include speculative access."]
    #[inline(always)]
    pub fn dbus_acs_msk_dc_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - The bit is used to clear interrupt by dbus counter overflow."]
    #[inline(always)]
    pub fn dbus_cnt_ovf_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - The bit is used to clear interrupt by manual sync configurations fault."]
    #[inline(always)]
    pub fn dc_sync_size_fault_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - The bit is used to clear interrupt by manual pre-load configurations fault."]
    #[inline(always)]
    pub fn dc_preload_size_fault_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - The bit is used to clear interrupt by dcache trying to write flash."]
    #[inline(always)]
    pub fn dcache_write_flash_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - The bit is used to clear interrupt by authentication fail."]
    #[inline(always)]
    pub fn dcache_reject_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - The bit is used to clear interrupt by illegal writing lock registers of dcache while dcache is busy to issue lock,sync or pre-load operations."]
    #[inline(always)]
    pub fn dcache_set_ilg_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - The bit is used to clear interrupt by mmu entry fault."]
    #[inline(always)]
    pub fn mmu_entry_fault_int_clr(&mut self) -> crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CACHE_DBG_INT_CLR_SPEC>>::new(self, 13)
    }
}
#[doc = "`CACHE_DBG_INT_CLR` register"]
pub struct CACHE_DBG_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for CACHE_DBG_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
