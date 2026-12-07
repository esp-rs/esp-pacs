#[doc = "Register `SLP_WAKEUP_CNTL4` writer"]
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
    pub fn slp_reject_cause_clr(&mut self) -> crate::BitWriter<'_, SLP_WAKEUP_CNTL4_SPEC> {
        <crate::BitWriter<'_, SLP_WAKEUP_CNTL4_SPEC>>::new(self, 31)
    }
}
#[doc = "`SLP_WAKEUP_CNTL4` register"]
pub struct SLP_WAKEUP_CNTL4_SPEC;
unsafe impl crate::RegisterSpec for SLP_WAKEUP_CNTL4_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
