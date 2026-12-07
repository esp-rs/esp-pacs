#[doc = "Register `INT_CLR` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - ADC1 Conversion is done, int clear."]
    #[inline(always)]
    pub fn cocpu_saradc1_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - ADC2 Conversion is done, int clear."]
    #[inline(always)]
    pub fn cocpu_saradc2_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - An errro occurs from ADC1, int clear."]
    #[inline(always)]
    pub fn cocpu_saradc1_error_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - An errro occurs from ADC2, int clear."]
    #[inline(always)]
    pub fn cocpu_saradc2_error_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - A wakeup event is triggered from ADC1, int clear."]
    #[inline(always)]
    pub fn cocpu_saradc1_wake_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - A wakeup event is triggered from ADC2, int clear."]
    #[inline(always)]
    pub fn cocpu_saradc2_wake_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 5)
    }
}
#[doc = "`INT_CLR` register"]
pub struct INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
