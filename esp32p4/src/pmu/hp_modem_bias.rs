#[doc = "Register `HP_MODEM_BIAS` writer"]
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
    #[doc = "Bits 18:22 - need_des"]
    #[inline(always)]
    pub fn hp_modem_dcm_vset(&mut self) -> crate::FieldWriter<'_, HP_MODEM_BIAS_SPEC, 5> {
        <crate::FieldWriter<'_, HP_MODEM_BIAS_SPEC, 5>>::new(self, 18)
    }
    #[doc = "Bits 23:24 - need_des"]
    #[inline(always)]
    pub fn hp_modem_dcm_mode(&mut self) -> crate::FieldWriter<'_, HP_MODEM_BIAS_SPEC, 2> {
        <crate::FieldWriter<'_, HP_MODEM_BIAS_SPEC, 2>>::new(self, 23)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn hp_modem_xpd_bias(&mut self) -> crate::BitWriter<'_, HP_MODEM_BIAS_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_BIAS_SPEC>>::new(self, 25)
    }
    #[doc = "Bits 26:29 - need_des"]
    #[inline(always)]
    pub fn hp_modem_dbg_atten(&mut self) -> crate::FieldWriter<'_, HP_MODEM_BIAS_SPEC, 4> {
        <crate::FieldWriter<'_, HP_MODEM_BIAS_SPEC, 4>>::new(self, 26)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn hp_modem_pd_cur(&mut self) -> crate::BitWriter<'_, HP_MODEM_BIAS_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_BIAS_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn sleep(&mut self) -> crate::BitWriter<'_, HP_MODEM_BIAS_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_BIAS_SPEC>>::new(self, 31)
    }
}
#[doc = "`HP_MODEM_BIAS` register"]
pub struct HP_MODEM_BIAS_SPEC;
unsafe impl crate::RegisterSpec for HP_MODEM_BIAS_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
