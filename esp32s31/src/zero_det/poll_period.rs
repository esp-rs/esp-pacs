#[doc = "Register `POLL_PERIOD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `POLL_PERIOD` writer"]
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
    #[doc = "Bits 0:15 - poll period time for each cahnnel,it must be greater than or equal to 1"]
    #[inline(always)]
    pub fn comp_poll_period(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - poll period time for each cahnnel,it must be greater than or equal to 1"]
    #[inline(always)]
    pub fn comp_poll_period(&mut self) -> crate::FieldWriter<'_, POLL_PERIOD_SPEC, 16, u16> {
        <crate::FieldWriter<'_, POLL_PERIOD_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`POLL_PERIOD` register"]
pub struct POLL_PERIOD_SPEC;
unsafe impl crate::RegisterSpec for POLL_PERIOD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0f;
}
