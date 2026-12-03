#[doc = "Register `GEN%s_TSTMP_B` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GEN%s_TSTMP_B` writer"]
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
    #[doc = "Bits 0:15 - Configures the value of PWM generator %s time stamp B's shadow register."]
    #[inline(always)]
    pub fn cmpr_b(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - Configures the value of PWM generator %s time stamp B's shadow register."]
    #[inline(always)]
    pub fn cmpr_b(&mut self) -> crate::FieldWriter<'_, GEN_TSTMP_B_SPEC, 16, u16> {
        <crate::FieldWriter<'_, GEN_TSTMP_B_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`GEN%s_TSTMP_B` register"]
pub struct GEN_TSTMP_B_SPEC;
unsafe impl crate::RegisterSpec for GEN_TSTMP_B_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
