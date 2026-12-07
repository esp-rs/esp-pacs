#[doc = "Register `RTC_EN_DMUX` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RTC_EN_DMUX` writer"]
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
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn rtc_en_dmux(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn rtc_en_dmux(&mut self) -> crate::FieldWriter<'_, RTC_EN_DMUX_SPEC, 2> {
        <crate::FieldWriter<'_, RTC_EN_DMUX_SPEC, 2>>::new(self, 0)
    }
}
#[doc = "`RTC_EN_DMUX` register"]
pub struct RTC_EN_DMUX_SPEC;
unsafe impl crate::RegisterSpec for RTC_EN_DMUX_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
