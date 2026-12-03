#[doc = "Register `TIMER%s_CMP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMER%s_CMP` writer"]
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
    #[doc = "Bits 0:19 - Configures the comparison value for LEDC timer%s."]
    #[inline(always)]
    pub fn timer_cmp(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:19 - Configures the comparison value for LEDC timer%s."]
    #[inline(always)]
    pub fn timer_cmp(&mut self) -> crate::FieldWriter<'_, TIMER_CMP_SPEC, 20, u32> {
        <crate::FieldWriter<'_, TIMER_CMP_SPEC, 20, u32>>::new(self, 0)
    }
}
#[doc = "`TIMER%s_CMP` register"]
pub struct TIMER_CMP_SPEC;
unsafe impl crate::RegisterSpec for TIMER_CMP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
