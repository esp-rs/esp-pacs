#[doc = "Register `SAR_PATT_TAB2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_PATT_TAB2` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "\n\nValue on reset: 3"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ITEM7_ATTEN {
    #[doc = "0: No input attenuation, ADC can measure up to approx."]
    Db0   = 0,
    #[doc = "1: The input voltage of ADC will be attenuated extending the range of measurement by about 2.5 dB"]
    Db2_5 = 1,
    #[doc = "2: The input voltage of ADC will be attenuated extending the range of measurement by about 6 dB"]
    Db6   = 2,
    #[doc = "3: The input voltage of ADC will be attenuated extending the range of measurement by about 12 dB"]
    Db12  = 3,
}
impl From<ITEM7_ATTEN> for u8 {
    #[inline(always)]
    fn from(variant: ITEM7_ATTEN) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for ITEM7_ATTEN {
    type Ux = u8;
}
impl crate::IsEnum for ITEM7_ATTEN {}
impl crate::FieldReader<ITEM7_ATTEN> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> ITEM7_ATTEN {
        match self.bits {
            0 => ITEM7_ATTEN::Db0,
            1 => ITEM7_ATTEN::Db2_5,
            2 => ITEM7_ATTEN::Db6,
            3 => ITEM7_ATTEN::Db12,
            _ => unreachable!(),
        }
    }
    #[doc = "No input attenuation, ADC can measure up to approx."]
    #[inline(always)]
    pub fn is_db0(&self) -> bool {
        *self == ITEM7_ATTEN::Db0
    }
    #[doc = "The input voltage of ADC will be attenuated extending the range of measurement by about 2.5 dB"]
    #[inline(always)]
    pub fn is_db2_5(&self) -> bool {
        *self == ITEM7_ATTEN::Db2_5
    }
    #[doc = "The input voltage of ADC will be attenuated extending the range of measurement by about 6 dB"]
    #[inline(always)]
    pub fn is_db6(&self) -> bool {
        *self == ITEM7_ATTEN::Db6
    }
    #[doc = "The input voltage of ADC will be attenuated extending the range of measurement by about 12 dB"]
    #[inline(always)]
    pub fn is_db12(&self) -> bool {
        *self == ITEM7_ATTEN::Db12
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, ITEM7_ATTEN, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "No input attenuation, ADC can measure up to approx."]
    #[inline(always)]
    pub fn db0(self) -> &'a mut REG::W {
        self.variant(ITEM7_ATTEN::Db0)
    }
    #[doc = "The input voltage of ADC will be attenuated extending the range of measurement by about 2.5 dB"]
    #[inline(always)]
    pub fn db2_5(self) -> &'a mut REG::W {
        self.variant(ITEM7_ATTEN::Db2_5)
    }
    #[doc = "The input voltage of ADC will be attenuated extending the range of measurement by about 6 dB"]
    #[inline(always)]
    pub fn db6(self) -> &'a mut REG::W {
        self.variant(ITEM7_ATTEN::Db6)
    }
    #[doc = "The input voltage of ADC will be attenuated extending the range of measurement by about 12 dB"]
    #[inline(always)]
    pub fn db12(self) -> &'a mut REG::W {
        self.variant(ITEM7_ATTEN::Db12)
    }
}
#[doc = "\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ITEM7_UNIT {
    #[doc = "0: SAR ADC 1"]
    Adc1 = 0,
    #[doc = "1: SAR ADC 2"]
    Adc2 = 1,
}
impl From<ITEM7_UNIT> for bool {
    #[inline(always)]
    fn from(variant: ITEM7_UNIT) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<ITEM7_UNIT> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> ITEM7_UNIT {
        match self.bits {
            false => ITEM7_UNIT::Adc1,
            true => ITEM7_UNIT::Adc2,
        }
    }
    #[doc = "SAR ADC 1"]
    #[inline(always)]
    pub fn is_adc1(&self) -> bool {
        *self == ITEM7_UNIT::Adc1
    }
    #[doc = "SAR ADC 2"]
    #[inline(always)]
    pub fn is_adc2(&self) -> bool {
        *self == ITEM7_UNIT::Adc2
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, ITEM7_UNIT>
where
    REG: crate::RegisterSpec,
{
    #[doc = "SAR ADC 1"]
    #[inline(always)]
    pub fn adc1(self) -> &'a mut REG::W {
        self.variant(ITEM7_UNIT::Adc1)
    }
    #[doc = "SAR ADC 2"]
    #[inline(always)]
    pub fn adc2(self) -> &'a mut REG::W {
        self.variant(ITEM7_UNIT::Adc2)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn item7_atten(&self) -> crate::FieldReader<ITEM7_ATTEN> {
        <crate::FieldReader<ITEM7_ATTEN>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:4"]
    #[inline(always)]
    pub fn item7_channel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn item7_unit(&self) -> crate::BitReader<ITEM7_UNIT> {
        <crate::BitReader<ITEM7_UNIT>>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn item6_atten(&self) -> crate::FieldReader<ITEM7_ATTEN> {
        <crate::FieldReader<ITEM7_ATTEN>>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:10"]
    #[inline(always)]
    pub fn item6_channel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn item6_unit(&self) -> crate::BitReader<ITEM7_UNIT> {
        <crate::BitReader<ITEM7_UNIT>>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:13"]
    #[inline(always)]
    pub fn item5_atten(&self) -> crate::FieldReader<ITEM7_ATTEN> {
        <crate::FieldReader<ITEM7_ATTEN>>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:16"]
    #[inline(always)]
    pub fn item5_channel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 7) as u8)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn item5_unit(&self) -> crate::BitReader<ITEM7_UNIT> {
        <crate::BitReader<ITEM7_UNIT>>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn item4_atten(&self) -> crate::FieldReader<ITEM7_ATTEN> {
        <crate::FieldReader<ITEM7_ATTEN>>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:22"]
    #[inline(always)]
    pub fn item4_channel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn item4_unit(&self) -> crate::BitReader<ITEM7_UNIT> {
        <crate::BitReader<ITEM7_UNIT>>::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn item7_atten(
        &mut self,
    ) -> crate::FieldWriter<'_, SAR_PATT_TAB2_SPEC, 2, ITEM7_ATTEN, crate::Safe> {
        <crate::FieldWriter<'_, SAR_PATT_TAB2_SPEC, 2, ITEM7_ATTEN, crate::Safe>>::new(self, 0)
    }
    #[doc = "Bits 2:4"]
    #[inline(always)]
    pub fn item7_channel(&mut self) -> crate::FieldWriter<'_, SAR_PATT_TAB2_SPEC, 3> {
        <crate::FieldWriter<'_, SAR_PATT_TAB2_SPEC, 3>>::new(self, 2)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn item7_unit(&mut self) -> crate::BitWriter<'_, SAR_PATT_TAB2_SPEC, ITEM7_UNIT> {
        <crate::BitWriter<'_, SAR_PATT_TAB2_SPEC, ITEM7_UNIT>>::new(self, 5)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn item6_atten(
        &mut self,
    ) -> crate::FieldWriter<'_, SAR_PATT_TAB2_SPEC, 2, ITEM7_ATTEN, crate::Safe> {
        <crate::FieldWriter<'_, SAR_PATT_TAB2_SPEC, 2, ITEM7_ATTEN, crate::Safe>>::new(self, 6)
    }
    #[doc = "Bits 8:10"]
    #[inline(always)]
    pub fn item6_channel(&mut self) -> crate::FieldWriter<'_, SAR_PATT_TAB2_SPEC, 3> {
        <crate::FieldWriter<'_, SAR_PATT_TAB2_SPEC, 3>>::new(self, 8)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn item6_unit(&mut self) -> crate::BitWriter<'_, SAR_PATT_TAB2_SPEC, ITEM7_UNIT> {
        <crate::BitWriter<'_, SAR_PATT_TAB2_SPEC, ITEM7_UNIT>>::new(self, 11)
    }
    #[doc = "Bits 12:13"]
    #[inline(always)]
    pub fn item5_atten(
        &mut self,
    ) -> crate::FieldWriter<'_, SAR_PATT_TAB2_SPEC, 2, ITEM7_ATTEN, crate::Safe> {
        <crate::FieldWriter<'_, SAR_PATT_TAB2_SPEC, 2, ITEM7_ATTEN, crate::Safe>>::new(self, 12)
    }
    #[doc = "Bits 14:16"]
    #[inline(always)]
    pub fn item5_channel(&mut self) -> crate::FieldWriter<'_, SAR_PATT_TAB2_SPEC, 3> {
        <crate::FieldWriter<'_, SAR_PATT_TAB2_SPEC, 3>>::new(self, 14)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn item5_unit(&mut self) -> crate::BitWriter<'_, SAR_PATT_TAB2_SPEC, ITEM7_UNIT> {
        <crate::BitWriter<'_, SAR_PATT_TAB2_SPEC, ITEM7_UNIT>>::new(self, 17)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn item4_atten(
        &mut self,
    ) -> crate::FieldWriter<'_, SAR_PATT_TAB2_SPEC, 2, ITEM7_ATTEN, crate::Safe> {
        <crate::FieldWriter<'_, SAR_PATT_TAB2_SPEC, 2, ITEM7_ATTEN, crate::Safe>>::new(self, 18)
    }
    #[doc = "Bits 20:22"]
    #[inline(always)]
    pub fn item4_channel(&mut self) -> crate::FieldWriter<'_, SAR_PATT_TAB2_SPEC, 3> {
        <crate::FieldWriter<'_, SAR_PATT_TAB2_SPEC, 3>>::new(self, 20)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn item4_unit(&mut self) -> crate::BitWriter<'_, SAR_PATT_TAB2_SPEC, ITEM7_UNIT> {
        <crate::BitWriter<'_, SAR_PATT_TAB2_SPEC, ITEM7_UNIT>>::new(self, 23)
    }
}
#[doc = "`SAR_PATT_TAB2` register"]
pub struct SAR_PATT_TAB2_SPEC;
unsafe impl crate::RegisterSpec for SAR_PATT_TAB2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x00ff_ffff;
}
