#[doc = "Register `CHNL1_TRACE0` reader"]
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
    #[doc = "Bits 0:3 - Represents fractional re-sampler status in channel1."]
    #[inline(always)]
    pub fn chnl1_frac_fsm_cs(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Represents re-sampler 2 stag1 status in channel1."]
    #[inline(always)]
    pub fn chnl1_rs2_stg1_fsm_cs(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - Represents re-sampler 2 stag0 status in channel1."]
    #[inline(always)]
    pub fn chnl1_rs2_stg0_fsm_cs(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
}
#[doc = "`CHNL1_TRACE0` register"]
pub struct CHNL1_TRACE0_SPEC;
unsafe impl crate::RegisterSpec for CHNL1_TRACE0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
