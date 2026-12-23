#[doc = "Register `STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DIRECTION {
    #[doc = "0: Counting up."]
    Increment = 0,
    #[doc = "1: Counting down."]
    Decrement = 1,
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
            false => DIRECTION::Increment,
            true => DIRECTION::Decrement,
        }
    }
    #[doc = "Counting up."]
    #[inline(always)]
    pub fn is_increment(&self) -> bool {
        *self == DIRECTION::Increment
    }
    #[doc = "Counting down."]
    #[inline(always)]
    pub fn is_decrement(&self) -> bool {
        *self == DIRECTION::Decrement
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn value(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16"]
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
