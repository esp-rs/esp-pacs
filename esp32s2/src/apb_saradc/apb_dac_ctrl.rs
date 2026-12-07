#[doc = "Register `APB_DAC_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `APB_DAC_CTRL` writer"]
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
    #[doc = "Bits 0:11 - Set DAC timer target."]
    #[inline(always)]
    pub fn timer_target(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bit 12 - Enable read dac data."]
    #[inline(always)]
    pub fn timer_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Enable DAC alter mode."]
    #[inline(always)]
    pub fn alter_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Enable DMA_DAC."]
    #[inline(always)]
    pub fn trans(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Reset DIG DAC FIFO."]
    #[inline(always)]
    pub fn reset_fifo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Reset DIG DAC by software."]
    #[inline(always)]
    pub fn rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - Set DAC timer target."]
    #[inline(always)]
    pub fn timer_target(&mut self) -> crate::FieldWriter<'_, APB_DAC_CTRL_SPEC, 12, u16> {
        <crate::FieldWriter<'_, APB_DAC_CTRL_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bit 12 - Enable read dac data."]
    #[inline(always)]
    pub fn timer_en(&mut self) -> crate::BitWriter<'_, APB_DAC_CTRL_SPEC> {
        <crate::BitWriter<'_, APB_DAC_CTRL_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Enable DAC alter mode."]
    #[inline(always)]
    pub fn alter_mode(&mut self) -> crate::BitWriter<'_, APB_DAC_CTRL_SPEC> {
        <crate::BitWriter<'_, APB_DAC_CTRL_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Enable DMA_DAC."]
    #[inline(always)]
    pub fn trans(&mut self) -> crate::BitWriter<'_, APB_DAC_CTRL_SPEC> {
        <crate::BitWriter<'_, APB_DAC_CTRL_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Reset DIG DAC FIFO."]
    #[inline(always)]
    pub fn reset_fifo(&mut self) -> crate::BitWriter<'_, APB_DAC_CTRL_SPEC> {
        <crate::BitWriter<'_, APB_DAC_CTRL_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Reset DIG DAC by software."]
    #[inline(always)]
    pub fn rst(&mut self) -> crate::BitWriter<'_, APB_DAC_CTRL_SPEC> {
        <crate::BitWriter<'_, APB_DAC_CTRL_SPEC>>::new(self, 16)
    }
}
#[doc = "`APB_DAC_CTRL` register"]
pub struct APB_DAC_CTRL_SPEC;
unsafe impl crate::RegisterSpec for APB_DAC_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2064;
}
