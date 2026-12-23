#[doc = "Register `FILTER_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FILTER_CTRL1` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Factor of saradc filter1\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FILTER_FACTOR {
    #[doc = "0: IIR filter disabled."]
    Disabled = 0,
    #[doc = "1: IIR filter coefficient 2."]
    Coeff2   = 1,
    #[doc = "2: IIR filter coefficient 4."]
    Coeff4   = 2,
    #[doc = "3: IIR filter coefficient 8."]
    Coeff8   = 3,
    #[doc = "4: IIR filter coefficient 16."]
    Coeff16  = 4,
    #[doc = "5: IIR filter coefficient 32."]
    Coeff32  = 5,
    #[doc = "6: IIR filter coefficient 64."]
    Coeff64  = 6,
}
impl From<FILTER_FACTOR> for u8 {
    #[inline(always)]
    fn from(variant: FILTER_FACTOR) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for FILTER_FACTOR {
    type Ux = u8;
}
impl crate::IsEnum for FILTER_FACTOR {}
impl crate::FieldReader<FILTER_FACTOR> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<FILTER_FACTOR> {
        match self.bits {
            0 => Some(FILTER_FACTOR::Disabled),
            1 => Some(FILTER_FACTOR::Coeff2),
            2 => Some(FILTER_FACTOR::Coeff4),
            3 => Some(FILTER_FACTOR::Coeff8),
            4 => Some(FILTER_FACTOR::Coeff16),
            5 => Some(FILTER_FACTOR::Coeff32),
            6 => Some(FILTER_FACTOR::Coeff64),
            _ => None,
        }
    }
    #[doc = "IIR filter disabled."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == FILTER_FACTOR::Disabled
    }
    #[doc = "IIR filter coefficient 2."]
    #[inline(always)]
    pub fn is_coeff2(&self) -> bool {
        *self == FILTER_FACTOR::Coeff2
    }
    #[doc = "IIR filter coefficient 4."]
    #[inline(always)]
    pub fn is_coeff4(&self) -> bool {
        *self == FILTER_FACTOR::Coeff4
    }
    #[doc = "IIR filter coefficient 8."]
    #[inline(always)]
    pub fn is_coeff8(&self) -> bool {
        *self == FILTER_FACTOR::Coeff8
    }
    #[doc = "IIR filter coefficient 16."]
    #[inline(always)]
    pub fn is_coeff16(&self) -> bool {
        *self == FILTER_FACTOR::Coeff16
    }
    #[doc = "IIR filter coefficient 32."]
    #[inline(always)]
    pub fn is_coeff32(&self) -> bool {
        *self == FILTER_FACTOR::Coeff32
    }
    #[doc = "IIR filter coefficient 64."]
    #[inline(always)]
    pub fn is_coeff64(&self) -> bool {
        *self == FILTER_FACTOR::Coeff64
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, FILTER_FACTOR>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "IIR filter disabled."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut REG::W {
        self.variant(FILTER_FACTOR::Disabled)
    }
    #[doc = "IIR filter coefficient 2."]
    #[inline(always)]
    pub fn coeff2(self) -> &'a mut REG::W {
        self.variant(FILTER_FACTOR::Coeff2)
    }
    #[doc = "IIR filter coefficient 4."]
    #[inline(always)]
    pub fn coeff4(self) -> &'a mut REG::W {
        self.variant(FILTER_FACTOR::Coeff4)
    }
    #[doc = "IIR filter coefficient 8."]
    #[inline(always)]
    pub fn coeff8(self) -> &'a mut REG::W {
        self.variant(FILTER_FACTOR::Coeff8)
    }
    #[doc = "IIR filter coefficient 16."]
    #[inline(always)]
    pub fn coeff16(self) -> &'a mut REG::W {
        self.variant(FILTER_FACTOR::Coeff16)
    }
    #[doc = "IIR filter coefficient 32."]
    #[inline(always)]
    pub fn coeff32(self) -> &'a mut REG::W {
        self.variant(FILTER_FACTOR::Coeff32)
    }
    #[doc = "IIR filter coefficient 64."]
    #[inline(always)]
    pub fn coeff64(self) -> &'a mut REG::W {
        self.variant(FILTER_FACTOR::Coeff64)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 26:28 - Factor of saradc filter1"]
    #[inline(always)]
    pub fn filter_factor1(&self) -> crate::FieldReader<FILTER_FACTOR> {
        <crate::FieldReader<FILTER_FACTOR>>::new(((self.bits >> 26) & 7) as u8)
    }
    #[doc = "Bits 29:31 - Factor of saradc filter0"]
    #[inline(always)]
    pub fn filter_factor0(&self) -> crate::FieldReader<FILTER_FACTOR> {
        <crate::FieldReader<FILTER_FACTOR>>::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 26:28 - Factor of saradc filter1"]
    #[inline(always)]
    pub fn filter_factor1(
        &mut self,
    ) -> crate::FieldWriter<'_, FILTER_CTRL1_SPEC, 3, FILTER_FACTOR> {
        <crate::FieldWriter<'_, FILTER_CTRL1_SPEC, 3, FILTER_FACTOR>>::new(self, 26)
    }
    #[doc = "Bits 29:31 - Factor of saradc filter0"]
    #[inline(always)]
    pub fn filter_factor0(
        &mut self,
    ) -> crate::FieldWriter<'_, FILTER_CTRL1_SPEC, 3, FILTER_FACTOR> {
        <crate::FieldWriter<'_, FILTER_CTRL1_SPEC, 3, FILTER_FACTOR>>::new(self, 29)
    }
}
#[doc = "`FILTER_CTRL1` register"]
pub struct FILTER_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for FILTER_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
