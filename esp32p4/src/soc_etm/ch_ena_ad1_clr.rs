#[doc = "Register `CH_ENA_AD1_CLR` writer"]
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
    #[doc = "Configures whether or not to clear ch(32-49) enable.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH_CLR32` field.</div>"]
    #[inline(always)]
    pub fn ch_clr(&mut self, n: u8) -> crate::BitWriter<'_, CH_ENA_AD1_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 18][n as usize];
        <crate::BitWriter<'_, CH_ENA_AD1_CLR_SPEC>>::new(self, n)
    }
}
#[doc = "`CH_ENA_AD1_CLR` register"]
pub struct CH_ENA_AD1_CLR_SPEC;
unsafe impl crate::RegisterSpec for CH_ENA_AD1_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
