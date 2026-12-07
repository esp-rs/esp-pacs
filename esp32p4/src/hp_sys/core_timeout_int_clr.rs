#[doc = "Register `CORE_TIMEOUT_INT_CLR` writer"]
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
    #[doc = "Bit 0 - Write 1 to clear hp_core0_ahb_timeout int"]
    #[inline(always)]
    pub fn core0_ahb_timeout_int_clr(&mut self) -> crate::BitWriter<'_, CORE_TIMEOUT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_TIMEOUT_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to clear hp_core1_ahb_timeout int"]
    #[inline(always)]
    pub fn core1_ahb_timeout_int_clr(&mut self) -> crate::BitWriter<'_, CORE_TIMEOUT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_TIMEOUT_INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Write 1 to clear hp_core0_ibus_timeout int"]
    #[inline(always)]
    pub fn core0_ibus_timeout_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_TIMEOUT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_TIMEOUT_INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write 1 to clear hp_core1_ibus_timeout int"]
    #[inline(always)]
    pub fn core1_ibus_timeout_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_TIMEOUT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_TIMEOUT_INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Write 1 to clear hp_core0_dbus_timeout int"]
    #[inline(always)]
    pub fn core0_dbus_timeout_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_TIMEOUT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_TIMEOUT_INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Write 1 to clear hp_core1_dbus_timeout int"]
    #[inline(always)]
    pub fn core1_dbus_timeout_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_TIMEOUT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_TIMEOUT_INT_CLR_SPEC>>::new(self, 5)
    }
}
#[doc = "`CORE_TIMEOUT_INT_CLR` register"]
pub struct CORE_TIMEOUT_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for CORE_TIMEOUT_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
