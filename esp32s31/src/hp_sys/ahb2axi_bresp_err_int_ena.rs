#[doc = "Register `AHB2AXI_BRESP_ERR_INT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AHB2AXI_BRESP_ERR_INT_ENA` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 30 - Write 1 to enable sdmmc_icm_h2x_bresp_err int"]
    #[inline(always)]
    pub fn sdmmc_icm_h2x_bresp_err_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Write 1 to enable cpu_icm_h2x_bresp_err int"]
    #[inline(always)]
    pub fn cpu_icm_h2x_bresp_err_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 30 - Write 1 to enable sdmmc_icm_h2x_bresp_err int"]
    #[inline(always)]
    pub fn sdmmc_icm_h2x_bresp_err_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, AHB2AXI_BRESP_ERR_INT_ENA_SPEC> {
        <crate::BitWriter<'_, AHB2AXI_BRESP_ERR_INT_ENA_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Write 1 to enable cpu_icm_h2x_bresp_err int"]
    #[inline(always)]
    pub fn cpu_icm_h2x_bresp_err_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, AHB2AXI_BRESP_ERR_INT_ENA_SPEC> {
        <crate::BitWriter<'_, AHB2AXI_BRESP_ERR_INT_ENA_SPEC>>::new(self, 31)
    }
}
#[doc = "`AHB2AXI_BRESP_ERR_INT_ENA` register"]
pub struct AHB2AXI_BRESP_ERR_INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for AHB2AXI_BRESP_ERR_INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
