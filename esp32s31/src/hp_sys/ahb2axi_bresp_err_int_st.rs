#[doc = "Register `AHB2AXI_BRESP_ERR_INT_ST` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 30 - the masked interrupt status of sdmmc_icm_h2x_bresp_err"]
    #[inline(always)]
    pub fn sdmmc_icm_h2x_bresp_err_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - the masked interrupt status of cpu_icm_h2x_bresp_err"]
    #[inline(always)]
    pub fn cpu_icm_h2x_bresp_err_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "`AHB2AXI_BRESP_ERR_INT_ST` register"]
pub struct AHB2AXI_BRESP_ERR_INT_ST_SPEC;
unsafe impl crate::RegisterSpec for AHB2AXI_BRESP_ERR_INT_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
