#[doc = "Register `HP_MODEM_HP_SYS_CNTL` writer"]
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
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_power_det_bypass(
        &mut self,
    ) -> crate::BitWriter<'_, HP_MODEM_HP_SYS_CNTL_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_HP_SYS_CNTL_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn hp_modem_uart_wakeup_en(&mut self) -> crate::BitWriter<'_, HP_MODEM_HP_SYS_CNTL_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_HP_SYS_CNTL_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn hp_modem_lp_pad_hold_all(&mut self) -> crate::BitWriter<'_, HP_MODEM_HP_SYS_CNTL_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_HP_SYS_CNTL_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_pad_hold_all(&mut self) -> crate::BitWriter<'_, HP_MODEM_HP_SYS_CNTL_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_HP_SYS_CNTL_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn hp_modem_dig_pad_slp_sel(&mut self) -> crate::BitWriter<'_, HP_MODEM_HP_SYS_CNTL_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_HP_SYS_CNTL_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn hp_modem_dig_pause_wdt(&mut self) -> crate::BitWriter<'_, HP_MODEM_HP_SYS_CNTL_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_HP_SYS_CNTL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn hp_modem_dig_cpu_stall(&mut self) -> crate::BitWriter<'_, HP_MODEM_HP_SYS_CNTL_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_HP_SYS_CNTL_SPEC>>::new(self, 29)
    }
}
#[doc = "`HP_MODEM_HP_SYS_CNTL` register"]
pub struct HP_MODEM_HP_SYS_CNTL_SPEC;
unsafe impl crate::RegisterSpec for HP_MODEM_HP_SYS_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
