#[doc = "Register `CHNL1_CFG1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CHNL1_CFG1` writer"]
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
    #[doc = "Bits 0:9 - Write the bits to specify the denominator of factor of fraction re-sampler in channel1, reg_chnl0_frac_m and reg_chnl0_frac_l are relatively prime."]
    #[inline(always)]
    pub fn chnl1_frac_m(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:19 - Write the bits to specify the nominator of factor of fraction re-sampler in channel1, reg_chnl0_frac_l and reg_chnl0_frac_m are relatively prime."]
    #[inline(always)]
    pub fn chnl1_frac_l(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 10) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - Write the bits to specify the denominator of factor of fraction re-sampler in channel1, reg_chnl0_frac_m and reg_chnl0_frac_l are relatively prime."]
    #[inline(always)]
    pub fn chnl1_frac_m(&mut self) -> crate::FieldWriter<'_, CHNL1_CFG1_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CHNL1_CFG1_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bits 10:19 - Write the bits to specify the nominator of factor of fraction re-sampler in channel1, reg_chnl0_frac_l and reg_chnl0_frac_m are relatively prime."]
    #[inline(always)]
    pub fn chnl1_frac_l(&mut self) -> crate::FieldWriter<'_, CHNL1_CFG1_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CHNL1_CFG1_SPEC, 10, u16>>::new(self, 10)
    }
}
#[doc = "`CHNL1_CFG1` register"]
pub struct CHNL1_CFG1_SPEC;
unsafe impl crate::RegisterSpec for CHNL1_CFG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
