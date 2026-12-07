#[doc = "Register `OP1_TSTMP_E2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OP1_TSTMP_E2` writer"]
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
    #[doc = "Bits 0:15 - Configures generator%s timer stamp E2 value register"]
    #[inline(always)]
    pub fn op_tstmp_e2(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Configures generator%s timer stamp E2 value register"]
    #[inline(always)]
    pub fn op_tstmp_e2(&mut self) -> crate::FieldWriter<'_, OP1_TSTMP_E2_SPEC, 16, u16> {
        <crate::FieldWriter<'_, OP1_TSTMP_E2_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`OP1_TSTMP_E2` register"]
pub struct OP1_TSTMP_E2_SPEC;
unsafe impl crate::RegisterSpec for OP1_TSTMP_E2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
