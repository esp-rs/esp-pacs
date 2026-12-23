#[doc = "Register `SAR_READ_CTRL2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_READ_CTRL2` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "00: for 9-bit width 01: for 10-bit width 10: for 11-bit width 11: for 12-bit width\n\nValue on reset: 3"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SAMPLE_BIT_WIDTH {
    #[doc = "0: 9-bit resolution."]
    Bits9  = 0,
    #[doc = "1: 10-bit resolution."]
    Bits10 = 1,
    #[doc = "2: 11-bit resolution."]
    Bits11 = 2,
    #[doc = "3: 12-bit resolution."]
    Bits12 = 3,
}
impl From<SAMPLE_BIT_WIDTH> for u8 {
    #[inline(always)]
    fn from(variant: SAMPLE_BIT_WIDTH) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SAMPLE_BIT_WIDTH {
    type Ux = u8;
}
impl crate::IsEnum for SAMPLE_BIT_WIDTH {}
impl crate::FieldReader<SAMPLE_BIT_WIDTH> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SAMPLE_BIT_WIDTH {
        match self.bits {
            0 => SAMPLE_BIT_WIDTH::Bits9,
            1 => SAMPLE_BIT_WIDTH::Bits10,
            2 => SAMPLE_BIT_WIDTH::Bits11,
            3 => SAMPLE_BIT_WIDTH::Bits12,
            _ => unreachable!(),
        }
    }
    #[doc = "9-bit resolution."]
    #[inline(always)]
    pub fn is_bits9(&self) -> bool {
        *self == SAMPLE_BIT_WIDTH::Bits9
    }
    #[doc = "10-bit resolution."]
    #[inline(always)]
    pub fn is_bits10(&self) -> bool {
        *self == SAMPLE_BIT_WIDTH::Bits10
    }
    #[doc = "11-bit resolution."]
    #[inline(always)]
    pub fn is_bits11(&self) -> bool {
        *self == SAMPLE_BIT_WIDTH::Bits11
    }
    #[doc = "12-bit resolution."]
    #[inline(always)]
    pub fn is_bits12(&self) -> bool {
        *self == SAMPLE_BIT_WIDTH::Bits12
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SAMPLE_BIT_WIDTH, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "9-bit resolution."]
    #[inline(always)]
    pub fn bits9(self) -> &'a mut REG::W {
        self.variant(SAMPLE_BIT_WIDTH::Bits9)
    }
    #[doc = "10-bit resolution."]
    #[inline(always)]
    pub fn bits10(self) -> &'a mut REG::W {
        self.variant(SAMPLE_BIT_WIDTH::Bits10)
    }
    #[doc = "11-bit resolution."]
    #[inline(always)]
    pub fn bits11(self) -> &'a mut REG::W {
        self.variant(SAMPLE_BIT_WIDTH::Bits11)
    }
    #[doc = "12-bit resolution."]
    #[inline(always)]
    pub fn bits12(self) -> &'a mut REG::W {
        self.variant(SAMPLE_BIT_WIDTH::Bits12)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - clock divider"]
    #[inline(always)]
    pub fn sar2_clk_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - sample cycles for SAR ADC2"]
    #[inline(always)]
    pub fn sar2_sample_cycle(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:17 - 00: for 9-bit width 01: for 10-bit width 10: for 11-bit width 11: for 12-bit width"]
    #[inline(always)]
    pub fn sar2_sample_bit(&self) -> crate::FieldReader<SAMPLE_BIT_WIDTH> {
        <crate::FieldReader<SAMPLE_BIT_WIDTH>>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn sar2_clk_gated(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 19:26"]
    #[inline(always)]
    pub fn sar2_sample_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0xff) as u8)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn sar2_pwdet_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - 1: SAR ADC2 controlled by DIG ADC2 CTRL or PWDET CTRL 0: SAR ADC2 controlled by RTC ADC2 CTRL"]
    #[inline(always)]
    pub fn sar2_dig_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Invert SAR ADC2 data"]
    #[inline(always)]
    pub fn sar2_data_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - clock divider"]
    #[inline(always)]
    pub fn sar2_clk_div(&mut self) -> crate::FieldWriter<'_, SAR_READ_CTRL2_SPEC, 8> {
        <crate::FieldWriter<'_, SAR_READ_CTRL2_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - sample cycles for SAR ADC2"]
    #[inline(always)]
    pub fn sar2_sample_cycle(&mut self) -> crate::FieldWriter<'_, SAR_READ_CTRL2_SPEC, 8> {
        <crate::FieldWriter<'_, SAR_READ_CTRL2_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:17 - 00: for 9-bit width 01: for 10-bit width 10: for 11-bit width 11: for 12-bit width"]
    #[inline(always)]
    pub fn sar2_sample_bit(
        &mut self,
    ) -> crate::FieldWriter<'_, SAR_READ_CTRL2_SPEC, 2, SAMPLE_BIT_WIDTH, crate::Safe> {
        <crate::FieldWriter<'_, SAR_READ_CTRL2_SPEC, 2, SAMPLE_BIT_WIDTH, crate::Safe>>::new(
            self, 16,
        )
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn sar2_clk_gated(&mut self) -> crate::BitWriter<'_, SAR_READ_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_READ_CTRL2_SPEC>>::new(self, 18)
    }
    #[doc = "Bits 19:26"]
    #[inline(always)]
    pub fn sar2_sample_num(&mut self) -> crate::FieldWriter<'_, SAR_READ_CTRL2_SPEC, 8> {
        <crate::FieldWriter<'_, SAR_READ_CTRL2_SPEC, 8>>::new(self, 19)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn sar2_pwdet_force(&mut self) -> crate::BitWriter<'_, SAR_READ_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_READ_CTRL2_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - 1: SAR ADC2 controlled by DIG ADC2 CTRL or PWDET CTRL 0: SAR ADC2 controlled by RTC ADC2 CTRL"]
    #[inline(always)]
    pub fn sar2_dig_force(&mut self) -> crate::BitWriter<'_, SAR_READ_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_READ_CTRL2_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Invert SAR ADC2 data"]
    #[inline(always)]
    pub fn sar2_data_inv(&mut self) -> crate::BitWriter<'_, SAR_READ_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_READ_CTRL2_SPEC>>::new(self, 29)
    }
}
#[doc = "`SAR_READ_CTRL2` register"]
pub struct SAR_READ_CTRL2_SPEC;
unsafe impl crate::RegisterSpec for SAR_READ_CTRL2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0007_0902;
}
