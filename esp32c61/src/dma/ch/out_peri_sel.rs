#[doc = "Register `OUT_PERI_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_PERI_SEL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the peripheral connected to TX channel 0.\\\\ 0: Dummy\\\\ 1: SPI2\\\\ 2: UHCI0\\\\ 3: I2S0\\\\ 4: Dummy\\\\ 5: Dummy\\\\ 6: AES\\\\ 7: SHA\\\\ 8: ADC_DAC\\\\ 9: PARL_IO\\\\ 10: Dummy\\\\ 11~15: Dummy\\\\\n\nValue on reset: 63"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PERI_OUT_SEL {
    #[doc = "0: Dummy-0 (memory-to-memory)."]
    Dummy0  = 0,
    #[doc = "1: SPI2."]
    Spi2    = 1,
    #[doc = "2: Dummy-2 (memory-to-memory)."]
    Dummy2  = 2,
    #[doc = "3: I2S0."]
    I2s0    = 3,
    #[doc = "4: Dummy-4 (memory-to-memory)."]
    Dummy4  = 4,
    #[doc = "5: Dummy-5 (memory-to-memory)."]
    Dummy5  = 5,
    #[doc = "6: Dummy-6 (memory-to-memory)."]
    Dummy6  = 6,
    #[doc = "7: SHA."]
    Sha     = 7,
    #[doc = "8: ADC."]
    Adc     = 8,
    #[doc = "9: Dummy-9 (memory-to-memory)."]
    Dummy9  = 9,
    #[doc = "10: Dummy-10 (memory-to-memory)."]
    Dummy10 = 10,
    #[doc = "11: Dummy-11 (memory-to-memory)."]
    Dummy11 = 11,
    #[doc = "12: Dummy-12 (memory-to-memory)."]
    Dummy12 = 12,
    #[doc = "13: Dummy-13 (memory-to-memory)."]
    Dummy13 = 13,
    #[doc = "14: Dummy-14 (memory-to-memory)."]
    Dummy14 = 14,
    #[doc = "15: Dummy-15 (memory-to-memory)."]
    Dummy15 = 15,
    #[doc = "63: No peripheral connected (disconnected / reset default)."]
    None    = 63,
}
impl From<PERI_OUT_SEL> for u8 {
    #[inline(always)]
    fn from(variant: PERI_OUT_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PERI_OUT_SEL {
    type Ux = u8;
}
impl crate::IsEnum for PERI_OUT_SEL {}
impl crate::FieldReader<PERI_OUT_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<PERI_OUT_SEL> {
        match self.bits {
            0 => Some(PERI_OUT_SEL::Dummy0),
            1 => Some(PERI_OUT_SEL::Spi2),
            2 => Some(PERI_OUT_SEL::Dummy2),
            3 => Some(PERI_OUT_SEL::I2s0),
            4 => Some(PERI_OUT_SEL::Dummy4),
            5 => Some(PERI_OUT_SEL::Dummy5),
            6 => Some(PERI_OUT_SEL::Dummy6),
            7 => Some(PERI_OUT_SEL::Sha),
            8 => Some(PERI_OUT_SEL::Adc),
            9 => Some(PERI_OUT_SEL::Dummy9),
            10 => Some(PERI_OUT_SEL::Dummy10),
            11 => Some(PERI_OUT_SEL::Dummy11),
            12 => Some(PERI_OUT_SEL::Dummy12),
            13 => Some(PERI_OUT_SEL::Dummy13),
            14 => Some(PERI_OUT_SEL::Dummy14),
            15 => Some(PERI_OUT_SEL::Dummy15),
            63 => Some(PERI_OUT_SEL::None),
            _ => None,
        }
    }
    #[doc = "Dummy-0 (memory-to-memory)."]
    #[inline(always)]
    pub fn is_dummy0(&self) -> bool {
        *self == PERI_OUT_SEL::Dummy0
    }
    #[doc = "SPI2."]
    #[inline(always)]
    pub fn is_spi2(&self) -> bool {
        *self == PERI_OUT_SEL::Spi2
    }
    #[doc = "Dummy-2 (memory-to-memory)."]
    #[inline(always)]
    pub fn is_dummy2(&self) -> bool {
        *self == PERI_OUT_SEL::Dummy2
    }
    #[doc = "I2S0."]
    #[inline(always)]
    pub fn is_i2s0(&self) -> bool {
        *self == PERI_OUT_SEL::I2s0
    }
    #[doc = "Dummy-4 (memory-to-memory)."]
    #[inline(always)]
    pub fn is_dummy4(&self) -> bool {
        *self == PERI_OUT_SEL::Dummy4
    }
    #[doc = "Dummy-5 (memory-to-memory)."]
    #[inline(always)]
    pub fn is_dummy5(&self) -> bool {
        *self == PERI_OUT_SEL::Dummy5
    }
    #[doc = "Dummy-6 (memory-to-memory)."]
    #[inline(always)]
    pub fn is_dummy6(&self) -> bool {
        *self == PERI_OUT_SEL::Dummy6
    }
    #[doc = "SHA."]
    #[inline(always)]
    pub fn is_sha(&self) -> bool {
        *self == PERI_OUT_SEL::Sha
    }
    #[doc = "ADC."]
    #[inline(always)]
    pub fn is_adc(&self) -> bool {
        *self == PERI_OUT_SEL::Adc
    }
    #[doc = "Dummy-9 (memory-to-memory)."]
    #[inline(always)]
    pub fn is_dummy9(&self) -> bool {
        *self == PERI_OUT_SEL::Dummy9
    }
    #[doc = "Dummy-10 (memory-to-memory)."]
    #[inline(always)]
    pub fn is_dummy10(&self) -> bool {
        *self == PERI_OUT_SEL::Dummy10
    }
    #[doc = "Dummy-11 (memory-to-memory)."]
    #[inline(always)]
    pub fn is_dummy11(&self) -> bool {
        *self == PERI_OUT_SEL::Dummy11
    }
    #[doc = "Dummy-12 (memory-to-memory)."]
    #[inline(always)]
    pub fn is_dummy12(&self) -> bool {
        *self == PERI_OUT_SEL::Dummy12
    }
    #[doc = "Dummy-13 (memory-to-memory)."]
    #[inline(always)]
    pub fn is_dummy13(&self) -> bool {
        *self == PERI_OUT_SEL::Dummy13
    }
    #[doc = "Dummy-14 (memory-to-memory)."]
    #[inline(always)]
    pub fn is_dummy14(&self) -> bool {
        *self == PERI_OUT_SEL::Dummy14
    }
    #[doc = "Dummy-15 (memory-to-memory)."]
    #[inline(always)]
    pub fn is_dummy15(&self) -> bool {
        *self == PERI_OUT_SEL::Dummy15
    }
    #[doc = "No peripheral connected (disconnected / reset default)."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == PERI_OUT_SEL::None
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 6, PERI_OUT_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Dummy-0 (memory-to-memory)."]
    #[inline(always)]
    pub fn dummy0(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Dummy0)
    }
    #[doc = "SPI2."]
    #[inline(always)]
    pub fn spi2(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Spi2)
    }
    #[doc = "Dummy-2 (memory-to-memory)."]
    #[inline(always)]
    pub fn dummy2(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Dummy2)
    }
    #[doc = "I2S0."]
    #[inline(always)]
    pub fn i2s0(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::I2s0)
    }
    #[doc = "Dummy-4 (memory-to-memory)."]
    #[inline(always)]
    pub fn dummy4(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Dummy4)
    }
    #[doc = "Dummy-5 (memory-to-memory)."]
    #[inline(always)]
    pub fn dummy5(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Dummy5)
    }
    #[doc = "Dummy-6 (memory-to-memory)."]
    #[inline(always)]
    pub fn dummy6(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Dummy6)
    }
    #[doc = "SHA."]
    #[inline(always)]
    pub fn sha(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Sha)
    }
    #[doc = "ADC."]
    #[inline(always)]
    pub fn adc(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Adc)
    }
    #[doc = "Dummy-9 (memory-to-memory)."]
    #[inline(always)]
    pub fn dummy9(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Dummy9)
    }
    #[doc = "Dummy-10 (memory-to-memory)."]
    #[inline(always)]
    pub fn dummy10(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Dummy10)
    }
    #[doc = "Dummy-11 (memory-to-memory)."]
    #[inline(always)]
    pub fn dummy11(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Dummy11)
    }
    #[doc = "Dummy-12 (memory-to-memory)."]
    #[inline(always)]
    pub fn dummy12(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Dummy12)
    }
    #[doc = "Dummy-13 (memory-to-memory)."]
    #[inline(always)]
    pub fn dummy13(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Dummy13)
    }
    #[doc = "Dummy-14 (memory-to-memory)."]
    #[inline(always)]
    pub fn dummy14(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Dummy14)
    }
    #[doc = "Dummy-15 (memory-to-memory)."]
    #[inline(always)]
    pub fn dummy15(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Dummy15)
    }
    #[doc = "No peripheral connected (disconnected / reset default)."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::None)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:5 - Configures the peripheral connected to TX channel 0.\\\\ 0: Dummy\\\\ 1: SPI2\\\\ 2: UHCI0\\\\ 3: I2S0\\\\ 4: Dummy\\\\ 5: Dummy\\\\ 6: AES\\\\ 7: SHA\\\\ 8: ADC_DAC\\\\ 9: PARL_IO\\\\ 10: Dummy\\\\ 11~15: Dummy\\\\"]
    #[inline(always)]
    pub fn peri_out_sel(&self) -> crate::FieldReader<PERI_OUT_SEL> {
        <crate::FieldReader<PERI_OUT_SEL>>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - Configures the peripheral connected to TX channel 0.\\\\ 0: Dummy\\\\ 1: SPI2\\\\ 2: UHCI0\\\\ 3: I2S0\\\\ 4: Dummy\\\\ 5: Dummy\\\\ 6: AES\\\\ 7: SHA\\\\ 8: ADC_DAC\\\\ 9: PARL_IO\\\\ 10: Dummy\\\\ 11~15: Dummy\\\\"]
    #[inline(always)]
    pub fn peri_out_sel(&mut self) -> crate::FieldWriter<'_, OUT_PERI_SEL_SPEC, 6, PERI_OUT_SEL> {
        <crate::FieldWriter<'_, OUT_PERI_SEL_SPEC, 6, PERI_OUT_SEL>>::new(self, 0)
    }
}
#[doc = "`OUT_PERI_SEL` register"]
pub struct OUT_PERI_SEL_SPEC;
unsafe impl crate::RegisterSpec for OUT_PERI_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3f;
}
