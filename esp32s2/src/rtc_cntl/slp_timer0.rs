#[doc = "Register `SLP_TIMER0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLP_TIMER0` writer"]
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
    #[doc = "Bits 0:31 - Sets the lower 32 bits of the trigger threshold for the RTC timer."]
    #[inline(always)]
    pub fn slp_val_lo(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - Sets the lower 32 bits of the trigger threshold for the RTC timer."]
    #[inline(always)]
    pub fn slp_val_lo(&mut self) -> crate::FieldWriter<'_, SLP_TIMER0_SPEC, 32, u32> {
        <crate::FieldWriter<'_, SLP_TIMER0_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`SLP_TIMER0` register"]
pub struct SLP_TIMER0_SPEC;
unsafe impl crate::RegisterSpec for SLP_TIMER0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
