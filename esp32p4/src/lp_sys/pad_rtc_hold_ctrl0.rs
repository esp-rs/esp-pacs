#[doc = "Register `PAD_RTC_HOLD_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PAD_RTC_HOLD_CTRL0` writer"]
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
    #[doc = "Bits 0:31 - Set 1 to hold pad 0-31 status"]
    #[inline(always)]
    pub fn pad_rtc_hold_ctrl0(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - Set 1 to hold pad 0-31 status"]
    #[inline(always)]
    pub fn pad_rtc_hold_ctrl0(
        &mut self,
    ) -> crate::FieldWriter<'_, PAD_RTC_HOLD_CTRL0_SPEC, 32, u32> {
        <crate::FieldWriter<'_, PAD_RTC_HOLD_CTRL0_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`PAD_RTC_HOLD_CTRL0` register"]
pub struct PAD_RTC_HOLD_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for PAD_RTC_HOLD_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
