#[doc = "Register `TX_PCM2PDM_CONF1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_PCM2PDM_CONF1` writer"]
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
    #[doc = "Bits 0:9 - I2S TX PDM Fp"]
    #[inline(always)]
    pub fn tx_pdm_fp(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:19 - I2S TX PDM Fs"]
    #[inline(always)]
    pub fn tx_pdm_fs(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 10) & 0x03ff) as u16)
    }
    #[doc = "Bits 20:22 - The fourth parameter of PDM TX IIR_HP filter stage 2 is (504 + I2S_TX_IIR_HP_MULT12_5\\[2:0\\])"]
    #[inline(always)]
    pub fn tx_iir_hp_mult12_5(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bits 23:25 - The fourth parameter of PDM TX IIR_HP filter stage 1 is (504 + I2S_TX_IIR_HP_MULT12_0\\[2:0\\])"]
    #[inline(always)]
    pub fn tx_iir_hp_mult12_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - I2S TX PDM Fp"]
    #[inline(always)]
    pub fn tx_pdm_fp(&mut self) -> crate::FieldWriter<'_, TX_PCM2PDM_CONF1_SPEC, 10, u16> {
        <crate::FieldWriter<'_, TX_PCM2PDM_CONF1_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bits 10:19 - I2S TX PDM Fs"]
    #[inline(always)]
    pub fn tx_pdm_fs(&mut self) -> crate::FieldWriter<'_, TX_PCM2PDM_CONF1_SPEC, 10, u16> {
        <crate::FieldWriter<'_, TX_PCM2PDM_CONF1_SPEC, 10, u16>>::new(self, 10)
    }
    #[doc = "Bits 20:22 - The fourth parameter of PDM TX IIR_HP filter stage 2 is (504 + I2S_TX_IIR_HP_MULT12_5\\[2:0\\])"]
    #[inline(always)]
    pub fn tx_iir_hp_mult12_5(&mut self) -> crate::FieldWriter<'_, TX_PCM2PDM_CONF1_SPEC, 3> {
        <crate::FieldWriter<'_, TX_PCM2PDM_CONF1_SPEC, 3>>::new(self, 20)
    }
    #[doc = "Bits 23:25 - The fourth parameter of PDM TX IIR_HP filter stage 1 is (504 + I2S_TX_IIR_HP_MULT12_0\\[2:0\\])"]
    #[inline(always)]
    pub fn tx_iir_hp_mult12_0(&mut self) -> crate::FieldWriter<'_, TX_PCM2PDM_CONF1_SPEC, 3> {
        <crate::FieldWriter<'_, TX_PCM2PDM_CONF1_SPEC, 3>>::new(self, 23)
    }
}
#[doc = "`TX_PCM2PDM_CONF1` register"]
pub struct TX_PCM2PDM_CONF1_SPEC;
unsafe impl crate::RegisterSpec for TX_PCM2PDM_CONF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03f7_83c0;
}
