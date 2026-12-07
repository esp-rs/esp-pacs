#[doc = "Register `AHBINF_RESP_ERR_STATUS1` reader"]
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
    pub fn ahbinf_resp_err_wr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:4 - Represents the AHB response error request id."]
    #[inline(always)]
    pub fn ahbinf_resp_err_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x0f) as u8)
    }
    #[doc = "Bits 5:8 - Represents the AHB response error request channel id.bit\\[3\\]=1:TX channel.\\\\bit\\[3\\]=0:RX channel.\\\\"]
    #[inline(always)]
    pub fn ahbinf_resp_err_ch_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x0f) as u8)
    }
}
#[doc = "`AHBINF_RESP_ERR_STATUS1` register"]
pub struct AHBINF_RESP_ERR_STATUS1_SPEC;
unsafe impl crate::RegisterSpec for AHBINF_RESP_ERR_STATUS1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x1e;
}
