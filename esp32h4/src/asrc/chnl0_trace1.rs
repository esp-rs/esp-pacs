#[doc = "Register `CHNL0_TRACE1` reader"]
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
    #[doc = "Bits 0:23 - Represents the samples numbers send to the DMA"]
    #[inline(always)]
    pub fn chnl0_out_inc(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
}
#[doc = "`CHNL0_TRACE1` register"]
pub struct CHNL0_TRACE1_SPEC;
unsafe impl crate::RegisterSpec for CHNL0_TRACE1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
