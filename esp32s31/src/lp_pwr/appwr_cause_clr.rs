#[doc = "Register `APPWR_CAUSE_CLR` writer"]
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
    #[doc = "Bit 0 - reject cause clear signal for appwr"]
    #[inline(always)]
    pub fn appwr_reject_cause_clr(&mut self) -> crate::BitWriter<'_, APPWR_CAUSE_CLR_SPEC> {
        <crate::BitWriter<'_, APPWR_CAUSE_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - wakeup cause clear signal for appwr"]
    #[inline(always)]
    pub fn appwr_wakeup_cause_clr(&mut self) -> crate::BitWriter<'_, APPWR_CAUSE_CLR_SPEC> {
        <crate::BitWriter<'_, APPWR_CAUSE_CLR_SPEC>>::new(self, 1)
    }
}
#[doc = "`APPWR_CAUSE_CLR` register"]
pub struct APPWR_CAUSE_CLR_SPEC;
unsafe impl crate::RegisterSpec for APPWR_CAUSE_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
