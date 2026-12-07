#[doc = "Register `ADC_DAC_INV_PHASE_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ADC_DAC_INV_PHASE_CONF` writer"]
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
    #[doc = "Bit 0 - xxxx"]
    #[inline(always)]
    pub fn clk_rx_adc_inv_phase_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - xxxx"]
    #[inline(always)]
    pub fn clk_tx_dac_inv_phase_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - xxxx"]
    #[inline(always)]
    pub fn clk_pwdet_adc_inv_phase_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - xxxx"]
    #[inline(always)]
    pub fn clk_rx_adc_inv_phase_ena(
        &mut self,
    ) -> crate::BitWriter<'_, ADC_DAC_INV_PHASE_CONF_SPEC> {
        <crate::BitWriter<'_, ADC_DAC_INV_PHASE_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - xxxx"]
    #[inline(always)]
    pub fn clk_tx_dac_inv_phase_ena(
        &mut self,
    ) -> crate::BitWriter<'_, ADC_DAC_INV_PHASE_CONF_SPEC> {
        <crate::BitWriter<'_, ADC_DAC_INV_PHASE_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - xxxx"]
    #[inline(always)]
    pub fn clk_pwdet_adc_inv_phase_ena(
        &mut self,
    ) -> crate::BitWriter<'_, ADC_DAC_INV_PHASE_CONF_SPEC> {
        <crate::BitWriter<'_, ADC_DAC_INV_PHASE_CONF_SPEC>>::new(self, 2)
    }
}
#[doc = "`ADC_DAC_INV_PHASE_CONF` register"]
pub struct ADC_DAC_INV_PHASE_CONF_SPEC;
unsafe impl crate::RegisterSpec for ADC_DAC_INV_PHASE_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
