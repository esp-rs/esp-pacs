#[doc = "Register `ALARMLO` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ALARMLO` writer"]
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
    #[doc = "Bits 0:31 - Timer %s alarm trigger time-base counter value, low 32 bits."]
    #[inline(always)]
    pub fn alarm_lo(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - Timer %s alarm trigger time-base counter value, low 32 bits."]
    #[inline(always)]
    pub fn alarm_lo(&mut self) -> crate::FieldWriter<'_, ALARMLO_SPEC, 32, u32> {
        <crate::FieldWriter<'_, ALARMLO_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`ALARMLO` register"]
pub struct ALARMLO_SPEC;
unsafe impl crate::RegisterSpec for ALARMLO_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
