#[doc = "Register `LP_INT_CLR` writer"]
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
    #[doc = "Bit 31 - brownout mode0 lp interrupt clear register"]
    #[inline(always)]
    pub fn bod_mode0_lp_int_clr(&mut self) -> crate::BitWriter<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, LP_INT_CLR_SPEC>>::new(self, 31)
    }
}
#[doc = "`LP_INT_CLR` register"]
pub struct LP_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for LP_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
