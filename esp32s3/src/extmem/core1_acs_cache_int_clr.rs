#[doc = "Register `CORE1_ACS_CACHE_INT_CLR` writer"]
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
    pub fn core1_ibus_acs_msk_ic_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CORE1_ACS_CACHE_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CORE1_ACS_CACHE_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to clear interrupt by ibus trying to write icache"]
    #[inline(always)]
    pub fn core1_ibus_wr_ic_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CORE1_ACS_CACHE_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CORE1_ACS_CACHE_INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The bit is used to clear interrupt by authentication fail."]
    #[inline(always)]
    pub fn core1_ibus_reject_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CORE1_ACS_CACHE_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CORE1_ACS_CACHE_INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The bit is used to clear interrupt by cpu access dcache while the corresponding dbus is disabled or dcache is disabled which include speculative access."]
    #[inline(always)]
    pub fn core1_dbus_acs_msk_dc_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CORE1_ACS_CACHE_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CORE1_ACS_CACHE_INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The bit is used to clear interrupt by authentication fail."]
    #[inline(always)]
    pub fn core1_dbus_reject_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CORE1_ACS_CACHE_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CORE1_ACS_CACHE_INT_CLR_SPEC>>::new(self, 4)
    }
}
#[doc = "`CORE1_ACS_CACHE_INT_CLR` register"]
pub struct CORE1_ACS_CACHE_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for CORE1_ACS_CACHE_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
