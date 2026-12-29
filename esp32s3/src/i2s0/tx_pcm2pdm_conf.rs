#[doc = "Register `TX_PCM2PDM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_PCM2PDM_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "I2S TX PDM sigmadelta scale shift number: 0:/2 , 1:x1 , 2:x2 , 3: x4\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PDM_SCALE {
    #[doc = "0: Divide by 2 (right shift 1 bit)."]
    Div2 = 0,
    #[doc = "1: Multiply by 1 (no shift)."]
    Mul1 = 1,
    #[doc = "2: Multiply by 2 (left shift 1 bit)."]
    Mul2 = 2,
    #[doc = "3: Multiply by 4 (left shift 2 bits)."]
    Mul4 = 3,
}
impl From<PDM_SCALE> for u8 {
    #[inline(always)]
    fn from(variant: PDM_SCALE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PDM_SCALE {
    type Ux = u8;
}
impl crate::IsEnum for PDM_SCALE {}
impl crate::FieldReader<PDM_SCALE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PDM_SCALE {
        match self.bits {
            0 => PDM_SCALE::Div2,
            1 => PDM_SCALE::Mul1,
            2 => PDM_SCALE::Mul2,
            3 => PDM_SCALE::Mul4,
            _ => unreachable!(),
        }
    }
    #[doc = "Divide by 2 (right shift 1 bit)."]
    #[inline(always)]
    pub fn is_div2(&self) -> bool {
        *self == PDM_SCALE::Div2
    }
    #[doc = "Multiply by 1 (no shift)."]
    #[inline(always)]
    pub fn is_mul1(&self) -> bool {
        *self == PDM_SCALE::Mul1
    }
    #[doc = "Multiply by 2 (left shift 1 bit)."]
    #[inline(always)]
    pub fn is_mul2(&self) -> bool {
        *self == PDM_SCALE::Mul2
    }
    #[doc = "Multiply by 4 (left shift 2 bits)."]
    #[inline(always)]
    pub fn is_mul4(&self) -> bool {
        *self == PDM_SCALE::Mul4
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, PDM_SCALE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Divide by 2 (right shift 1 bit)."]
    #[inline(always)]
    pub fn div2(self) -> &'a mut REG::W {
        self.variant(PDM_SCALE::Div2)
    }
    #[doc = "Multiply by 1 (no shift)."]
    #[inline(always)]
    pub fn mul1(self) -> &'a mut REG::W {
        self.variant(PDM_SCALE::Mul1)
    }
    #[doc = "Multiply by 2 (left shift 1 bit)."]
    #[inline(always)]
    pub fn mul2(self) -> &'a mut REG::W {
        self.variant(PDM_SCALE::Mul2)
    }
    #[doc = "Multiply by 4 (left shift 2 bits)."]
    #[inline(always)]
    pub fn mul4(self) -> &'a mut REG::W {
        self.variant(PDM_SCALE::Mul4)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - I2S TX PDM bypass hp filter or not. The option has been removed."]
    #[inline(always)]
    pub fn tx_pdm_hp_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:4 - I2S TX PDM OSR2 value"]
    #[inline(always)]
    pub fn tx_pdm_sinc_osr2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x0f) as u8)
    }
    #[doc = "Bits 5:12 - I2S TX PDM prescale for sigmadelta"]
    #[inline(always)]
    pub fn tx_pdm_prescale(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0xff) as u8)
    }
    #[doc = "Bits 13:14 - I2S TX PDM sigmadelta scale shift number: 0:/2 , 1:x1 , 2:x2 , 3: x4"]
    #[inline(always)]
    pub fn tx_pdm_hp_in_shift(&self) -> crate::FieldReader<PDM_SCALE> {
        <crate::FieldReader<PDM_SCALE>>::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bits 15:16 - I2S TX PDM sigmadelta scale shift number: 0:/2 , 1:x1 , 2:x2 , 3: x4"]
    #[inline(always)]
    pub fn tx_pdm_lp_in_shift(&self) -> crate::FieldReader<PDM_SCALE> {
        <crate::FieldReader<PDM_SCALE>>::new(((self.bits >> 15) & 3) as u8)
    }
    #[doc = "Bits 17:18 - I2S TX PDM sigmadelta scale shift number: 0:/2 , 1:x1 , 2:x2 , 3: x4"]
    #[inline(always)]
    pub fn tx_pdm_sinc_in_shift(&self) -> crate::FieldReader<PDM_SCALE> {
        <crate::FieldReader<PDM_SCALE>>::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bits 19:20 - I2S TX PDM sigmadelta scale shift number: 0:/2 , 1:x1 , 2:x2 , 3: x4"]
    #[inline(always)]
    pub fn tx_pdm_sigmadelta_in_shift(&self) -> crate::FieldReader<PDM_SCALE> {
        <crate::FieldReader<PDM_SCALE>>::new(((self.bits >> 19) & 3) as u8)
    }
    #[doc = "Bit 21 - I2S TX PDM sigmadelta dither2 value"]
    #[inline(always)]
    pub fn tx_pdm_sigmadelta_dither2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - I2S TX PDM sigmadelta dither value"]
    #[inline(always)]
    pub fn tx_pdm_sigmadelta_dither(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - I2S TX PDM dac mode enable"]
    #[inline(always)]
    pub fn tx_pdm_dac_2out_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - I2S TX PDM dac 2channel enable"]
    #[inline(always)]
    pub fn tx_pdm_dac_mode_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - I2S TX PDM Converter enable"]
    #[inline(always)]
    pub fn pcm2pdm_conv_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - I2S TX PDM bypass hp filter or not. The option has been removed."]
    #[inline(always)]
    pub fn tx_pdm_hp_bypass(&mut self) -> crate::BitWriter<'_, TX_PCM2PDM_CONF_SPEC> {
        <crate::BitWriter<'_, TX_PCM2PDM_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:4 - I2S TX PDM OSR2 value"]
    #[inline(always)]
    pub fn tx_pdm_sinc_osr2(&mut self) -> crate::FieldWriter<'_, TX_PCM2PDM_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, TX_PCM2PDM_CONF_SPEC, 4>>::new(self, 1)
    }
    #[doc = "Bits 5:12 - I2S TX PDM prescale for sigmadelta"]
    #[inline(always)]
    pub fn tx_pdm_prescale(&mut self) -> crate::FieldWriter<'_, TX_PCM2PDM_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, TX_PCM2PDM_CONF_SPEC, 8>>::new(self, 5)
    }
    #[doc = "Bits 13:14 - I2S TX PDM sigmadelta scale shift number: 0:/2 , 1:x1 , 2:x2 , 3: x4"]
    #[inline(always)]
    pub fn tx_pdm_hp_in_shift(
        &mut self,
    ) -> crate::FieldWriter<'_, TX_PCM2PDM_CONF_SPEC, 2, PDM_SCALE, crate::Safe> {
        <crate::FieldWriter<'_, TX_PCM2PDM_CONF_SPEC, 2, PDM_SCALE, crate::Safe>>::new(self, 13)
    }
    #[doc = "Bits 15:16 - I2S TX PDM sigmadelta scale shift number: 0:/2 , 1:x1 , 2:x2 , 3: x4"]
    #[inline(always)]
    pub fn tx_pdm_lp_in_shift(
        &mut self,
    ) -> crate::FieldWriter<'_, TX_PCM2PDM_CONF_SPEC, 2, PDM_SCALE, crate::Safe> {
        <crate::FieldWriter<'_, TX_PCM2PDM_CONF_SPEC, 2, PDM_SCALE, crate::Safe>>::new(self, 15)
    }
    #[doc = "Bits 17:18 - I2S TX PDM sigmadelta scale shift number: 0:/2 , 1:x1 , 2:x2 , 3: x4"]
    #[inline(always)]
    pub fn tx_pdm_sinc_in_shift(
        &mut self,
    ) -> crate::FieldWriter<'_, TX_PCM2PDM_CONF_SPEC, 2, PDM_SCALE, crate::Safe> {
        <crate::FieldWriter<'_, TX_PCM2PDM_CONF_SPEC, 2, PDM_SCALE, crate::Safe>>::new(self, 17)
    }
    #[doc = "Bits 19:20 - I2S TX PDM sigmadelta scale shift number: 0:/2 , 1:x1 , 2:x2 , 3: x4"]
    #[inline(always)]
    pub fn tx_pdm_sigmadelta_in_shift(
        &mut self,
    ) -> crate::FieldWriter<'_, TX_PCM2PDM_CONF_SPEC, 2, PDM_SCALE, crate::Safe> {
        <crate::FieldWriter<'_, TX_PCM2PDM_CONF_SPEC, 2, PDM_SCALE, crate::Safe>>::new(self, 19)
    }
    #[doc = "Bit 21 - I2S TX PDM sigmadelta dither2 value"]
    #[inline(always)]
    pub fn tx_pdm_sigmadelta_dither2(&mut self) -> crate::BitWriter<'_, TX_PCM2PDM_CONF_SPEC> {
        <crate::BitWriter<'_, TX_PCM2PDM_CONF_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - I2S TX PDM sigmadelta dither value"]
    #[inline(always)]
    pub fn tx_pdm_sigmadelta_dither(&mut self) -> crate::BitWriter<'_, TX_PCM2PDM_CONF_SPEC> {
        <crate::BitWriter<'_, TX_PCM2PDM_CONF_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - I2S TX PDM dac mode enable"]
    #[inline(always)]
    pub fn tx_pdm_dac_2out_en(&mut self) -> crate::BitWriter<'_, TX_PCM2PDM_CONF_SPEC> {
        <crate::BitWriter<'_, TX_PCM2PDM_CONF_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - I2S TX PDM dac 2channel enable"]
    #[inline(always)]
    pub fn tx_pdm_dac_mode_en(&mut self) -> crate::BitWriter<'_, TX_PCM2PDM_CONF_SPEC> {
        <crate::BitWriter<'_, TX_PCM2PDM_CONF_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - I2S TX PDM Converter enable"]
    #[inline(always)]
    pub fn pcm2pdm_conv_en(&mut self) -> crate::BitWriter<'_, TX_PCM2PDM_CONF_SPEC> {
        <crate::BitWriter<'_, TX_PCM2PDM_CONF_SPEC>>::new(self, 25)
    }
}
#[doc = "`TX_PCM2PDM_CONF` register"]
pub struct TX_PCM2PDM_CONF_SPEC;
unsafe impl crate::RegisterSpec for TX_PCM2PDM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x004a_a004;
}
