#[doc = "Register `U%s_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `U%s_STATUS` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ZERO_MODE {
    #[doc = "0: Counter decreased from positive to 0."]
    PosToZero = 0,
    #[doc = "1: Counter increased from negative to 0."]
    NegToZero = 1,
    #[doc = "2: Counter crossed 0 from negative to positive."]
    NegToPos  = 2,
    #[doc = "3: Counter crossed 0 from positive to negative."]
    PosToNeg  = 3,
}
impl From<ZERO_MODE> for u8 {
    #[inline(always)]
    fn from(variant: ZERO_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for ZERO_MODE {
    type Ux = u8;
}
impl crate::IsEnum for ZERO_MODE {}
impl crate::FieldReader<ZERO_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> ZERO_MODE {
        match self.bits {
            0 => ZERO_MODE::PosToZero,
            1 => ZERO_MODE::NegToZero,
            2 => ZERO_MODE::NegToPos,
            3 => ZERO_MODE::PosToNeg,
            _ => unreachable!(),
        }
    }
    #[doc = "Counter decreased from positive to 0."]
    #[inline(always)]
    pub fn is_pos_to_zero(&self) -> bool {
        *self == ZERO_MODE::PosToZero
    }
    #[doc = "Counter increased from negative to 0."]
    #[inline(always)]
    pub fn is_neg_to_zero(&self) -> bool {
        *self == ZERO_MODE::NegToZero
    }
    #[doc = "Counter crossed 0 from negative to positive."]
    #[inline(always)]
    pub fn is_neg_to_pos(&self) -> bool {
        *self == ZERO_MODE::NegToPos
    }
    #[doc = "Counter crossed 0 from positive to negative."]
    #[inline(always)]
    pub fn is_pos_to_neg(&self) -> bool {
        *self == ZERO_MODE::PosToNeg
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, ZERO_MODE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Counter decreased from positive to 0."]
    #[inline(always)]
    pub fn pos_to_zero(self) -> &'a mut REG::W {
        self.variant(ZERO_MODE::PosToZero)
    }
    #[doc = "Counter increased from negative to 0."]
    #[inline(always)]
    pub fn neg_to_zero(self) -> &'a mut REG::W {
        self.variant(ZERO_MODE::NegToZero)
    }
    #[doc = "Counter crossed 0 from negative to positive."]
    #[inline(always)]
    pub fn neg_to_pos(self) -> &'a mut REG::W {
        self.variant(ZERO_MODE::NegToPos)
    }
    #[doc = "Counter crossed 0 from positive to negative."]
    #[inline(always)]
    pub fn pos_to_neg(self) -> &'a mut REG::W {
        self.variant(ZERO_MODE::PosToNeg)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn core_status(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn zero_mode(&self) -> crate::FieldReader<ZERO_MODE> {
        <crate::FieldReader<ZERO_MODE>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn thres1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn thres0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn l_lim(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn h_lim(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn zero(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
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
    pub fn zero_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, U_STATUS_SPEC, 2, ZERO_MODE, crate::Safe> {
        <crate::FieldWriter<'_, U_STATUS_SPEC, 2, ZERO_MODE, crate::Safe>>::new(self, 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn thres1(&mut self) -> crate::BitWriter<'_, U_STATUS_SPEC> {
        <crate::BitWriter<'_, U_STATUS_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn thres0(&mut self) -> crate::BitWriter<'_, U_STATUS_SPEC> {
        <crate::BitWriter<'_, U_STATUS_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn l_lim(&mut self) -> crate::BitWriter<'_, U_STATUS_SPEC> {
        <crate::BitWriter<'_, U_STATUS_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn h_lim(&mut self) -> crate::BitWriter<'_, U_STATUS_SPEC> {
        <crate::BitWriter<'_, U_STATUS_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn zero(&mut self) -> crate::BitWriter<'_, U_STATUS_SPEC> {
        <crate::BitWriter<'_, U_STATUS_SPEC>>::new(self, 6)
    }
}
#[doc = "`U%s_STATUS` register"]
pub struct U_STATUS_SPEC;
unsafe impl crate::RegisterSpec for U_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
