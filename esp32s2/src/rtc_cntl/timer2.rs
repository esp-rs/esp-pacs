#[doc = "Register `TIMER2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMER2` writer"]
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
    #[doc = "Bits 15:23 - Sets the waiting cycle (using the RTC slow clock) before the ULP co-processor / touch controller start to work."]
    #[inline(always)]
    pub fn ulpcp_touch_start_wait(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 15) & 0x01ff) as u16)
    }
    #[doc = "Bits 24:31 - Sets the minimal cycle for 8 MHz clock (using the RTC slow clock) when powered down."]
    #[inline(always)]
    pub fn min_time_ck8m_off(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 15:23 - Sets the waiting cycle (using the RTC slow clock) before the ULP co-processor / touch controller start to work."]
    #[inline(always)]
    pub fn ulpcp_touch_start_wait(&mut self) -> crate::FieldWriter<'_, TIMER2_SPEC, 9, u16> {
        <crate::FieldWriter<'_, TIMER2_SPEC, 9, u16>>::new(self, 15)
    }
    #[doc = "Bits 24:31 - Sets the minimal cycle for 8 MHz clock (using the RTC slow clock) when powered down."]
    #[inline(always)]
    pub fn min_time_ck8m_off(&mut self) -> crate::FieldWriter<'_, TIMER2_SPEC, 8> {
        <crate::FieldWriter<'_, TIMER2_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`TIMER2` register"]
pub struct TIMER2_SPEC;
unsafe impl crate::RegisterSpec for TIMER2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0108_0000;
}
