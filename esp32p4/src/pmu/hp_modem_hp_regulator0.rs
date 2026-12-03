#[doc = "Register `HP_MODEM_HP_REGULATOR0` writer"]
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
    #[doc = "Bit 16 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_slp_mem_xpd(
        &mut self,
    ) -> crate::BitWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_slp_logic_xpd(
        &mut self,
    ) -> crate::BitWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_xpd(
        &mut self,
    ) -> crate::BitWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC>>::new(self, 18)
    }
    #[doc = "Bits 19:22 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_slp_mem_dbias(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC, 4> {
        <crate::FieldWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC, 4>>::new(self, 19)
    }
    #[doc = "Bits 23:26 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_slp_logic_dbias(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC, 4> {
        <crate::FieldWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC, 4>>::new(self, 23)
    }
    #[doc = "Bits 27:31 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_dbias(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC, 5> {
        <crate::FieldWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC, 5>>::new(self, 27)
    }
}
#[doc = "`HP_MODEM_HP_REGULATOR0` register"]
pub struct HP_MODEM_HP_REGULATOR0_SPEC;
unsafe impl crate::RegisterSpec for HP_MODEM_HP_REGULATOR0_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
