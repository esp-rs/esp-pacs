#[doc = "Register `SLP_WAKEUP_CNTL0` writer"]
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
    pub fn sleep_req(&mut self) -> crate::BitWriter<'_, SLP_WAKEUP_CNTL0_SPEC> {
        <crate::BitWriter<'_, SLP_WAKEUP_CNTL0_SPEC>>::new(self, 31)
    }
}
#[doc = "`SLP_WAKEUP_CNTL0` register"]
pub struct SLP_WAKEUP_CNTL0_SPEC;
unsafe impl crate::RegisterSpec for SLP_WAKEUP_CNTL0_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
