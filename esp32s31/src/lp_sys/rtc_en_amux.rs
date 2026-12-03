#[doc = "Register `RTC_EN_AMUX` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RTC_EN_AMUX` writer"]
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
    #[doc = "Bits 0:17"]
    #[inline(always)]
    pub fn rtc_en_amux(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0003_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:17"]
    #[inline(always)]
    pub fn rtc_en_amux(&mut self) -> crate::FieldWriter<'_, RTC_EN_AMUX_SPEC, 18, u32> {
        <crate::FieldWriter<'_, RTC_EN_AMUX_SPEC, 18, u32>>::new(self, 0)
    }
}
#[doc = "`RTC_EN_AMUX` register"]
pub struct RTC_EN_AMUX_SPEC;
unsafe impl crate::RegisterSpec for RTC_EN_AMUX_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
