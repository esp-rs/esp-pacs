#[doc = "Register `HP_LP_CPU_COMM` writer"]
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
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn lp_trigger_hp(&mut self) -> crate::BitWriter<'_, HP_LP_CPU_COMM_SPEC> {
        <crate::BitWriter<'_, HP_LP_CPU_COMM_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn hp_trigger_lp(&mut self) -> crate::BitWriter<'_, HP_LP_CPU_COMM_SPEC> {
        <crate::BitWriter<'_, HP_LP_CPU_COMM_SPEC>>::new(self, 31)
    }
}
#[doc = "`HP_LP_CPU_COMM` register"]
pub struct HP_LP_CPU_COMM_SPEC;
unsafe impl crate::RegisterSpec for HP_LP_CPU_COMM_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
