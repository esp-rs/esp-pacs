#[doc = "Register `GMAC0_PAD_BIST_INT_CLR` writer"]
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
    #[doc = "Bit 0 - Write 1 to clr gmac0 pad bist ok interrupt"]
    #[inline(always)]
    pub fn gmac0_pad_bist_ok_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, GMAC0_PAD_BIST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, GMAC0_PAD_BIST_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to clr gmac0 pad bist fail interrupt"]
    #[inline(always)]
    pub fn gmac0_pad_bist_fail_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, GMAC0_PAD_BIST_INT_CLR_SPEC> {
        <crate::BitWriter<'_, GMAC0_PAD_BIST_INT_CLR_SPEC>>::new(self, 1)
    }
}
#[doc = "`GMAC0_PAD_BIST_INT_CLR` register"]
pub struct GMAC0_PAD_BIST_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for GMAC0_PAD_BIST_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
