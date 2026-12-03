#[doc = "Register `LACTRTC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LACTRTC` writer"]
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
    #[doc = "Bits 6:31 - Reserved."]
    #[inline(always)]
    pub fn rtc_step_len(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 6) & 0x03ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 6:31 - Reserved."]
    #[inline(always)]
    pub fn rtc_step_len(&mut self) -> crate::FieldWriter<'_, LACTRTC_SPEC, 26, u32> {
        <crate::FieldWriter<'_, LACTRTC_SPEC, 26, u32>>::new(self, 6)
    }
}
#[doc = "`LACTRTC` register"]
pub struct LACTRTC_SPEC;
unsafe impl crate::RegisterSpec for LACTRTC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
