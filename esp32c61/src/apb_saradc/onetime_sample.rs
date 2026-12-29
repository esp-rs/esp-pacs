#[doc = "Register `ONETIME_SAMPLE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ONETIME_SAMPLE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "configure onetime atten\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ONETIME_ATTEN {
    #[doc = "0: 0 dB attenuation."]
    Db0   = 0,
    #[doc = "1: 2.5 dB attenuation."]
    Db2_5 = 1,
    #[doc = "2: 6 dB attenuation."]
    Db6   = 2,
    #[doc = "3: 12 dB attenuation."]
    Db12  = 3,
}
impl From<ONETIME_ATTEN> for u8 {
    #[inline(always)]
    fn from(variant: ONETIME_ATTEN) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for ONETIME_ATTEN {
    type Ux = u8;
}
impl crate::IsEnum for ONETIME_ATTEN {}
impl crate::FieldReader<ONETIME_ATTEN> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> ONETIME_ATTEN {
        match self.bits {
            0 => ONETIME_ATTEN::Db0,
            1 => ONETIME_ATTEN::Db2_5,
            2 => ONETIME_ATTEN::Db6,
            3 => ONETIME_ATTEN::Db12,
            _ => unreachable!(),
        }
    }
    #[doc = "0 dB attenuation."]
    #[inline(always)]
    pub fn is_db0(&self) -> bool {
        *self == ONETIME_ATTEN::Db0
    }
    #[doc = "2.5 dB attenuation."]
    #[inline(always)]
    pub fn is_db2_5(&self) -> bool {
        *self == ONETIME_ATTEN::Db2_5
    }
    #[doc = "6 dB attenuation."]
    #[inline(always)]
    pub fn is_db6(&self) -> bool {
        *self == ONETIME_ATTEN::Db6
    }
    #[doc = "12 dB attenuation."]
    #[inline(always)]
    pub fn is_db12(&self) -> bool {
        *self == ONETIME_ATTEN::Db12
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, ONETIME_ATTEN, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "0 dB attenuation."]
    #[inline(always)]
    pub fn db0(self) -> &'a mut REG::W {
        self.variant(ONETIME_ATTEN::Db0)
    }
    #[doc = "2.5 dB attenuation."]
    #[inline(always)]
    pub fn db2_5(self) -> &'a mut REG::W {
        self.variant(ONETIME_ATTEN::Db2_5)
    }
    #[doc = "6 dB attenuation."]
    #[inline(always)]
    pub fn db6(self) -> &'a mut REG::W {
        self.variant(ONETIME_ATTEN::Db6)
    }
    #[doc = "12 dB attenuation."]
    #[inline(always)]
    pub fn db12(self) -> &'a mut REG::W {
        self.variant(ONETIME_ATTEN::Db12)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 23:24 - configure onetime atten"]
    #[inline(always)]
    pub fn onetime_atten(&self) -> crate::FieldReader<ONETIME_ATTEN> {
        <crate::FieldReader<ONETIME_ATTEN>>::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bits 25:28 - configure onetime channel"]
    #[inline(always)]
    pub fn onetime_channel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 0x0f) as u8)
    }
    #[doc = "Bit 29 - trigger adc onetime sample"]
    #[inline(always)]
    pub fn onetime_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - enable adc2 onetime sample"]
    #[inline(always)]
    pub fn saradc2_onetime_sample(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - enable adc1 onetime sample"]
    #[inline(always)]
    pub fn saradc1_onetime_sample(&self) -> crate::BitReader {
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
    #[doc = "Bits 23:24 - configure onetime atten"]
    #[inline(always)]
    pub fn onetime_atten(
        &mut self,
    ) -> crate::FieldWriter<'_, ONETIME_SAMPLE_SPEC, 2, ONETIME_ATTEN, crate::Safe> {
        <crate::FieldWriter<'_, ONETIME_SAMPLE_SPEC, 2, ONETIME_ATTEN, crate::Safe>>::new(self, 23)
    }
    #[doc = "Bits 25:28 - configure onetime channel"]
    #[inline(always)]
    pub fn onetime_channel(&mut self) -> crate::FieldWriter<'_, ONETIME_SAMPLE_SPEC, 4> {
        <crate::FieldWriter<'_, ONETIME_SAMPLE_SPEC, 4>>::new(self, 25)
    }
    #[doc = "Bit 29 - trigger adc onetime sample"]
    #[inline(always)]
    pub fn onetime_start(&mut self) -> crate::BitWriter<'_, ONETIME_SAMPLE_SPEC> {
        <crate::BitWriter<'_, ONETIME_SAMPLE_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - enable adc2 onetime sample"]
    #[inline(always)]
    pub fn saradc2_onetime_sample(&mut self) -> crate::BitWriter<'_, ONETIME_SAMPLE_SPEC> {
        <crate::BitWriter<'_, ONETIME_SAMPLE_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - enable adc1 onetime sample"]
    #[inline(always)]
    pub fn saradc1_onetime_sample(&mut self) -> crate::BitWriter<'_, ONETIME_SAMPLE_SPEC> {
        <crate::BitWriter<'_, ONETIME_SAMPLE_SPEC>>::new(self, 31)
    }
}
#[doc = "`ONETIME_SAMPLE` register"]
pub struct ONETIME_SAMPLE_SPEC;
unsafe impl crate::RegisterSpec for ONETIME_SAMPLE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1a00_0000;
}
