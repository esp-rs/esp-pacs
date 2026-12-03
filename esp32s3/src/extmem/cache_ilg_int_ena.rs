#[doc = "Register `CACHE_ILG_INT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_ILG_INT_ENA` writer"]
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
    #[doc = "Bit 0 - The bit is used to enable interrupt by sync configurations fault."]
    #[inline(always)]
    pub fn icache_sync_op_fault(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to enable interrupt by preload configurations fault."]
    #[inline(always)]
    pub fn icache_preload_op_fault(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The bit is used to enable interrupt by sync configurations fault."]
    #[inline(always)]
    pub fn dcache_sync_op_fault(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The bit is used to enable interrupt by preload configurations fault."]
    #[inline(always)]
    pub fn dcache_preload_op_fault(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The bit is used to enable interrupt by dcache trying to write flash."]
    #[inline(always)]
    pub fn dcache_write_flash(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The bit is used to enable interrupt by mmu entry fault."]
    #[inline(always)]
    pub fn mmu_entry_fault(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The bit is used to enable interrupt by dcache trying to replace a line whose blocks all have been occupied by occupy-mode."]
    #[inline(always)]
    pub fn dcache_occupy_exc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - The bit is used to enable interrupt by ibus counter overflow."]
    #[inline(always)]
    pub fn ibus_cnt_ovf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - The bit is used to enable interrupt by dbus counter overflow."]
    #[inline(always)]
    pub fn dbus_cnt_ovf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The bit is used to enable interrupt by sync configurations fault."]
    #[inline(always)]
    pub fn icache_sync_op_fault(&mut self) -> crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to enable interrupt by preload configurations fault."]
    #[inline(always)]
    pub fn icache_preload_op_fault(&mut self) -> crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The bit is used to enable interrupt by sync configurations fault."]
    #[inline(always)]
    pub fn dcache_sync_op_fault(&mut self) -> crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The bit is used to enable interrupt by preload configurations fault."]
    #[inline(always)]
    pub fn dcache_preload_op_fault(&mut self) -> crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The bit is used to enable interrupt by dcache trying to write flash."]
    #[inline(always)]
    pub fn dcache_write_flash(&mut self) -> crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The bit is used to enable interrupt by mmu entry fault."]
    #[inline(always)]
    pub fn mmu_entry_fault(&mut self) -> crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - The bit is used to enable interrupt by dcache trying to replace a line whose blocks all have been occupied by occupy-mode."]
    #[inline(always)]
    pub fn dcache_occupy_exc(&mut self) -> crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - The bit is used to enable interrupt by ibus counter overflow."]
    #[inline(always)]
    pub fn ibus_cnt_ovf(&mut self) -> crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - The bit is used to enable interrupt by dbus counter overflow."]
    #[inline(always)]
    pub fn dbus_cnt_ovf(&mut self) -> crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CACHE_ILG_INT_ENA_SPEC>>::new(self, 8)
    }
}
#[doc = "`CACHE_ILG_INT_ENA` register"]
pub struct CACHE_ILG_INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for CACHE_ILG_INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
