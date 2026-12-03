#[doc = "Register `AHB_DMA_AHBINF_RESP_ERR_STATUS0` reader"]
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
    #[doc = "Bits 0:31 - Represents the address of the AHB response error."]
    #[inline(always)]
    pub fn ahb_dma_ahbinf_resp_err_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`AHB_DMA_AHBINF_RESP_ERR_STATUS0` register"]
pub struct AHB_DMA_AHBINF_RESP_ERR_STATUS0_SPEC;
unsafe impl crate::RegisterSpec for AHB_DMA_AHBINF_RESP_ERR_STATUS0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
