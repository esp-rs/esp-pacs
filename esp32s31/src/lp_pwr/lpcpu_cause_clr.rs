#[doc = "Register `LPCPU_CAUSE_CLR` writer"]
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
    #[doc = "Bit 0 - reject cause clear signal for lpcpu"]
    #[inline(always)]
    pub fn lpcpu_reject_cause_clr(&mut self) -> crate::BitWriter<'_, LPCPU_CAUSE_CLR_SPEC> {
        <crate::BitWriter<'_, LPCPU_CAUSE_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - wakeup cause clear signal for lpcpu"]
    #[inline(always)]
    pub fn lpcpu_wakeup_cause_clr(&mut self) -> crate::BitWriter<'_, LPCPU_CAUSE_CLR_SPEC> {
        <crate::BitWriter<'_, LPCPU_CAUSE_CLR_SPEC>>::new(self, 1)
    }
}
#[doc = "`LPCPU_CAUSE_CLR` register"]
pub struct LPCPU_CAUSE_CLR_SPEC;
unsafe impl crate::RegisterSpec for LPCPU_CAUSE_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
