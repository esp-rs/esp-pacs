#[doc = "Register `INTR_CLR` writer"]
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
    #[doc = "Set this bit to clear the DEDIC_GPIO(0-7)_INT_RAW interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `GPIO0` field.</div>"]
    #[inline(always)]
    pub fn gpio(&mut self, n: u8) -> crate::BitWriter<'_, INTR_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitWriter<'_, INTR_CLR_SPEC>>::new(self, n)
    }
}
#[doc = "`INTR_CLR` register"]
pub struct INTR_CLR_SPEC;
unsafe impl crate::RegisterSpec for INTR_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
