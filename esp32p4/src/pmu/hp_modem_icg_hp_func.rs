#[doc = "Register `HP_MODEM_ICG_HP_FUNC` writer"]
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
    #[doc = "Bits 0:31 - need_des"]
    #[inline(always)]
    pub fn hp_modem_dig_icg_func_en(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_MODEM_ICG_HP_FUNC_SPEC, 32, u32> {
        <crate::FieldWriter<'_, HP_MODEM_ICG_HP_FUNC_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`HP_MODEM_ICG_HP_FUNC` register"]
pub struct HP_MODEM_ICG_HP_FUNC_SPEC;
unsafe impl crate::RegisterSpec for HP_MODEM_ICG_HP_FUNC_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
