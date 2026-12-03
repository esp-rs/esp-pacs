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
    #[doc = "Bit 0 - clr sp underlow monitor interrupt"]
    #[inline(always)]
    pub fn sp_spill_min_clr(&mut self) -> crate::BitWriter<'_, INTR_CLR_SPEC> {
        <crate::BitWriter<'_, INTR_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - clr sp overflow monitor interrupt"]
    #[inline(always)]
    pub fn sp_spill_max_clr(&mut self) -> crate::BitWriter<'_, INTR_CLR_SPEC> {
        <crate::BitWriter<'_, INTR_CLR_SPEC>>::new(self, 1)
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
