#[doc = "Register `HP_MODEM_HP_CK_POWER` writer"]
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
    #[doc = "Bit 21 - need_des"]
    #[inline(always)]
    pub fn hp_modem_i2c_iso_en(&mut self) -> crate::BitWriter<'_, HP_MODEM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_HP_CK_POWER_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn hp_modem_i2c_retention(&mut self) -> crate::BitWriter<'_, HP_MODEM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_HP_CK_POWER_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:26 - need_des"]
    #[inline(always)]
    pub fn hp_modem_xpd_pll_i2c(&mut self) -> crate::FieldWriter<'_, HP_MODEM_HP_CK_POWER_SPEC, 4> {
        <crate::FieldWriter<'_, HP_MODEM_HP_CK_POWER_SPEC, 4>>::new(self, 23)
    }
    #[doc = "Bits 27:30 - need_des"]
    #[inline(always)]
    pub fn hp_modem_xpd_pll(&mut self) -> crate::FieldWriter<'_, HP_MODEM_HP_CK_POWER_SPEC, 4> {
        <crate::FieldWriter<'_, HP_MODEM_HP_CK_POWER_SPEC, 4>>::new(self, 27)
    }
}
#[doc = "`HP_MODEM_HP_CK_POWER` register"]
pub struct HP_MODEM_HP_CK_POWER_SPEC;
unsafe impl crate::RegisterSpec for HP_MODEM_HP_CK_POWER_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
