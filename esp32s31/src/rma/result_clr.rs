#[doc = "Register `RESULT_CLR` writer"]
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
    #[doc = "Bit 0 - Set this bit to clear the reuse jtag state."]
    #[inline(always)]
    pub fn reuse_jtag_clr(&mut self) -> crate::BitWriter<'_, RESULT_CLR_SPEC> {
        <crate::BitWriter<'_, RESULT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to clear the reuse download state."]
    #[inline(always)]
    pub fn reuse_download_clr(&mut self) -> crate::BitWriter<'_, RESULT_CLR_SPEC> {
        <crate::BitWriter<'_, RESULT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to clear the force spi boot state."]
    #[inline(always)]
    pub fn force_spi_boot_clr(&mut self) -> crate::BitWriter<'_, RESULT_CLR_SPEC> {
        <crate::BitWriter<'_, RESULT_CLR_SPEC>>::new(self, 2)
    }
}
#[doc = "`RESULT_CLR` register"]
pub struct RESULT_CLR_SPEC;
unsafe impl crate::RegisterSpec for RESULT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
