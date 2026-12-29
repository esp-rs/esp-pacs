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
#[doc = "This register is used to select peripheral for Tx channel 0. 0:SPI2. 1: reserved. 2: UHCI0. 3: I2S0. 4: reserved. 5: reserved. 6: AES. 7: SHA. 8: ADC_DAC.\n\nValue on reset: 63"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PERI_OUT_SEL {
    #[doc = "0: SPI2."]
    Spi2  = 0,
    #[doc = "2: UHCI0."]
    Uhci0 = 2,
    #[doc = "3: I2S0."]
    I2s0  = 3,
    #[doc = "6: AES."]
    Aes   = 6,
    #[doc = "7: SHA."]
    Sha   = 7,
    #[doc = "8: ADC."]
    Adc   = 8,
    #[doc = "63: No peripheral connected (disconnected / reset default)."]
    None  = 63,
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
            0 => Some(PERI_OUT_SEL::Spi2),
            2 => Some(PERI_OUT_SEL::Uhci0),
            3 => Some(PERI_OUT_SEL::I2s0),
            6 => Some(PERI_OUT_SEL::Aes),
            7 => Some(PERI_OUT_SEL::Sha),
            8 => Some(PERI_OUT_SEL::Adc),
            63 => Some(PERI_OUT_SEL::None),
            _ => None,
        }
    }
    #[doc = "SPI2."]
    #[inline(always)]
    pub fn is_spi2(&self) -> bool {
        *self == PERI_OUT_SEL::Spi2
    }
    #[doc = "UHCI0."]
    #[inline(always)]
    pub fn is_uhci0(&self) -> bool {
        *self == PERI_OUT_SEL::Uhci0
    }
    #[doc = "I2S0."]
    #[inline(always)]
    pub fn is_i2s0(&self) -> bool {
        *self == PERI_OUT_SEL::I2s0
    }
    #[doc = "AES."]
    #[inline(always)]
    pub fn is_aes(&self) -> bool {
        *self == PERI_OUT_SEL::Aes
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
    #[doc = "SPI2."]
    #[inline(always)]
    pub fn spi2(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Spi2)
    }
    #[doc = "UHCI0."]
    #[inline(always)]
    pub fn uhci0(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Uhci0)
    }
    #[doc = "I2S0."]
    #[inline(always)]
    pub fn i2s0(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::I2s0)
    }
    #[doc = "AES."]
    #[inline(always)]
    pub fn aes(self) -> &'a mut REG::W {
        self.variant(PERI_OUT_SEL::Aes)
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
    #[doc = "Bits 0:5 - This register is used to select peripheral for Tx channel 0. 0:SPI2. 1: reserved. 2: UHCI0. 3: I2S0. 4: reserved. 5: reserved. 6: AES. 7: SHA. 8: ADC_DAC."]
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
    #[doc = "Bits 0:5 - This register is used to select peripheral for Tx channel 0. 0:SPI2. 1: reserved. 2: UHCI0. 3: I2S0. 4: reserved. 5: reserved. 6: AES. 7: SHA. 8: ADC_DAC."]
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
