#[doc = "Register `TIMER%s_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Represents current PWM timer%s counter direction.\\\\0: Increment\\\\1: Decrement\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DIRECTION {
    #[doc = "0: Timer is increasing."]
    Increase = 0,
    #[doc = "1: Timer is decreasing."]
    Decrease = 1,
}
impl From<DIRECTION> for bool {
    #[inline(always)]
    fn from(variant: DIRECTION) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<DIRECTION> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DIRECTION {
        match self.bits {
            false => DIRECTION::Increase,
            true => DIRECTION::Decrease,
        }
    }
    #[doc = "Timer is increasing."]
    #[inline(always)]
    pub fn is_increase(&self) -> bool {
        *self == DIRECTION::Increase
    }
    #[doc = "Timer is decreasing."]
    #[inline(always)]
    pub fn is_decrease(&self) -> bool {
        *self == DIRECTION::Decrease
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:15 - Represents current PWM timer%s counter value."]
    #[inline(always)]
    pub fn timer_value(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16 - Represents current PWM timer%s counter direction.\\\\0: Increment\\\\1: Decrement"]
    #[inline(always)]
    pub fn timer_direction(&self) -> crate::BitReader<DIRECTION> {
        <crate::BitReader<DIRECTION>>::new(((self.bits >> 16) & 1) != 0)
    }
}
#[doc = "`TIMER%s_STATUS` register"]
pub struct TIMER_STATUS_SPEC;
unsafe impl crate::RegisterSpec for TIMER_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
