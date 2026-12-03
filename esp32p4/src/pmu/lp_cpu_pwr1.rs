#[doc = "Register `LP_CPU_PWR1` writer"]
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
    pub fn lp_cpu_sleep_req(&mut self) -> crate::BitWriter<'_, LP_CPU_PWR1_SPEC> {
        <crate::BitWriter<'_, LP_CPU_PWR1_SPEC>>::new(self, 31)
    }
}
#[doc = "`LP_CPU_PWR1` register"]
pub struct LP_CPU_PWR1_SPEC;
unsafe impl crate::RegisterSpec for LP_CPU_PWR1_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
