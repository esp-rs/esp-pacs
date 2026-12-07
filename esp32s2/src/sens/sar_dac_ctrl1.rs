#[doc = "Register `SAR_DAC_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_DAC_CTRL1` writer"]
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
    #[doc = "Bits 0:15 - Frequency step for CW generator can be used to adjust the frequency."]
    #[inline(always)]
    pub fn sw_fstep(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16 - 0: disable CW generator. 1: enable CW generator."]
    #[inline(always)]
    pub fn sw_tone_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:21"]
    #[inline(always)]
    pub fn debug_bit_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x1f) as u8)
    }
    #[doc = "Bit 22 - 0: DAC1 and DAC2 do not use DMA. 1: DAC1 and DAC2 use DMA."]
    #[inline(always)]
    pub fn dac_dig_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - 1: force PDAC_CLK to low"]
    #[inline(always)]
    pub fn dac_clk_force_low(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - 1: force PDAC_CLK to high"]
    #[inline(always)]
    pub fn dac_clk_force_high(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - 1: invert PDAC_CLK."]
    #[inline(always)]
    pub fn dac_clk_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Reset DAC by software."]
    #[inline(always)]
    pub fn dac_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - DAC clock gate enable bit."]
    #[inline(always)]
    pub fn dac_clkgate_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Frequency step for CW generator can be used to adjust the frequency."]
    #[inline(always)]
    pub fn sw_fstep(&mut self) -> crate::FieldWriter<'_, SAR_DAC_CTRL1_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SAR_DAC_CTRL1_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bit 16 - 0: disable CW generator. 1: enable CW generator."]
    #[inline(always)]
    pub fn sw_tone_en(&mut self) -> crate::BitWriter<'_, SAR_DAC_CTRL1_SPEC> {
        <crate::BitWriter<'_, SAR_DAC_CTRL1_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:21"]
    #[inline(always)]
    pub fn debug_bit_sel(&mut self) -> crate::FieldWriter<'_, SAR_DAC_CTRL1_SPEC, 5> {
        <crate::FieldWriter<'_, SAR_DAC_CTRL1_SPEC, 5>>::new(self, 17)
    }
    #[doc = "Bit 22 - 0: DAC1 and DAC2 do not use DMA. 1: DAC1 and DAC2 use DMA."]
    #[inline(always)]
    pub fn dac_dig_force(&mut self) -> crate::BitWriter<'_, SAR_DAC_CTRL1_SPEC> {
        <crate::BitWriter<'_, SAR_DAC_CTRL1_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - 1: force PDAC_CLK to low"]
    #[inline(always)]
    pub fn dac_clk_force_low(&mut self) -> crate::BitWriter<'_, SAR_DAC_CTRL1_SPEC> {
        <crate::BitWriter<'_, SAR_DAC_CTRL1_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - 1: force PDAC_CLK to high"]
    #[inline(always)]
    pub fn dac_clk_force_high(&mut self) -> crate::BitWriter<'_, SAR_DAC_CTRL1_SPEC> {
        <crate::BitWriter<'_, SAR_DAC_CTRL1_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - 1: invert PDAC_CLK."]
    #[inline(always)]
    pub fn dac_clk_inv(&mut self) -> crate::BitWriter<'_, SAR_DAC_CTRL1_SPEC> {
        <crate::BitWriter<'_, SAR_DAC_CTRL1_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Reset DAC by software."]
    #[inline(always)]
    pub fn dac_reset(&mut self) -> crate::BitWriter<'_, SAR_DAC_CTRL1_SPEC> {
        <crate::BitWriter<'_, SAR_DAC_CTRL1_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - DAC clock gate enable bit."]
    #[inline(always)]
    pub fn dac_clkgate_en(&mut self) -> crate::BitWriter<'_, SAR_DAC_CTRL1_SPEC> {
        <crate::BitWriter<'_, SAR_DAC_CTRL1_SPEC>>::new(self, 27)
    }
}
#[doc = "`SAR_DAC_CTRL1` register"]
pub struct SAR_DAC_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for SAR_DAC_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
