#[doc = "Register `ICM_RDN_ECO_HIGH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ICM_RDN_ECO_HIGH` writer"]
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
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn rdn_eco_high(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn rdn_eco_high(&mut self) -> crate::FieldWriter<'_, ICM_RDN_ECO_HIGH_SPEC, 32, u32> {
        <crate::FieldWriter<'_, ICM_RDN_ECO_HIGH_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`ICM_RDN_ECO_HIGH` register"]
pub struct ICM_RDN_ECO_HIGH_SPEC;
unsafe impl crate::RegisterSpec for ICM_RDN_ECO_HIGH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
