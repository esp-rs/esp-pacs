#[doc = "Register `DED_PAD_RTC_HOLD_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DED_PAD_RTC_HOLD_CTRL` writer"]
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
    #[doc = "Bits 0:25 - Set bit0-5 to hold flash pad status. Set bit6-25 to hold psram pad status."]
    #[inline(always)]
    pub fn ded_pad_rtc_hold_ctrl(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x03ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:25 - Set bit0-5 to hold flash pad status. Set bit6-25 to hold psram pad status."]
    #[inline(always)]
    pub fn ded_pad_rtc_hold_ctrl(
        &mut self,
    ) -> crate::FieldWriter<'_, DED_PAD_RTC_HOLD_CTRL_SPEC, 26, u32> {
        <crate::FieldWriter<'_, DED_PAD_RTC_HOLD_CTRL_SPEC, 26, u32>>::new(self, 0)
    }
}
#[doc = "`DED_PAD_RTC_HOLD_CTRL` register"]
pub struct DED_PAD_RTC_HOLD_CTRL_SPEC;
unsafe impl crate::RegisterSpec for DED_PAD_RTC_HOLD_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
