#[doc = "Register `RX_PDM2PCM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_PDM2PCM_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configure the down sampling rate of PDM RX filter group1 module. 1: The down sampling rate is 128. 0: down sampling rate is 64.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PDM_DSR {
    #[doc = "0: Down sampling rate is 64."]
    Dsr64  = 0,
    #[doc = "1: Down sampling rate is 128."]
    Dsr128 = 1,
}
impl From<PDM_DSR> for bool {
    #[inline(always)]
    fn from(variant: PDM_DSR) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<PDM_DSR> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PDM_DSR {
        match self.bits {
            false => PDM_DSR::Dsr64,
            true => PDM_DSR::Dsr128,
        }
    }
    #[doc = "Down sampling rate is 64."]
    #[inline(always)]
    pub fn is_dsr64(&self) -> bool {
        *self == PDM_DSR::Dsr64
    }
    #[doc = "Down sampling rate is 128."]
    #[inline(always)]
    pub fn is_dsr128(&self) -> bool {
        *self == PDM_DSR::Dsr128
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, PDM_DSR>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Down sampling rate is 64."]
    #[inline(always)]
    pub fn dsr64(self) -> &'a mut REG::W {
        self.variant(PDM_DSR::Dsr64)
    }
    #[doc = "Down sampling rate is 128."]
    #[inline(always)]
    pub fn dsr128(self) -> &'a mut REG::W {
        self.variant(PDM_DSR::Dsr128)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 19 - 1: Enable PDM2PCM RX mode. 0: DIsable."]
    #[inline(always)]
    pub fn rx_pdm2pcm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Configure the down sampling rate of PDM RX filter group1 module. 1: The down sampling rate is 128. 0: down sampling rate is 64."]
    #[inline(always)]
    pub fn rx_pdm_sinc_dsr_16_en(&self) -> crate::BitReader<PDM_DSR> {
        <crate::BitReader<PDM_DSR>>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:24 - Configure PDM RX amplify number."]
    #[inline(always)]
    pub fn rx_pdm2pcm_amplify_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 0x0f) as u8)
    }
    #[doc = "Bit 25 - I2S PDM RX bypass hp filter or not."]
    #[inline(always)]
    pub fn rx_pdm_hp_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:28 - The fourth parameter of PDM RX IIR_HP filter stage 2 is (504 + LP_I2S_RX_IIR_HP_MULT12_5\\[2:0\\])"]
    #[inline(always)]
    pub fn rx_iir_hp_mult12_5(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 7) as u8)
    }
    #[doc = "Bits 29:31 - The fourth parameter of PDM RX IIR_HP filter stage 1 is (504 + LP_I2S_RX_IIR_HP_MULT12_0\\[2:0\\])"]
    #[inline(always)]
    pub fn rx_iir_hp_mult12_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 19 - 1: Enable PDM2PCM RX mode. 0: DIsable."]
    #[inline(always)]
    pub fn rx_pdm2pcm_en(&mut self) -> crate::BitWriter<'_, RX_PDM2PCM_CONF_SPEC> {
        <crate::BitWriter<'_, RX_PDM2PCM_CONF_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Configure the down sampling rate of PDM RX filter group1 module. 1: The down sampling rate is 128. 0: down sampling rate is 64."]
    #[inline(always)]
    pub fn rx_pdm_sinc_dsr_16_en(&mut self) -> crate::BitWriter<'_, RX_PDM2PCM_CONF_SPEC, PDM_DSR> {
        <crate::BitWriter<'_, RX_PDM2PCM_CONF_SPEC, PDM_DSR>>::new(self, 20)
    }
    #[doc = "Bits 21:24 - Configure PDM RX amplify number."]
    #[inline(always)]
    pub fn rx_pdm2pcm_amplify_num(&mut self) -> crate::FieldWriter<'_, RX_PDM2PCM_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, RX_PDM2PCM_CONF_SPEC, 4>>::new(self, 21)
    }
    #[doc = "Bit 25 - I2S PDM RX bypass hp filter or not."]
    #[inline(always)]
    pub fn rx_pdm_hp_bypass(&mut self) -> crate::BitWriter<'_, RX_PDM2PCM_CONF_SPEC> {
        <crate::BitWriter<'_, RX_PDM2PCM_CONF_SPEC>>::new(self, 25)
    }
    #[doc = "Bits 26:28 - The fourth parameter of PDM RX IIR_HP filter stage 2 is (504 + LP_I2S_RX_IIR_HP_MULT12_5\\[2:0\\])"]
    #[inline(always)]
    pub fn rx_iir_hp_mult12_5(&mut self) -> crate::FieldWriter<'_, RX_PDM2PCM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, RX_PDM2PCM_CONF_SPEC, 3>>::new(self, 26)
    }
    #[doc = "Bits 29:31 - The fourth parameter of PDM RX IIR_HP filter stage 1 is (504 + LP_I2S_RX_IIR_HP_MULT12_0\\[2:0\\])"]
    #[inline(always)]
    pub fn rx_iir_hp_mult12_0(&mut self) -> crate::FieldWriter<'_, RX_PDM2PCM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, RX_PDM2PCM_CONF_SPEC, 3>>::new(self, 29)
    }
}
#[doc = "`RX_PDM2PCM_CONF` register"]
pub struct RX_PDM2PCM_CONF_SPEC;
unsafe impl crate::RegisterSpec for RX_PDM2PCM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xf820_0000;
}
