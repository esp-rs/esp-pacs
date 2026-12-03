#[doc = "Register `WAKEUP_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `WAKEUP_SEL` writer"]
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
    #[doc = "Bit 0 - 0: ADC1. 1: ADC2."]
    #[inline(always)]
    pub fn sar_wakeup_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 0: ADC1. 1: ADC2."]
    #[inline(always)]
    pub fn sar_wakeup_sel(&mut self) -> crate::BitWriter<'_, WAKEUP_SEL_SPEC> {
        <crate::BitWriter<'_, WAKEUP_SEL_SPEC>>::new(self, 0)
    }
}
#[doc = "`WAKEUP_SEL` register"]
pub struct WAKEUP_SEL_SPEC;
unsafe impl crate::RegisterSpec for WAKEUP_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
