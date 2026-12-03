#[doc = "Register `CACHE_ILG_INT_CLR` writer"]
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
    #[doc = "Bit 0 - The bit is used to clear interrupt by sync configurations fault."]
    #[inline(always)]
    pub fn icache_sync_op_fault(&mut self) -> crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to clear interrupt by preload configurations fault."]
    #[inline(always)]
    pub fn icache_preload_op_fault(&mut self) -> crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The bit is used to clear interrupt by sync configurations fault."]
    #[inline(always)]
    pub fn dcache_sync_op_fault(&mut self) -> crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The bit is used to clear interrupt by preload configurations fault."]
    #[inline(always)]
    pub fn dcache_preload_op_fault(&mut self) -> crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The bit is used to clear interrupt by dcache trying to write flash."]
    #[inline(always)]
    pub fn dcache_write_flash(&mut self) -> crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The bit is used to clear interrupt by mmu entry fault."]
    #[inline(always)]
    pub fn mmu_entry_fault(&mut self) -> crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - The bit is used to clear interrupt by dcache trying to replace a line whose blocks all have been occupied by occupy-mode."]
    #[inline(always)]
    pub fn dcache_occupy_exc(&mut self) -> crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - The bit is used to clear interrupt by ibus counter overflow."]
    #[inline(always)]
    pub fn ibus_cnt_ovf(&mut self) -> crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - The bit is used to clear interrupt by dbus counter overflow."]
    #[inline(always)]
    pub fn dbus_cnt_ovf(&mut self) -> crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, CACHE_ILG_INT_CLR_SPEC>>::new(self, 8)
    }
}
#[doc = "`CACHE_ILG_INT_CLR` register"]
pub struct CACHE_ILG_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for CACHE_ILG_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x01ff;
}
