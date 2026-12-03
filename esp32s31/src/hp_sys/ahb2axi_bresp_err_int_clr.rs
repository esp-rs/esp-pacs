#[doc = "Register `AHB2AXI_BRESP_ERR_INT_CLR` writer"]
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
    #[doc = "Bit 30 - Write 1 to clear sdmmc_icm_h2x_bresp_err int"]
    #[inline(always)]
    pub fn sdmmc_icm_h2x_bresp_err_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, AHB2AXI_BRESP_ERR_INT_CLR_SPEC> {
        <crate::BitWriter<'_, AHB2AXI_BRESP_ERR_INT_CLR_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Write 1 to clear cpu_icm_h2x_bresp_err int"]
    #[inline(always)]
    pub fn cpu_icm_h2x_bresp_err_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, AHB2AXI_BRESP_ERR_INT_CLR_SPEC> {
        <crate::BitWriter<'_, AHB2AXI_BRESP_ERR_INT_CLR_SPEC>>::new(self, 31)
    }
}
#[doc = "`AHB2AXI_BRESP_ERR_INT_CLR` register"]
pub struct AHB2AXI_BRESP_ERR_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for AHB2AXI_BRESP_ERR_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
