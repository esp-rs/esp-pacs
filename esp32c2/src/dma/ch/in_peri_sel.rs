#[doc = "Register `IN_PERI_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IN_PERI_SEL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This register is used to select peripheral for Rx channel 0. 0:SPI2. 1: reserved. 2: UHCI0. 3: I2S0. 4: reserved. 5: reserved. 6: AES. 7: SHA. 8: ADC_DAC.\n\nValue on reset: 63"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PERI_IN_SEL {
    #[doc = "0: SPI2."]
    Spi2   = 0,
    #[doc = "2: Memory-to-memory / dummy-2 (IDF: UHCI0; marked reserved in TRM)."]
    Dummy2 = 2,
    #[doc = "7: SHA (TRM Table 2.4-1; marked reserved on RX in Register 2.30)."]
    Sha    = 7,
    #[doc = "8: Memory-to-memory / dummy-8 (IDF: ADC0; marked reserved in TRM)."]
    Dummy8 = 8,
    #[doc = "63: No peripheral connected (disconnected / reset default)."]
    None   = 63,
}
impl From<PERI_IN_SEL> for u8 {
    #[inline(always)]
    fn from(variant: PERI_IN_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PERI_IN_SEL {
    type Ux = u8;
}
impl crate::IsEnum for PERI_IN_SEL {}
impl crate::FieldReader<PERI_IN_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<PERI_IN_SEL> {
        match self.bits {
            0 => Some(PERI_IN_SEL::Spi2),
            2 => Some(PERI_IN_SEL::Dummy2),
            7 => Some(PERI_IN_SEL::Sha),
            8 => Some(PERI_IN_SEL::Dummy8),
            63 => Some(PERI_IN_SEL::None),
            _ => None,
        }
    }
    #[doc = "SPI2."]
    #[inline(always)]
    pub fn is_spi2(&self) -> bool {
        *self == PERI_IN_SEL::Spi2
    }
    #[doc = "Memory-to-memory / dummy-2 (IDF: UHCI0; marked reserved in TRM)."]
    #[inline(always)]
    pub fn is_dummy2(&self) -> bool {
        *self == PERI_IN_SEL::Dummy2
    }
    #[doc = "SHA (TRM Table 2.4-1; marked reserved on RX in Register 2.30)."]
    #[inline(always)]
    pub fn is_sha(&self) -> bool {
        *self == PERI_IN_SEL::Sha
    }
    #[doc = "Memory-to-memory / dummy-8 (IDF: ADC0; marked reserved in TRM)."]
    #[inline(always)]
    pub fn is_dummy8(&self) -> bool {
        *self == PERI_IN_SEL::Dummy8
    }
    #[doc = "No peripheral connected (disconnected / reset default)."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == PERI_IN_SEL::None
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 6, PERI_IN_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "SPI2."]
    #[inline(always)]
    pub fn spi2(self) -> &'a mut REG::W {
        self.variant(PERI_IN_SEL::Spi2)
    }
    #[doc = "Memory-to-memory / dummy-2 (IDF: UHCI0; marked reserved in TRM)."]
    #[inline(always)]
    pub fn dummy2(self) -> &'a mut REG::W {
        self.variant(PERI_IN_SEL::Dummy2)
    }
    #[doc = "SHA (TRM Table 2.4-1; marked reserved on RX in Register 2.30)."]
    #[inline(always)]
    pub fn sha(self) -> &'a mut REG::W {
        self.variant(PERI_IN_SEL::Sha)
    }
    #[doc = "Memory-to-memory / dummy-8 (IDF: ADC0; marked reserved in TRM)."]
    #[inline(always)]
    pub fn dummy8(self) -> &'a mut REG::W {
        self.variant(PERI_IN_SEL::Dummy8)
    }
    #[doc = "No peripheral connected (disconnected / reset default)."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(PERI_IN_SEL::None)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:5 - This register is used to select peripheral for Rx channel 0. 0:SPI2. 1: reserved. 2: UHCI0. 3: I2S0. 4: reserved. 5: reserved. 6: AES. 7: SHA. 8: ADC_DAC."]
    #[inline(always)]
    pub fn peri_in_sel(&self) -> crate::FieldReader<PERI_IN_SEL> {
        <crate::FieldReader<PERI_IN_SEL>>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - This register is used to select peripheral for Rx channel 0. 0:SPI2. 1: reserved. 2: UHCI0. 3: I2S0. 4: reserved. 5: reserved. 6: AES. 7: SHA. 8: ADC_DAC."]
    #[inline(always)]
    pub fn peri_in_sel(&mut self) -> crate::FieldWriter<'_, IN_PERI_SEL_SPEC, 6, PERI_IN_SEL> {
        <crate::FieldWriter<'_, IN_PERI_SEL_SPEC, 6, PERI_IN_SEL>>::new(self, 0)
    }
}
#[doc = "`IN_PERI_SEL` register"]
pub struct IN_PERI_SEL_SPEC;
unsafe impl crate::RegisterSpec for IN_PERI_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3f;
}
