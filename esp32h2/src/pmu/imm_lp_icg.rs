#[doc = "Register `IMM_LP_ICG` writer"]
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
    pub fn tie_low_lp_rootclk_sel(&mut self) -> crate::BitWriter<'_, IMM_LP_ICG_SPEC> {
        <crate::BitWriter<'_, IMM_LP_ICG_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn tie_high_lp_rootclk_sel(&mut self) -> crate::BitWriter<'_, IMM_LP_ICG_SPEC> {
        <crate::BitWriter<'_, IMM_LP_ICG_SPEC>>::new(self, 31)
    }
}
#[doc = "`IMM_LP_ICG` register"]
pub struct IMM_LP_ICG_SPEC;
unsafe impl crate::RegisterSpec for IMM_LP_ICG_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
