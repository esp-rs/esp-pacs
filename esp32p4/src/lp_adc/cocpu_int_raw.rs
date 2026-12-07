#[doc = "Register `COCPU_INT_RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `COCPU_INT_RAW` writer"]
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
    #[doc = "Bit 0 - ADC1 Conversion is done, int raw."]
    #[inline(always)]
    pub fn cocpu_saradc1_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - ADC2 Conversion is done, int raw."]
    #[inline(always)]
    pub fn cocpu_saradc2_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - An errro occurs from ADC1, int raw."]
    #[inline(always)]
    pub fn cocpu_saradc1_error_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - An errro occurs from ADC2, int raw."]
    #[inline(always)]
    pub fn cocpu_saradc2_error_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - A wakeup event is triggered from ADC1, int raw."]
    #[inline(always)]
    pub fn cocpu_saradc1_wake_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - A wakeup event is triggered from ADC2, int raw."]
    #[inline(always)]
    pub fn cocpu_saradc2_wake_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - ADC1 Conversion is done, int raw."]
    #[inline(always)]
    pub fn cocpu_saradc1_int_raw(&mut self) -> crate::BitWriter<'_, COCPU_INT_RAW_SPEC> {
        <crate::BitWriter<'_, COCPU_INT_RAW_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - ADC2 Conversion is done, int raw."]
    #[inline(always)]
    pub fn cocpu_saradc2_int_raw(&mut self) -> crate::BitWriter<'_, COCPU_INT_RAW_SPEC> {
        <crate::BitWriter<'_, COCPU_INT_RAW_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - An errro occurs from ADC1, int raw."]
    #[inline(always)]
    pub fn cocpu_saradc1_error_int_raw(&mut self) -> crate::BitWriter<'_, COCPU_INT_RAW_SPEC> {
        <crate::BitWriter<'_, COCPU_INT_RAW_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - An errro occurs from ADC2, int raw."]
    #[inline(always)]
    pub fn cocpu_saradc2_error_int_raw(&mut self) -> crate::BitWriter<'_, COCPU_INT_RAW_SPEC> {
        <crate::BitWriter<'_, COCPU_INT_RAW_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - A wakeup event is triggered from ADC1, int raw."]
    #[inline(always)]
    pub fn cocpu_saradc1_wake_int_raw(&mut self) -> crate::BitWriter<'_, COCPU_INT_RAW_SPEC> {
        <crate::BitWriter<'_, COCPU_INT_RAW_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - A wakeup event is triggered from ADC2, int raw."]
    #[inline(always)]
    pub fn cocpu_saradc2_wake_int_raw(&mut self) -> crate::BitWriter<'_, COCPU_INT_RAW_SPEC> {
        <crate::BitWriter<'_, COCPU_INT_RAW_SPEC>>::new(self, 5)
    }
}
#[doc = "`COCPU_INT_RAW` register"]
pub struct COCPU_INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for COCPU_INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
