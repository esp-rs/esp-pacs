#[doc = "Register `THRES_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `THRES_CTRL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "1: ADC_DATA > = threshold, generate interrupt. 0: ADC_DATA < threshold, generate interrupt.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum THRES_MODE {
    #[doc = "0: Generate interrupt when ADC data is less than threshold."]
    LessThan       = 0,
    #[doc = "1: Generate interrupt when ADC data is greater than or equal to threshold."]
    GreaterOrEqual = 1,
}
impl From<THRES_MODE> for bool {
    #[inline(always)]
    fn from(variant: THRES_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<THRES_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> THRES_MODE {
        match self.bits {
            false => THRES_MODE::LessThan,
            true => THRES_MODE::GreaterOrEqual,
        }
    }
    #[doc = "Generate interrupt when ADC data is less than threshold."]
    #[inline(always)]
    pub fn is_less_than(&self) -> bool {
        *self == THRES_MODE::LessThan
    }
    #[doc = "Generate interrupt when ADC data is greater than or equal to threshold."]
    #[inline(always)]
    pub fn is_greater_or_equal(&self) -> bool {
        *self == THRES_MODE::GreaterOrEqual
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, THRES_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Generate interrupt when ADC data is less than threshold."]
    #[inline(always)]
    pub fn less_than(self) -> &'a mut REG::W {
        self.variant(THRES_MODE::LessThan)
    }
    #[doc = "Generate interrupt when ADC data is greater than or equal to threshold."]
    #[inline(always)]
    pub fn greater_or_equal(self) -> &'a mut REG::W {
        self.variant(THRES_MODE::GreaterOrEqual)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Clock gate enable."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - 1: ADC_DATA > = threshold, generate interrupt. 0: ADC_DATA < threshold, generate interrupt."]
    #[inline(always)]
    pub fn adc2_thres_mode(&self) -> crate::BitReader<THRES_MODE> {
        <crate::BitReader<THRES_MODE>>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - 1: ADC_DATA > = threshold, generate interrupt. 0: ADC_DATA < threshold, generate interrupt."]
    #[inline(always)]
    pub fn adc1_thres_mode(&self) -> crate::BitReader<THRES_MODE> {
        <crate::BitReader<THRES_MODE>>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:16 - ADC2 threshold."]
    #[inline(always)]
    pub fn adc2_thres(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 4) & 0x1fff) as u16)
    }
    #[doc = "Bits 17:29 - ADC1 threshold."]
    #[inline(always)]
    pub fn adc1_thres(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 17) & 0x1fff) as u16)
    }
    #[doc = "Bit 30 - Enable ADC2 threshold monitor."]
    #[inline(always)]
    pub fn adc2_thres_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Enable ADC1 threshold monitor."]
    #[inline(always)]
    pub fn adc1_thres_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Clock gate enable."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, THRES_CTRL_SPEC> {
        <crate::BitWriter<'_, THRES_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 2 - 1: ADC_DATA > = threshold, generate interrupt. 0: ADC_DATA < threshold, generate interrupt."]
    #[inline(always)]
    pub fn adc2_thres_mode(&mut self) -> crate::BitWriter<'_, THRES_CTRL_SPEC, THRES_MODE> {
        <crate::BitWriter<'_, THRES_CTRL_SPEC, THRES_MODE>>::new(self, 2)
    }
    #[doc = "Bit 3 - 1: ADC_DATA > = threshold, generate interrupt. 0: ADC_DATA < threshold, generate interrupt."]
    #[inline(always)]
    pub fn adc1_thres_mode(&mut self) -> crate::BitWriter<'_, THRES_CTRL_SPEC, THRES_MODE> {
        <crate::BitWriter<'_, THRES_CTRL_SPEC, THRES_MODE>>::new(self, 3)
    }
    #[doc = "Bits 4:16 - ADC2 threshold."]
    #[inline(always)]
    pub fn adc2_thres(&mut self) -> crate::FieldWriter<'_, THRES_CTRL_SPEC, 13, u16> {
        <crate::FieldWriter<'_, THRES_CTRL_SPEC, 13, u16>>::new(self, 4)
    }
    #[doc = "Bits 17:29 - ADC1 threshold."]
    #[inline(always)]
    pub fn adc1_thres(&mut self) -> crate::FieldWriter<'_, THRES_CTRL_SPEC, 13, u16> {
        <crate::FieldWriter<'_, THRES_CTRL_SPEC, 13, u16>>::new(self, 17)
    }
    #[doc = "Bit 30 - Enable ADC2 threshold monitor."]
    #[inline(always)]
    pub fn adc2_thres_en(&mut self) -> crate::BitWriter<'_, THRES_CTRL_SPEC> {
        <crate::BitWriter<'_, THRES_CTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Enable ADC1 threshold monitor."]
    #[inline(always)]
    pub fn adc1_thres_en(&mut self) -> crate::BitWriter<'_, THRES_CTRL_SPEC> {
        <crate::BitWriter<'_, THRES_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`THRES_CTRL` register"]
pub struct THRES_CTRL_SPEC;
unsafe impl crate::RegisterSpec for THRES_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
