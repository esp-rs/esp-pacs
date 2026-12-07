#[doc = "Register `HP_MODEM_XTAL` writer"]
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
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn hp_modem_xpd_xtal(&mut self) -> crate::BitWriter<'_, HP_MODEM_XTAL_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_XTAL_SPEC>>::new(self, 31)
    }
}
#[doc = "`HP_MODEM_XTAL` register"]
pub struct HP_MODEM_XTAL_SPEC;
unsafe impl crate::RegisterSpec for HP_MODEM_XTAL_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
