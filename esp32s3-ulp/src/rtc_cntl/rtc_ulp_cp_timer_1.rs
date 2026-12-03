#[doc = "Register `RTC_ULP_CP_TIMER_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RTC_ULP_CP_TIMER_1` writer"]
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
    #[doc = "Bits 8:31 - sleep cycles for ULP-coprocessor timer"]
    #[inline(always)]
    pub fn ulp_cp_timer_slp_cycle(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 8:31 - sleep cycles for ULP-coprocessor timer"]
    #[inline(always)]
    pub fn ulp_cp_timer_slp_cycle(
        &mut self,
    ) -> crate::FieldWriter<'_, RTC_ULP_CP_TIMER_1_SPEC, 24, u32> {
        <crate::FieldWriter<'_, RTC_ULP_CP_TIMER_1_SPEC, 24, u32>>::new(self, 8)
    }
}
#[doc = "`RTC_ULP_CP_TIMER_1` register"]
pub struct RTC_ULP_CP_TIMER_1_SPEC;
unsafe impl crate::RegisterSpec for RTC_ULP_CP_TIMER_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc800;
}
