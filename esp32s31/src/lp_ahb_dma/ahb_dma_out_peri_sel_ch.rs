#[doc = "Register `AHB_DMA_OUT_PERI_SEL_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AHB_DMA_OUT_PERI_SEL_CH%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the peripheral connected to TX channel %s.\\\\ 0: ADC\\\\ 1: DAC\\\\ 2~15: DUMMY \\\\\n\nValue on reset: 63"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PERI_SEL {
    #[doc = "0: ADC."]
    Adc  = 0,
    #[doc = "1: DAC."]
    Dac  = 1,
    #[doc = "63: No peripheral connected (disconnected / reset default)."]
    None = 63,
}
impl From<PERI_SEL> for u8 {
    #[inline(always)]
    fn from(variant: PERI_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PERI_SEL {
    type Ux = u8;
}
impl crate::IsEnum for PERI_SEL {}
impl crate::FieldReader<PERI_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<PERI_SEL> {
        match self.bits {
            0 => Some(PERI_SEL::Adc),
            1 => Some(PERI_SEL::Dac),
            63 => Some(PERI_SEL::None),
            _ => None,
        }
    }
    #[doc = "ADC."]
    #[inline(always)]
    pub fn is_adc(&self) -> bool {
        *self == PERI_SEL::Adc
    }
    #[doc = "DAC."]
    #[inline(always)]
    pub fn is_dac(&self) -> bool {
        *self == PERI_SEL::Dac
    }
    #[doc = "No peripheral connected (disconnected / reset default)."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == PERI_SEL::None
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 6, PERI_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "ADC."]
    #[inline(always)]
    pub fn adc(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::Adc)
    }
    #[doc = "DAC."]
    #[inline(always)]
    pub fn dac(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::Dac)
    }
    #[doc = "No peripheral connected (disconnected / reset default)."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(PERI_SEL::None)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:5 - Configures the peripheral connected to TX channel %s.\\\\ 0: ADC\\\\ 1: DAC\\\\ 2~15: DUMMY \\\\"]
    #[inline(always)]
    pub fn ahb_dma_peri_out_sel_ch(&self) -> crate::FieldReader<PERI_SEL> {
        <crate::FieldReader<PERI_SEL>>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - Configures the peripheral connected to TX channel %s.\\\\ 0: ADC\\\\ 1: DAC\\\\ 2~15: DUMMY \\\\"]
    #[inline(always)]
    pub fn ahb_dma_peri_out_sel_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, AHB_DMA_OUT_PERI_SEL_CH_SPEC, 6, PERI_SEL> {
        <crate::FieldWriter<'_, AHB_DMA_OUT_PERI_SEL_CH_SPEC, 6, PERI_SEL>>::new(self, 0)
    }
}
#[doc = "`AHB_DMA_OUT_PERI_SEL_CH%s` register"]
pub struct AHB_DMA_OUT_PERI_SEL_CH_SPEC;
unsafe impl crate::RegisterSpec for AHB_DMA_OUT_PERI_SEL_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3f;
}
