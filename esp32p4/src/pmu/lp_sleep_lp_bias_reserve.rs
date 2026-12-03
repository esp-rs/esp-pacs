#[doc = "Register `LP_SLEEP_LP_BIAS_RESERVE` writer"]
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
    pub fn pmu_lp_sleep_lp_bias_reserve(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_SLEEP_LP_BIAS_RESERVE_SPEC, 32, u32> {
        <crate::FieldWriter<'_, LP_SLEEP_LP_BIAS_RESERVE_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`LP_SLEEP_LP_BIAS_RESERVE` register"]
pub struct LP_SLEEP_LP_BIAS_RESERVE_SPEC;
unsafe impl crate::RegisterSpec for LP_SLEEP_LP_BIAS_RESERVE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
