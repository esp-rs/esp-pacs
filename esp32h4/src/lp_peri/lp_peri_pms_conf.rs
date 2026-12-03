#[doc = "Register `LP_PERI_PMS_CONF` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to clear lp peri_pms_record_reg.\\\\ 0: No clear\\\\ 1: Clear peri_pms_record_reg\\\\"]
    #[inline(always)]
    pub fn lp_peri_pms_exception_clr(&mut self) -> crate::BitWriter<'_, LP_PERI_PMS_CONF_SPEC> {
        <crate::BitWriter<'_, LP_PERI_PMS_CONF_SPEC>>::new(self, 0)
    }
}
#[doc = "`LP_PERI_PMS_CONF` register"]
pub struct LP_PERI_PMS_CONF_SPEC;
unsafe impl crate::RegisterSpec for LP_PERI_PMS_CONF_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
