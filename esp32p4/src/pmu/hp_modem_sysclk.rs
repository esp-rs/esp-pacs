#[doc = "Register `HP_MODEM_SYSCLK` writer"]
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
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn hp_modem_dig_sys_clk_no_div(&mut self) -> crate::BitWriter<'_, HP_MODEM_SYSCLK_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_SYSCLK_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn hp_modem_icg_sys_clock_en(&mut self) -> crate::BitWriter<'_, HP_MODEM_SYSCLK_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_SYSCLK_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn hp_modem_sys_clk_slp_sel(&mut self) -> crate::BitWriter<'_, HP_MODEM_SYSCLK_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_SYSCLK_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn hp_modem_icg_slp_sel(&mut self) -> crate::BitWriter<'_, HP_MODEM_SYSCLK_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_SYSCLK_SPEC>>::new(self, 29)
    }
    #[doc = "Bits 30:31 - need_des"]
    #[inline(always)]
    pub fn hp_modem_dig_sys_clk_sel(&mut self) -> crate::FieldWriter<'_, HP_MODEM_SYSCLK_SPEC, 2> {
        <crate::FieldWriter<'_, HP_MODEM_SYSCLK_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`HP_MODEM_SYSCLK` register"]
pub struct HP_MODEM_SYSCLK_SPEC;
unsafe impl crate::RegisterSpec for HP_MODEM_SYSCLK_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
