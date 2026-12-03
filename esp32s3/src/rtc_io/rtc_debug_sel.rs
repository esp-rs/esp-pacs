#[doc = "Register `RTC_DEBUG_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RTC_DEBUG_SEL` writer"]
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
    #[doc = "Bits 0:4 - configure rtc debug"]
    #[inline(always)]
    pub fn rtc_debug_sel0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:9 - configure rtc debug"]
    #[inline(always)]
    pub fn rtc_debug_sel1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x1f) as u8)
    }
    #[doc = "Bits 10:14 - configure rtc debug"]
    #[inline(always)]
    pub fn rtc_debug_sel2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0x1f) as u8)
    }
    #[doc = "Bits 15:19 - configure rtc debug"]
    #[inline(always)]
    pub fn rtc_debug_sel3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 0x1f) as u8)
    }
    #[doc = "Bits 20:24 - configure rtc debug"]
    #[inline(always)]
    pub fn rtc_debug_sel4(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x1f) as u8)
    }
    #[doc = "Bit 25 - configure rtc debug"]
    #[inline(always)]
    pub fn rtc_debug_12m_no_gating(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - configure rtc debug"]
    #[inline(always)]
    pub fn rtc_debug_sel0(&mut self) -> crate::FieldWriter<'_, RTC_DEBUG_SEL_SPEC, 5> {
        <crate::FieldWriter<'_, RTC_DEBUG_SEL_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 5:9 - configure rtc debug"]
    #[inline(always)]
    pub fn rtc_debug_sel1(&mut self) -> crate::FieldWriter<'_, RTC_DEBUG_SEL_SPEC, 5> {
        <crate::FieldWriter<'_, RTC_DEBUG_SEL_SPEC, 5>>::new(self, 5)
    }
    #[doc = "Bits 10:14 - configure rtc debug"]
    #[inline(always)]
    pub fn rtc_debug_sel2(&mut self) -> crate::FieldWriter<'_, RTC_DEBUG_SEL_SPEC, 5> {
        <crate::FieldWriter<'_, RTC_DEBUG_SEL_SPEC, 5>>::new(self, 10)
    }
    #[doc = "Bits 15:19 - configure rtc debug"]
    #[inline(always)]
    pub fn rtc_debug_sel3(&mut self) -> crate::FieldWriter<'_, RTC_DEBUG_SEL_SPEC, 5> {
        <crate::FieldWriter<'_, RTC_DEBUG_SEL_SPEC, 5>>::new(self, 15)
    }
    #[doc = "Bits 20:24 - configure rtc debug"]
    #[inline(always)]
    pub fn rtc_debug_sel4(&mut self) -> crate::FieldWriter<'_, RTC_DEBUG_SEL_SPEC, 5> {
        <crate::FieldWriter<'_, RTC_DEBUG_SEL_SPEC, 5>>::new(self, 20)
    }
    #[doc = "Bit 25 - configure rtc debug"]
    #[inline(always)]
    pub fn rtc_debug_12m_no_gating(&mut self) -> crate::BitWriter<'_, RTC_DEBUG_SEL_SPEC> {
        <crate::BitWriter<'_, RTC_DEBUG_SEL_SPEC>>::new(self, 25)
    }
}
#[doc = "`RTC_DEBUG_SEL` register"]
pub struct RTC_DEBUG_SEL_SPEC;
unsafe impl crate::RegisterSpec for RTC_DEBUG_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
