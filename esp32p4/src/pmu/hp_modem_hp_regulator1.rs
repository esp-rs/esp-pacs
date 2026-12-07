#[doc = "Register `HP_MODEM_HP_REGULATOR1` writer"]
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
    #[doc = "Bits 8:31 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_drv_b(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_MODEM_HP_REGULATOR1_SPEC, 24, u32> {
        <crate::FieldWriter<'_, HP_MODEM_HP_REGULATOR1_SPEC, 24, u32>>::new(self, 8)
    }
}
#[doc = "`HP_MODEM_HP_REGULATOR1` register"]
pub struct HP_MODEM_HP_REGULATOR1_SPEC;
unsafe impl crate::RegisterSpec for HP_MODEM_HP_REGULATOR1_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
