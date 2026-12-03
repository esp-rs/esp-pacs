#[doc = "Register `RTC_ULP_CP_TIMER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RTC_ULP_CP_TIMER` writer"]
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
    #[doc = "Bits 0:10 - ULP-coprocessor PC initial address"]
    #[inline(always)]
    pub fn ulp_cp_pc_init(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x07ff) as u16)
    }
    #[doc = "Bit 29 - ULP-coprocessor wakeup by GPIO enable"]
    #[inline(always)]
    pub fn ulp_cp_gpio_wakeup_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 31 - ULP-coprocessor timer enable bit"]
    #[inline(always)]
    pub fn ulp_cp_slp_timer_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:10 - ULP-coprocessor PC initial address"]
    #[inline(always)]
    pub fn ulp_cp_pc_init(&mut self) -> crate::FieldWriter<'_, RTC_ULP_CP_TIMER_SPEC, 11, u16> {
        <crate::FieldWriter<'_, RTC_ULP_CP_TIMER_SPEC, 11, u16>>::new(self, 0)
    }
    #[doc = "Bit 29 - ULP-coprocessor wakeup by GPIO enable"]
    #[inline(always)]
    pub fn ulp_cp_gpio_wakeup_ena(&mut self) -> crate::BitWriter<'_, RTC_ULP_CP_TIMER_SPEC> {
        <crate::BitWriter<'_, RTC_ULP_CP_TIMER_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - ULP-coprocessor wakeup by GPIO state clear"]
    #[inline(always)]
    pub fn ulp_cp_gpio_wakeup_clr(&mut self) -> crate::BitWriter<'_, RTC_ULP_CP_TIMER_SPEC> {
        <crate::BitWriter<'_, RTC_ULP_CP_TIMER_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - ULP-coprocessor timer enable bit"]
    #[inline(always)]
    pub fn ulp_cp_slp_timer_en(&mut self) -> crate::BitWriter<'_, RTC_ULP_CP_TIMER_SPEC> {
        <crate::BitWriter<'_, RTC_ULP_CP_TIMER_SPEC>>::new(self, 31)
    }
}
#[doc = "`RTC_ULP_CP_TIMER` register"]
pub struct RTC_ULP_CP_TIMER_SPEC;
unsafe impl crate::RegisterSpec for RTC_ULP_CP_TIMER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
