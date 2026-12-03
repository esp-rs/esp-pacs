#[doc = "Register `HP_MODEM_ICG_MODEM` writer"]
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
    #[doc = "Bits 30:31 - need_des"]
    #[inline(always)]
    pub fn hp_modem_dig_icg_modem_code(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_MODEM_ICG_MODEM_SPEC, 2> {
        <crate::FieldWriter<'_, HP_MODEM_ICG_MODEM_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`HP_MODEM_ICG_MODEM` register"]
pub struct HP_MODEM_ICG_MODEM_SPEC;
unsafe impl crate::RegisterSpec for HP_MODEM_ICG_MODEM_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
