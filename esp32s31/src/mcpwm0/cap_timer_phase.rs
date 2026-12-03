#[doc = "Register `CAP_TIMER_PHASE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CAP_TIMER_PHASE` writer"]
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
    #[doc = "Bits 0:31 - Configures phase value for capture timer sync operation."]
    #[inline(always)]
    pub fn cap_phase(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - Configures phase value for capture timer sync operation."]
    #[inline(always)]
    pub fn cap_phase(&mut self) -> crate::FieldWriter<'_, CAP_TIMER_PHASE_SPEC, 32, u32> {
        <crate::FieldWriter<'_, CAP_TIMER_PHASE_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`CAP_TIMER_PHASE` register"]
pub struct CAP_TIMER_PHASE_SPEC;
unsafe impl crate::RegisterSpec for CAP_TIMER_PHASE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
