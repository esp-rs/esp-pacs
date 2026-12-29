#[doc = "Register `SAR_START_FORCE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_START_FORCE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "00: 9 bit 01: 10 bits 10: 11bits 11: 12bits\n\nValue on reset: 3"]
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
    #[doc = "Bits 0:1 - 00: 9 bit 01: 10 bits 10: 11bits 11: 12bits"]
    #[inline(always)]
    pub fn sar1_bit_width(&self) -> crate::FieldReader<SAMPLE_BIT_WIDTH> {
        <crate::FieldReader<SAMPLE_BIT_WIDTH>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - 00: 9 bit 01: 10 bits 10: 11bits 11: 12bits"]
    #[inline(always)]
    pub fn sar2_bit_width(&self) -> crate::FieldReader<SAMPLE_BIT_WIDTH> {
        <crate::FieldReader<SAMPLE_BIT_WIDTH>>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4 - SAR2_EN_TEST only active when reg_sar2_dig_force = 0"]
    #[inline(always)]
    pub fn sar2_en_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:7 - SAR2_PWDET_CCT PA power detector capacitance tuning."]
    #[inline(always)]
    pub fn sar2_pwdet_cct(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 7) as u8)
    }
    #[doc = "Bit 8 - 1: ULP-coprocessor is started by SW 0: ULP-coprocessor is started by timer"]
    #[inline(always)]
    pub fn ulp_cp_force_start_top(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Write 1 to start ULP-coprocessor only active when reg_ulp_cp_force_start_top = 1"]
    #[inline(always)]
    pub fn ulp_cp_start_top(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn sarclk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:21 - initialized PC for ULP-coprocessor"]
    #[inline(always)]
    pub fn pc_init(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 11) & 0x07ff) as u16)
    }
    #[doc = "Bit 22 - stop SAR ADC2 conversion"]
    #[inline(always)]
    pub fn sar2_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - stop SAR ADC1 conversion"]
    #[inline(always)]
    pub fn sar1_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - N/A"]
    #[inline(always)]
    pub fn sar2_pwdet_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - 00: 9 bit 01: 10 bits 10: 11bits 11: 12bits"]
    #[inline(always)]
    pub fn sar1_bit_width(
        &mut self,
    ) -> crate::FieldWriter<'_, SAR_START_FORCE_SPEC, 2, SAMPLE_BIT_WIDTH, crate::Safe> {
        <crate::FieldWriter<'_, SAR_START_FORCE_SPEC, 2, SAMPLE_BIT_WIDTH, crate::Safe>>::new(
            self, 0,
        )
    }
    #[doc = "Bits 2:3 - 00: 9 bit 01: 10 bits 10: 11bits 11: 12bits"]
    #[inline(always)]
    pub fn sar2_bit_width(
        &mut self,
    ) -> crate::FieldWriter<'_, SAR_START_FORCE_SPEC, 2, SAMPLE_BIT_WIDTH, crate::Safe> {
        <crate::FieldWriter<'_, SAR_START_FORCE_SPEC, 2, SAMPLE_BIT_WIDTH, crate::Safe>>::new(
            self, 2,
        )
    }
    #[doc = "Bit 4 - SAR2_EN_TEST only active when reg_sar2_dig_force = 0"]
    #[inline(always)]
    pub fn sar2_en_test(&mut self) -> crate::BitWriter<'_, SAR_START_FORCE_SPEC> {
        <crate::BitWriter<'_, SAR_START_FORCE_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:7 - SAR2_PWDET_CCT PA power detector capacitance tuning."]
    #[inline(always)]
    pub fn sar2_pwdet_cct(&mut self) -> crate::FieldWriter<'_, SAR_START_FORCE_SPEC, 3> {
        <crate::FieldWriter<'_, SAR_START_FORCE_SPEC, 3>>::new(self, 5)
    }
    #[doc = "Bit 8 - 1: ULP-coprocessor is started by SW 0: ULP-coprocessor is started by timer"]
    #[inline(always)]
    pub fn ulp_cp_force_start_top(&mut self) -> crate::BitWriter<'_, SAR_START_FORCE_SPEC> {
        <crate::BitWriter<'_, SAR_START_FORCE_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Write 1 to start ULP-coprocessor only active when reg_ulp_cp_force_start_top = 1"]
    #[inline(always)]
    pub fn ulp_cp_start_top(&mut self) -> crate::BitWriter<'_, SAR_START_FORCE_SPEC> {
        <crate::BitWriter<'_, SAR_START_FORCE_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn sarclk_en(&mut self) -> crate::BitWriter<'_, SAR_START_FORCE_SPEC> {
        <crate::BitWriter<'_, SAR_START_FORCE_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 11:21 - initialized PC for ULP-coprocessor"]
    #[inline(always)]
    pub fn pc_init(&mut self) -> crate::FieldWriter<'_, SAR_START_FORCE_SPEC, 11, u16> {
        <crate::FieldWriter<'_, SAR_START_FORCE_SPEC, 11, u16>>::new(self, 11)
    }
    #[doc = "Bit 22 - stop SAR ADC2 conversion"]
    #[inline(always)]
    pub fn sar2_stop(&mut self) -> crate::BitWriter<'_, SAR_START_FORCE_SPEC> {
        <crate::BitWriter<'_, SAR_START_FORCE_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - stop SAR ADC1 conversion"]
    #[inline(always)]
    pub fn sar1_stop(&mut self) -> crate::BitWriter<'_, SAR_START_FORCE_SPEC> {
        <crate::BitWriter<'_, SAR_START_FORCE_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - N/A"]
    #[inline(always)]
    pub fn sar2_pwdet_en(&mut self) -> crate::BitWriter<'_, SAR_START_FORCE_SPEC> {
        <crate::BitWriter<'_, SAR_START_FORCE_SPEC>>::new(self, 24)
    }
}
#[doc = "`SAR_START_FORCE` register"]
pub struct SAR_START_FORCE_SPEC;
unsafe impl crate::RegisterSpec for SAR_START_FORCE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0f;
}
