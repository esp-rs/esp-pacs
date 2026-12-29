#[doc = "Register `TOUCH_PAD8` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_PAD8` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "default touch sensor tie option. 0: tie low 1: tie high.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TIE_OPT {
    #[doc = "0: Tie low (start charging from low level)."]
    Low  = 0,
    #[doc = "1: Tie high (start charging from high level)."]
    High = 1,
}
impl From<TIE_OPT> for bool {
    #[inline(always)]
    fn from(variant: TIE_OPT) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<TIE_OPT> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TIE_OPT {
        match self.bits {
            false => TIE_OPT::Low,
            true => TIE_OPT::High,
        }
    }
    #[doc = "Tie low (start charging from low level)."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == TIE_OPT::Low
    }
    #[doc = "Tie high (start charging from high level)."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == TIE_OPT::High
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, TIE_OPT>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Tie low (start charging from low level)."]
    #[inline(always)]
    pub fn low(self) -> &'a mut REG::W {
        self.variant(TIE_OPT::Low)
    }
    #[doc = "Tie high (start charging from high level)."]
    #[inline(always)]
    pub fn high(self) -> &'a mut REG::W {
        self.variant(TIE_OPT::High)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 19 - connect the rtc pad input to digital pad input Ó0Ó is availbale"]
    #[inline(always)]
    pub fn to_gpio(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - touch sensor power on."]
    #[inline(always)]
    pub fn xpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - default touch sensor tie option. 0: tie low 1: tie high."]
    #[inline(always)]
    pub fn tie_opt(&self) -> crate::BitReader<TIE_OPT> {
        <crate::BitReader<TIE_OPT>>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - start touch sensor."]
    #[inline(always)]
    pub fn start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:25 - touch sensor slope control. 3-bit for each touch panel default 100."]
    #[inline(always)]
    pub fn dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 19 - connect the rtc pad input to digital pad input Ó0Ó is availbale"]
    #[inline(always)]
    pub fn to_gpio(&mut self) -> crate::BitWriter<'_, TOUCH_PAD8_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD8_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - touch sensor power on."]
    #[inline(always)]
    pub fn xpd(&mut self) -> crate::BitWriter<'_, TOUCH_PAD8_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD8_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - default touch sensor tie option. 0: tie low 1: tie high."]
    #[inline(always)]
    pub fn tie_opt(&mut self) -> crate::BitWriter<'_, TOUCH_PAD8_SPEC, TIE_OPT> {
        <crate::BitWriter<'_, TOUCH_PAD8_SPEC, TIE_OPT>>::new(self, 21)
    }
    #[doc = "Bit 22 - start touch sensor."]
    #[inline(always)]
    pub fn start(&mut self) -> crate::BitWriter<'_, TOUCH_PAD8_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD8_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:25 - touch sensor slope control. 3-bit for each touch panel default 100."]
    #[inline(always)]
    pub fn dac(&mut self) -> crate::FieldWriter<'_, TOUCH_PAD8_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_PAD8_SPEC, 3>>::new(self, 23)
    }
}
#[doc = "`TOUCH_PAD8` register"]
pub struct TOUCH_PAD8_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_PAD8_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0200_0000;
}
