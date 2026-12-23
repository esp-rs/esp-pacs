#[doc = "Register `IN_SCRAMBLE_CH0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IN_SCRAMBLE_CH0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Scramble data before color convert : 0 : BYTE2-1-0 1 : BYTE2-0-1 2 : BYTE1-0-2 3 : BYTE1-2-0 4 : BYTE0-2-1 5 : BYTE0-1-2\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SCRAMBLE_ORDER {
    #[doc = "0: BYTE2-1-0 (no scramble)."]
    Byte210 = 0,
    #[doc = "1: BYTE2-0-1."]
    Byte201 = 1,
    #[doc = "2: BYTE1-0-2."]
    Byte102 = 2,
    #[doc = "3: BYTE1-2-0."]
    Byte120 = 3,
    #[doc = "4: BYTE0-2-1."]
    Byte021 = 4,
    #[doc = "5: BYTE0-1-2."]
    Byte012 = 5,
}
impl From<SCRAMBLE_ORDER> for u8 {
    #[inline(always)]
    fn from(variant: SCRAMBLE_ORDER) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SCRAMBLE_ORDER {
    type Ux = u8;
}
impl crate::IsEnum for SCRAMBLE_ORDER {}
impl crate::FieldReader<SCRAMBLE_ORDER> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SCRAMBLE_ORDER> {
        match self.bits {
            0 => Some(SCRAMBLE_ORDER::Byte210),
            1 => Some(SCRAMBLE_ORDER::Byte201),
            2 => Some(SCRAMBLE_ORDER::Byte102),
            3 => Some(SCRAMBLE_ORDER::Byte120),
            4 => Some(SCRAMBLE_ORDER::Byte021),
            5 => Some(SCRAMBLE_ORDER::Byte012),
            _ => None,
        }
    }
    #[doc = "BYTE2-1-0 (no scramble)."]
    #[inline(always)]
    pub fn is_byte210(&self) -> bool {
        *self == SCRAMBLE_ORDER::Byte210
    }
    #[doc = "BYTE2-0-1."]
    #[inline(always)]
    pub fn is_byte201(&self) -> bool {
        *self == SCRAMBLE_ORDER::Byte201
    }
    #[doc = "BYTE1-0-2."]
    #[inline(always)]
    pub fn is_byte102(&self) -> bool {
        *self == SCRAMBLE_ORDER::Byte102
    }
    #[doc = "BYTE1-2-0."]
    #[inline(always)]
    pub fn is_byte120(&self) -> bool {
        *self == SCRAMBLE_ORDER::Byte120
    }
    #[doc = "BYTE0-2-1."]
    #[inline(always)]
    pub fn is_byte021(&self) -> bool {
        *self == SCRAMBLE_ORDER::Byte021
    }
    #[doc = "BYTE0-1-2."]
    #[inline(always)]
    pub fn is_byte012(&self) -> bool {
        *self == SCRAMBLE_ORDER::Byte012
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, SCRAMBLE_ORDER>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "BYTE2-1-0 (no scramble)."]
    #[inline(always)]
    pub fn byte210(self) -> &'a mut REG::W {
        self.variant(SCRAMBLE_ORDER::Byte210)
    }
    #[doc = "BYTE2-0-1."]
    #[inline(always)]
    pub fn byte201(self) -> &'a mut REG::W {
        self.variant(SCRAMBLE_ORDER::Byte201)
    }
    #[doc = "BYTE1-0-2."]
    #[inline(always)]
    pub fn byte102(self) -> &'a mut REG::W {
        self.variant(SCRAMBLE_ORDER::Byte102)
    }
    #[doc = "BYTE1-2-0."]
    #[inline(always)]
    pub fn byte120(self) -> &'a mut REG::W {
        self.variant(SCRAMBLE_ORDER::Byte120)
    }
    #[doc = "BYTE0-2-1."]
    #[inline(always)]
    pub fn byte021(self) -> &'a mut REG::W {
        self.variant(SCRAMBLE_ORDER::Byte021)
    }
    #[doc = "BYTE0-1-2."]
    #[inline(always)]
    pub fn byte012(self) -> &'a mut REG::W {
        self.variant(SCRAMBLE_ORDER::Byte012)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Scramble data before color convert : 0 : BYTE2-1-0 1 : BYTE2-0-1 2 : BYTE1-0-2 3 : BYTE1-2-0 4 : BYTE0-2-1 5 : BYTE0-1-2"]
    #[inline(always)]
    pub fn in_scramble_sel_pre_ch(&self) -> crate::FieldReader<SCRAMBLE_ORDER> {
        <crate::FieldReader<SCRAMBLE_ORDER>>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - Scramble data after color convert : 0 : BYTE2-1-0 1 : BYTE2-0-1 2 : BYTE1-0-2 3 : BYTE1-2-0 4 : BYTE0-2-1 5 : BYTE0-1-2"]
    #[inline(always)]
    pub fn in_scramble_sel_post_ch(&self) -> crate::FieldReader<SCRAMBLE_ORDER> {
        <crate::FieldReader<SCRAMBLE_ORDER>>::new(((self.bits >> 3) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Scramble data before color convert : 0 : BYTE2-1-0 1 : BYTE2-0-1 2 : BYTE1-0-2 3 : BYTE1-2-0 4 : BYTE0-2-1 5 : BYTE0-1-2"]
    #[inline(always)]
    pub fn in_scramble_sel_pre_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, IN_SCRAMBLE_CH0_SPEC, 3, SCRAMBLE_ORDER> {
        <crate::FieldWriter<'_, IN_SCRAMBLE_CH0_SPEC, 3, SCRAMBLE_ORDER>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - Scramble data after color convert : 0 : BYTE2-1-0 1 : BYTE2-0-1 2 : BYTE1-0-2 3 : BYTE1-2-0 4 : BYTE0-2-1 5 : BYTE0-1-2"]
    #[inline(always)]
    pub fn in_scramble_sel_post_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, IN_SCRAMBLE_CH0_SPEC, 3, SCRAMBLE_ORDER> {
        <crate::FieldWriter<'_, IN_SCRAMBLE_CH0_SPEC, 3, SCRAMBLE_ORDER>>::new(self, 3)
    }
}
#[doc = "`IN_SCRAMBLE_CH0` register"]
pub struct IN_SCRAMBLE_CH0_SPEC;
unsafe impl crate::RegisterSpec for IN_SCRAMBLE_CH0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
