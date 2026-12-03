#[doc = "Register `INT_CLR` writer"]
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
    #[doc = "Bit 0 - write 1 to clear lp addrhole int"]
    #[inline(always)]
    pub fn lp_addrhole_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - write 1 to clear idbus addrhole int"]
    #[inline(always)]
    pub fn idbus_addrhole_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Write 1 to clear lp_core_ahb_timeout int"]
    #[inline(always)]
    pub fn lp_core_ahb_timeout_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write 1 to clear lp_core_ibus_timeout int"]
    #[inline(always)]
    pub fn lp_core_ibus_timeout_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Write 1 to clear lp_core_dbus_timeout int"]
    #[inline(always)]
    pub fn lp_core_dbus_timeout_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Write 1 to clear etm tasl ulp int"]
    #[inline(always)]
    pub fn etm_task_ulp_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Write 1 to clear slow_clk_tick int"]
    #[inline(always)]
    pub fn slow_clk_tick_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 6)
    }
}
#[doc = "`INT_CLR` register"]
pub struct INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
