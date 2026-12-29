#[doc = "Register `APB_SARADC_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `APB_SARADC_CTRL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "0: single mode 1: double mode 2: alternate mode\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SARADC_WORK_MODE {
    #[doc = "0: Single mode (one SAR ADC)."]
    Single    = 0,
    #[doc = "1: Double mode (both SAR ADCs simultaneously)."]
    Double    = 1,
    #[doc = "2: Alternate mode (SAR ADCs alternate)."]
    Alternate = 2,
}
impl From<SARADC_WORK_MODE> for u8 {
    #[inline(always)]
    fn from(variant: SARADC_WORK_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SARADC_WORK_MODE {
    type Ux = u8;
}
impl crate::IsEnum for SARADC_WORK_MODE {}
impl crate::FieldReader<SARADC_WORK_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SARADC_WORK_MODE> {
        match self.bits {
            0 => Some(SARADC_WORK_MODE::Single),
            1 => Some(SARADC_WORK_MODE::Double),
            2 => Some(SARADC_WORK_MODE::Alternate),
            _ => None,
        }
    }
    #[doc = "Single mode (one SAR ADC)."]
    #[inline(always)]
    pub fn is_single(&self) -> bool {
        *self == SARADC_WORK_MODE::Single
    }
    #[doc = "Double mode (both SAR ADCs simultaneously)."]
    #[inline(always)]
    pub fn is_double(&self) -> bool {
        *self == SARADC_WORK_MODE::Double
    }
    #[doc = "Alternate mode (SAR ADCs alternate)."]
    #[inline(always)]
    pub fn is_alternate(&self) -> bool {
        *self == SARADC_WORK_MODE::Alternate
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SARADC_WORK_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Single mode (one SAR ADC)."]
    #[inline(always)]
    pub fn single(self) -> &'a mut REG::W {
        self.variant(SARADC_WORK_MODE::Single)
    }
    #[doc = "Double mode (both SAR ADCs simultaneously)."]
    #[inline(always)]
    pub fn double(self) -> &'a mut REG::W {
        self.variant(SARADC_WORK_MODE::Double)
    }
    #[doc = "Alternate mode (SAR ADCs alternate)."]
    #[inline(always)]
    pub fn alternate(self) -> &'a mut REG::W {
        self.variant(SARADC_WORK_MODE::Alternate)
    }
}
#[doc = "0: SAR1 1: SAR2 only work for single SAR mode\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SARADC_SAR_SEL {
    #[doc = "0: Select SAR ADC1."]
    Sar1 = 0,
    #[doc = "1: Select SAR ADC2."]
    Sar2 = 1,
}
impl From<SARADC_SAR_SEL> for bool {
    #[inline(always)]
    fn from(variant: SARADC_SAR_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<SARADC_SAR_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SARADC_SAR_SEL {
        match self.bits {
            false => SARADC_SAR_SEL::Sar1,
            true => SARADC_SAR_SEL::Sar2,
        }
    }
    #[doc = "Select SAR ADC1."]
    #[inline(always)]
    pub fn is_sar1(&self) -> bool {
        *self == SARADC_SAR_SEL::Sar1
    }
    #[doc = "Select SAR ADC2."]
    #[inline(always)]
    pub fn is_sar2(&self) -> bool {
        *self == SARADC_SAR_SEL::Sar2
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, SARADC_SAR_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Select SAR ADC1."]
    #[inline(always)]
    pub fn sar1(self) -> &'a mut REG::W {
        self.variant(SARADC_SAR_SEL::Sar1)
    }
    #[doc = "Select SAR ADC2."]
    #[inline(always)]
    pub fn sar2(self) -> &'a mut REG::W {
        self.variant(SARADC_SAR_SEL::Sar2)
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
    pub fn saradc_start_force(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn saradc_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - 1: SAR ADC2 is controlled by DIG ADC2 CTRL 0: SAR ADC2 is controlled by PWDET CTRL"]
    #[inline(always)]
    pub fn saradc_sar2_mux(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4 - 0: single mode 1: double mode 2: alternate mode"]
    #[inline(always)]
    pub fn saradc_work_mode(&self) -> crate::FieldReader<SARADC_WORK_MODE> {
        <crate::FieldReader<SARADC_WORK_MODE>>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 5 - 0: SAR1 1: SAR2 only work for single SAR mode"]
    #[inline(always)]
    pub fn saradc_sar_sel(&self) -> crate::BitReader<SARADC_SAR_SEL> {
        <crate::BitReader<SARADC_SAR_SEL>>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn saradc_sar_clk_gated(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:14 - SAR clock divider"]
    #[inline(always)]
    pub fn saradc_sar_clk_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0xff) as u8)
    }
    #[doc = "Bits 15:18 - 0 ~ 15 means length 1 ~ 16"]
    #[inline(always)]
    pub fn saradc_sar1_patt_len(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 0x0f) as u8)
    }
    #[doc = "Bits 19:22 - 0 ~ 15 means length 1 ~ 16"]
    #[inline(always)]
    pub fn saradc_sar2_patt_len(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0x0f) as u8)
    }
    #[doc = "Bit 23 - clear the pointer of pattern table for DIG ADC1 CTRL"]
    #[inline(always)]
    pub fn saradc_sar1_patt_p_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - clear the pointer of pattern table for DIG ADC2 CTRL"]
    #[inline(always)]
    pub fn saradc_sar2_patt_p_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - 1: sar_sel will be coded by the MSB of the 16-bit output data in this case the resolution should not be larger than 11 bits."]
    #[inline(always)]
    pub fn saradc_data_sar_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - 1: I2S input data is from SAR ADC (for DMA) 0: I2S input data is from GPIO matrix"]
    #[inline(always)]
    pub fn saradc_data_to_i2s(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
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
    pub fn saradc_start_force(&mut self) -> crate::BitWriter<'_, APB_SARADC_CTRL_SPEC> {
        <crate::BitWriter<'_, APB_SARADC_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn saradc_start(&mut self) -> crate::BitWriter<'_, APB_SARADC_CTRL_SPEC> {
        <crate::BitWriter<'_, APB_SARADC_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - 1: SAR ADC2 is controlled by DIG ADC2 CTRL 0: SAR ADC2 is controlled by PWDET CTRL"]
    #[inline(always)]
    pub fn saradc_sar2_mux(&mut self) -> crate::BitWriter<'_, APB_SARADC_CTRL_SPEC> {
        <crate::BitWriter<'_, APB_SARADC_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:4 - 0: single mode 1: double mode 2: alternate mode"]
    #[inline(always)]
    pub fn saradc_work_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, APB_SARADC_CTRL_SPEC, 2, SARADC_WORK_MODE> {
        <crate::FieldWriter<'_, APB_SARADC_CTRL_SPEC, 2, SARADC_WORK_MODE>>::new(self, 3)
    }
    #[doc = "Bit 5 - 0: SAR1 1: SAR2 only work for single SAR mode"]
    #[inline(always)]
    pub fn saradc_sar_sel(&mut self) -> crate::BitWriter<'_, APB_SARADC_CTRL_SPEC, SARADC_SAR_SEL> {
        <crate::BitWriter<'_, APB_SARADC_CTRL_SPEC, SARADC_SAR_SEL>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn saradc_sar_clk_gated(&mut self) -> crate::BitWriter<'_, APB_SARADC_CTRL_SPEC> {
        <crate::BitWriter<'_, APB_SARADC_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 7:14 - SAR clock divider"]
    #[inline(always)]
    pub fn saradc_sar_clk_div(&mut self) -> crate::FieldWriter<'_, APB_SARADC_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, APB_SARADC_CTRL_SPEC, 8>>::new(self, 7)
    }
    #[doc = "Bits 15:18 - 0 ~ 15 means length 1 ~ 16"]
    #[inline(always)]
    pub fn saradc_sar1_patt_len(&mut self) -> crate::FieldWriter<'_, APB_SARADC_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, APB_SARADC_CTRL_SPEC, 4>>::new(self, 15)
    }
    #[doc = "Bits 19:22 - 0 ~ 15 means length 1 ~ 16"]
    #[inline(always)]
    pub fn saradc_sar2_patt_len(&mut self) -> crate::FieldWriter<'_, APB_SARADC_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, APB_SARADC_CTRL_SPEC, 4>>::new(self, 19)
    }
    #[doc = "Bit 23 - clear the pointer of pattern table for DIG ADC1 CTRL"]
    #[inline(always)]
    pub fn saradc_sar1_patt_p_clear(&mut self) -> crate::BitWriter<'_, APB_SARADC_CTRL_SPEC> {
        <crate::BitWriter<'_, APB_SARADC_CTRL_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - clear the pointer of pattern table for DIG ADC2 CTRL"]
    #[inline(always)]
    pub fn saradc_sar2_patt_p_clear(&mut self) -> crate::BitWriter<'_, APB_SARADC_CTRL_SPEC> {
        <crate::BitWriter<'_, APB_SARADC_CTRL_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - 1: sar_sel will be coded by the MSB of the 16-bit output data in this case the resolution should not be larger than 11 bits."]
    #[inline(always)]
    pub fn saradc_data_sar_sel(&mut self) -> crate::BitWriter<'_, APB_SARADC_CTRL_SPEC> {
        <crate::BitWriter<'_, APB_SARADC_CTRL_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - 1: I2S input data is from SAR ADC (for DMA) 0: I2S input data is from GPIO matrix"]
    #[inline(always)]
    pub fn saradc_data_to_i2s(&mut self) -> crate::BitWriter<'_, APB_SARADC_CTRL_SPEC> {
        <crate::BitWriter<'_, APB_SARADC_CTRL_SPEC>>::new(self, 26)
    }
}
#[doc = "`APB_SARADC_CTRL` register"]
pub struct APB_SARADC_CTRL_SPEC;
unsafe impl crate::RegisterSpec for APB_SARADC_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x007f_8240;
}
