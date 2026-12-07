#[doc = "Register `DMA_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMA_CONF` writer"]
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
    #[doc = "Bits 0:15 - Generate dma_in_suc_eof when sample cnt = spi_eof_num."]
    #[inline(always)]
    pub fn adc_eof_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 30 - Reset DIG ADC CTRL status."]
    #[inline(always)]
    pub fn adc_reset_fsm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Set this bit, DIG ADC CTRL uses SPI DMA."]
    #[inline(always)]
    pub fn adc_trans(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:15 - Generate dma_in_suc_eof when sample cnt = spi_eof_num."]
    #[inline(always)]
    pub fn adc_eof_num(&mut self) -> crate::FieldWriter<'_, DMA_CONF_SPEC, 16, u16> {
        <crate::FieldWriter<'_, DMA_CONF_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bit 30 - Reset DIG ADC CTRL status."]
    #[inline(always)]
    pub fn adc_reset_fsm(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Set this bit, DIG ADC CTRL uses SPI DMA."]
    #[inline(always)]
    pub fn adc_trans(&mut self) -> crate::BitWriter<'_, DMA_CONF_SPEC> {
        <crate::BitWriter<'_, DMA_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`DMA_CONF` register"]
pub struct DMA_CONF_SPEC;
unsafe impl crate::RegisterSpec for DMA_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xff;
}
