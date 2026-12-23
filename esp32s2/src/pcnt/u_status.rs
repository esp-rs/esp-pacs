#[doc = "Register `U%s_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "The pulse counter status of PCNT_U%s corresponding to 0. 0: pulse counter decreases from positive to 0. 1: pulse counter increases from negative to 0. 2: pulse counter is negative. 3: pulse counter is positive.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ZERO_MODE {
    #[doc = "0: Pulse counter decreased from positive to 0."]
    PosToZero = 0,
    #[doc = "1: Pulse counter increased from negative to 0."]
    NegToZero = 1,
    #[doc = "2: Pulse counter crossed from negative to positive (TRM: counter is negative)."]
    NegToPos  = 2,
    #[doc = "3: Pulse counter crossed from positive to negative (TRM: counter is positive)."]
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
    #[doc = "Pulse counter decreased from positive to 0."]
    #[inline(always)]
    pub fn is_pos_to_zero(&self) -> bool {
        *self == ZERO_MODE::PosToZero
    }
    #[doc = "Pulse counter increased from negative to 0."]
    #[inline(always)]
    pub fn is_neg_to_zero(&self) -> bool {
        *self == ZERO_MODE::NegToZero
    }
    #[doc = "Pulse counter crossed from negative to positive (TRM: counter is negative)."]
    #[inline(always)]
    pub fn is_neg_to_pos(&self) -> bool {
        *self == ZERO_MODE::NegToPos
    }
    #[doc = "Pulse counter crossed from positive to negative (TRM: counter is positive)."]
    #[inline(always)]
    pub fn is_pos_to_neg(&self) -> bool {
        *self == ZERO_MODE::PosToNeg
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - The pulse counter status of PCNT_U%s corresponding to 0. 0: pulse counter decreases from positive to 0. 1: pulse counter increases from negative to 0. 2: pulse counter is negative. 3: pulse counter is positive."]
    #[inline(always)]
    pub fn zero_mode(&self) -> crate::FieldReader<ZERO_MODE> {
        <crate::FieldReader<ZERO_MODE>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - The latched value of thres1 event of PCNT_U%s when threshold event interrupt is valid. 1: the current pulse counter equals to thres1 and thres1 event is valid. 0: others."]
    #[inline(always)]
    pub fn thres1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The latched value of thres0 event of PCNT_U%s when threshold event interrupt is valid. 1: the current pulse counter equals to thres0 and thres0 event is valid. 0: others."]
    #[inline(always)]
    pub fn thres0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The latched value of low limit event of PCNT_U%s when threshold event interrupt is valid. 1: the current pulse counter equals to thr_l_lim and low limit event is valid. 0: others."]
    #[inline(always)]
    pub fn l_lim(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The latched value of high limit event of PCNT_U%s when threshold event interrupt is valid. 1: the current pulse counter equals to thr_h_lim and high limit event is valid. 0: others."]
    #[inline(always)]
    pub fn h_lim(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The latched value of zero threshold event of PCNT_U%s when threshold event interrupt is valid. 1: the current pulse counter equals to 0 and zero threshold event is valid. 0: others."]
    #[inline(always)]
    pub fn zero(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
}
#[doc = "`U%s_STATUS` register"]
pub struct U_STATUS_SPEC;
unsafe impl crate::RegisterSpec for U_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
