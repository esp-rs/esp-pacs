#[doc = "Register `STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "current PWM timer0 counter direction, 0: increment 1: decrement\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DIRECTION {
    #[doc = "0: Timer is counting up."]
    Increase = 0,
    #[doc = "1: Timer is counting down."]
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
    #[doc = "Timer is counting up."]
    #[inline(always)]
    pub fn is_increase(&self) -> bool {
        *self == DIRECTION::Increase
    }
    #[doc = "Timer is counting down."]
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
    #[doc = "Bits 0:15 - current PWM timer0 counter value"]
    #[inline(always)]
    pub fn value(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16 - current PWM timer0 counter direction, 0: increment 1: decrement"]
    #[inline(always)]
    pub fn direction(&self) -> crate::BitReader<DIRECTION> {
        <crate::BitReader<DIRECTION>>::new(((self.bits >> 16) & 1) != 0)
    }
}
#[doc = "`STATUS` register"]
pub struct STATUS_SPEC;
unsafe impl crate::RegisterSpec for STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
