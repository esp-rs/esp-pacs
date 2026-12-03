#[doc = "Register `DELAY_EVENT_TIME` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DELAY_EVENT_TIME` writer"]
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
    #[doc = "Bits 0:15 - delay time after zero det int to trigger event for each channel ,it must be greater than or equal to 1"]
    #[inline(always)]
    pub fn delay_event_time(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - delay time after zero det int to trigger event for each channel ,it must be greater than or equal to 1"]
    #[inline(always)]
    pub fn delay_event_time(&mut self) -> crate::FieldWriter<'_, DELAY_EVENT_TIME_SPEC, 16, u16> {
        <crate::FieldWriter<'_, DELAY_EVENT_TIME_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`DELAY_EVENT_TIME` register"]
pub struct DELAY_EVENT_TIME_SPEC;
unsafe impl crate::RegisterSpec for DELAY_EVENT_TIME_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0f;
}
