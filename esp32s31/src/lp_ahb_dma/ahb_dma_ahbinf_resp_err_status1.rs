#[doc = "Register `AHB_DMA_AHBINF_RESP_ERR_STATUS1` reader"]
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
    #[doc = "Bit 0 - Represents the AHB response error is write request."]
    #[inline(always)]
    pub fn ahb_dma_ahbinf_resp_err_wr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:5 - Represents the AHB response error request id."]
    #[inline(always)]
    pub fn ahb_dma_ahbinf_resp_err_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x1f) as u8)
    }
    #[doc = "Bits 6:7 - Represents the AHB response error request channel id.bit\\[1\\]=1:TX channel.\\\\bit\\[1\\]=0:RX channel.\\\\"]
    #[inline(always)]
    pub fn ahb_dma_ahbinf_resp_err_ch_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
}
#[doc = "`AHB_DMA_AHBINF_RESP_ERR_STATUS1` register"]
pub struct AHB_DMA_AHBINF_RESP_ERR_STATUS1_SPEC;
unsafe impl crate::RegisterSpec for AHB_DMA_AHBINF_RESP_ERR_STATUS1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x3e;
}
