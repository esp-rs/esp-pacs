#[doc = "Register `PDM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PDM_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PDM_SCALE {
    #[doc = "0: Divide by 2."]
    Div2 = 0,
    #[doc = "1: Multiply by 1."]
    Mul1 = 1,
    #[doc = "2: Multiply by 2."]
    Mul2 = 2,
    #[doc = "3: Multiply by 4."]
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
    #[doc = "Divide by 2."]
    #[inline(always)]
    pub fn is_div2(&self) -> bool {
        *self == PDM_SCALE::Div2
    }
    #[doc = "Multiply by 1."]
    #[inline(always)]
    pub fn is_mul1(&self) -> bool {
        *self == PDM_SCALE::Mul1
    }
    #[doc = "Multiply by 2."]
    #[inline(always)]
    pub fn is_mul2(&self) -> bool {
        *self == PDM_SCALE::Mul2
    }
    #[doc = "Multiply by 4."]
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
    #[doc = "Divide by 2."]
    #[inline(always)]
    pub fn div2(self) -> &'a mut REG::W {
        self.variant(PDM_SCALE::Div2)
    }
    #[doc = "Multiply by 1."]
    #[inline(always)]
    pub fn mul1(self) -> &'a mut REG::W {
        self.variant(PDM_SCALE::Mul1)
    }
    #[doc = "Multiply by 2."]
    #[inline(always)]
    pub fn mul2(self) -> &'a mut REG::W {
        self.variant(PDM_SCALE::Mul2)
    }
    #[doc = "Multiply by 4."]
    #[inline(always)]
    pub fn mul4(self) -> &'a mut REG::W {
        self.variant(PDM_SCALE::Mul4)
    }
}
#[doc = "\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RX_PDM_SINC_DSR_16_EN {
    #[doc = "0: Downsampling rate 64 (8S)."]
    Dsr64  = 0,
    #[doc = "1: Downsampling rate 128 (16S)."]
    Dsr128 = 1,
}
impl From<RX_PDM_SINC_DSR_16_EN> for bool {
    #[inline(always)]
    fn from(variant: RX_PDM_SINC_DSR_16_EN) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<RX_PDM_SINC_DSR_16_EN> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> RX_PDM_SINC_DSR_16_EN {
        match self.bits {
            false => RX_PDM_SINC_DSR_16_EN::Dsr64,
            true => RX_PDM_SINC_DSR_16_EN::Dsr128,
        }
    }
    #[doc = "Downsampling rate 64 (8S)."]
    #[inline(always)]
    pub fn is_dsr64(&self) -> bool {
        *self == RX_PDM_SINC_DSR_16_EN::Dsr64
    }
    #[doc = "Downsampling rate 128 (16S)."]
    #[inline(always)]
    pub fn is_dsr128(&self) -> bool {
        *self == RX_PDM_SINC_DSR_16_EN::Dsr128
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, RX_PDM_SINC_DSR_16_EN>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Downsampling rate 64 (8S)."]
    #[inline(always)]
    pub fn dsr64(self) -> &'a mut REG::W {
        self.variant(RX_PDM_SINC_DSR_16_EN::Dsr64)
    }
    #[doc = "Downsampling rate 128 (16S)."]
    #[inline(always)]
    pub fn dsr128(self) -> &'a mut REG::W {
        self.variant(RX_PDM_SINC_DSR_16_EN::Dsr128)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn tx_pdm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn rx_pdm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pcm2pdm_conv_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pdm2pcm_conv_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn tx_pdm_sinc_osr2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn tx_pdm_prescale(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:17"]
    #[inline(always)]
    pub fn tx_pdm_hp_in_shift(&self) -> crate::FieldReader<PDM_SCALE> {
        <crate::FieldReader<PDM_SCALE>>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn tx_pdm_lp_in_shift(&self) -> crate::FieldReader<PDM_SCALE> {
        <crate::FieldReader<PDM_SCALE>>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21"]
    #[inline(always)]
    pub fn tx_pdm_sinc_in_shift(&self) -> crate::FieldReader<PDM_SCALE> {
        <crate::FieldReader<PDM_SCALE>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:23"]
    #[inline(always)]
    pub fn tx_pdm_sigmadelta_in_shift(&self) -> crate::FieldReader<PDM_SCALE> {
        <crate::FieldReader<PDM_SCALE>>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn rx_pdm_sinc_dsr_16_en(&self) -> crate::BitReader<RX_PDM_SINC_DSR_16_EN> {
        <crate::BitReader<RX_PDM_SINC_DSR_16_EN>>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn tx_pdm_hp_bypass(&self) -> crate::BitReader {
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn tx_pdm_en(&mut self) -> crate::BitWriter<'_, PDM_CONF_SPEC> {
        <crate::BitWriter<'_, PDM_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn rx_pdm_en(&mut self) -> crate::BitWriter<'_, PDM_CONF_SPEC> {
        <crate::BitWriter<'_, PDM_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pcm2pdm_conv_en(&mut self) -> crate::BitWriter<'_, PDM_CONF_SPEC> {
        <crate::BitWriter<'_, PDM_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pdm2pcm_conv_en(&mut self) -> crate::BitWriter<'_, PDM_CONF_SPEC> {
        <crate::BitWriter<'_, PDM_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn tx_pdm_sinc_osr2(&mut self) -> crate::FieldWriter<'_, PDM_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, PDM_CONF_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn tx_pdm_prescale(&mut self) -> crate::FieldWriter<'_, PDM_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, PDM_CONF_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:17"]
    #[inline(always)]
    pub fn tx_pdm_hp_in_shift(
        &mut self,
    ) -> crate::FieldWriter<'_, PDM_CONF_SPEC, 2, PDM_SCALE, crate::Safe> {
        <crate::FieldWriter<'_, PDM_CONF_SPEC, 2, PDM_SCALE, crate::Safe>>::new(self, 16)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn tx_pdm_lp_in_shift(
        &mut self,
    ) -> crate::FieldWriter<'_, PDM_CONF_SPEC, 2, PDM_SCALE, crate::Safe> {
        <crate::FieldWriter<'_, PDM_CONF_SPEC, 2, PDM_SCALE, crate::Safe>>::new(self, 18)
    }
    #[doc = "Bits 20:21"]
    #[inline(always)]
    pub fn tx_pdm_sinc_in_shift(
        &mut self,
    ) -> crate::FieldWriter<'_, PDM_CONF_SPEC, 2, PDM_SCALE, crate::Safe> {
        <crate::FieldWriter<'_, PDM_CONF_SPEC, 2, PDM_SCALE, crate::Safe>>::new(self, 20)
    }
    #[doc = "Bits 22:23"]
    #[inline(always)]
    pub fn tx_pdm_sigmadelta_in_shift(
        &mut self,
    ) -> crate::FieldWriter<'_, PDM_CONF_SPEC, 2, PDM_SCALE, crate::Safe> {
        <crate::FieldWriter<'_, PDM_CONF_SPEC, 2, PDM_SCALE, crate::Safe>>::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn rx_pdm_sinc_dsr_16_en(
        &mut self,
    ) -> crate::BitWriter<'_, PDM_CONF_SPEC, RX_PDM_SINC_DSR_16_EN> {
        <crate::BitWriter<'_, PDM_CONF_SPEC, RX_PDM_SINC_DSR_16_EN>>::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn tx_pdm_hp_bypass(&mut self) -> crate::BitWriter<'_, PDM_CONF_SPEC> {
        <crate::BitWriter<'_, PDM_CONF_SPEC>>::new(self, 25)
    }
}
#[doc = "`PDM_CONF` register"]
pub struct PDM_CONF_SPEC;
unsafe impl crate::RegisterSpec for PDM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0155_0020;
}
