#[doc = "Register `CHNL0_CFG2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CHNL0_CFG2` writer"]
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
    #[doc = "Bits 0:19 - Write the bits with ((2^19+L)/(2L)) round down in channel0."]
    #[inline(always)]
    pub fn chnl0_frac_recipl(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:19 - Write the bits with ((2^19+L)/(2L)) round down in channel0."]
    #[inline(always)]
    pub fn chnl0_frac_recipl(&mut self) -> crate::FieldWriter<'_, CHNL0_CFG2_SPEC, 20, u32> {
        <crate::FieldWriter<'_, CHNL0_CFG2_SPEC, 20, u32>>::new(self, 0)
    }
}
#[doc = "`CHNL0_CFG2` register"]
pub struct CHNL0_CFG2_SPEC;
unsafe impl crate::RegisterSpec for CHNL0_CFG2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
