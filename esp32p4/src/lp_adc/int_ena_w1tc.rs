#[doc = "Register `INT_ENA_W1TC` writer"]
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
    #[doc = "Bit 0 - ADC1 Conversion is done, write 1 to deassert int enable."]
    #[inline(always)]
    pub fn cocpu_saradc1_int_ena_w1tc(&mut self) -> crate::BitWriter<'_, INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, INT_ENA_W1TC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - ADC2 Conversion is done, write 1 to deassert int enable."]
    #[inline(always)]
    pub fn cocpu_saradc2_int_ena_w1tc(&mut self) -> crate::BitWriter<'_, INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, INT_ENA_W1TC_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - An errro occurs from ADC1, write 1 to deassert int enable."]
    #[inline(always)]
    pub fn cocpu_saradc1_error_int_ena_w1tc(&mut self) -> crate::BitWriter<'_, INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, INT_ENA_W1TC_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - An errro occurs from ADC2, write 1 to deassert int enable."]
    #[inline(always)]
    pub fn cocpu_saradc2_error_int_ena_w1tc(&mut self) -> crate::BitWriter<'_, INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, INT_ENA_W1TC_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - A wakeup event is triggered from ADC1, write 1 to deassert int enable."]
    #[inline(always)]
    pub fn cocpu_saradc1_wake_int_ena_w1tc(&mut self) -> crate::BitWriter<'_, INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, INT_ENA_W1TC_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - A wakeup event is triggered from ADC2, write 1 to deassert int enable."]
    #[inline(always)]
    pub fn cocpu_saradc2_wake_int_ena_w1tc(&mut self) -> crate::BitWriter<'_, INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, INT_ENA_W1TC_SPEC>>::new(self, 5)
    }
}
#[doc = "`INT_ENA_W1TC` register"]
pub struct INT_ENA_W1TC_SPEC;
unsafe impl crate::RegisterSpec for INT_ENA_W1TC_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
