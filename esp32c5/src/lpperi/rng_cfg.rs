#[doc = "Register `RNG_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RNG_CFG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "enable rng xor rtc timer: bit(0) : enable rtc timer before crc Bit(1): enable rtc timer after crc\n\nValue on reset: 3"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RTC_TIMER_EN {
    #[doc = "0: Disable rng xor rtc timer"]
    Disable = 0,
    #[doc = "3: Enable rng xor rtc timer"]
    Enable  = 3,
}
impl From<RTC_TIMER_EN> for u8 {
    #[inline(always)]
    fn from(variant: RTC_TIMER_EN) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RTC_TIMER_EN {
    type Ux = u8;
}
impl crate::IsEnum for RTC_TIMER_EN {}
impl crate::FieldReader<RTC_TIMER_EN> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RTC_TIMER_EN> {
        match self.bits {
            0 => Some(RTC_TIMER_EN::Disable),
            3 => Some(RTC_TIMER_EN::Enable),
            _ => None,
        }
    }
    #[doc = "Disable rng xor rtc timer"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == RTC_TIMER_EN::Disable
    }
    #[doc = "Enable rng xor rtc timer"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == RTC_TIMER_EN::Enable
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, RTC_TIMER_EN>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Disable rng xor rtc timer"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut REG::W {
        self.variant(RTC_TIMER_EN::Disable)
    }
    #[doc = "Enable rng xor rtc timer"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut REG::W {
        self.variant(RTC_TIMER_EN::Enable)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - enable rng RO 1: enable RO 0: disable RO"]
    #[inline(always)]
    pub fn rng_sample_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:8 - configure rng timer clk div"]
    #[inline(always)]
    pub fn rng_timer_pscale(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0xff) as u8)
    }
    #[doc = "Bit 9 - enable rng xor async rng timer"]
    #[inline(always)]
    pub fn rng_timer_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:11 - enable rng xor rtc timer: bit(0) : enable rtc timer before crc Bit(1): enable rtc timer after crc"]
    #[inline(always)]
    pub fn rtc_timer_en(&self) -> crate::FieldReader<RTC_TIMER_EN> {
        <crate::FieldReader<RTC_TIMER_EN>>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 24:31 - get rng RO sample cnt"]
    #[inline(always)]
    pub fn rng_sample_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - enable rng RO 1: enable RO 0: disable RO"]
    #[inline(always)]
    pub fn rng_sample_enable(&mut self) -> crate::BitWriter<'_, RNG_CFG_SPEC> {
        <crate::BitWriter<'_, RNG_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:8 - configure rng timer clk div"]
    #[inline(always)]
    pub fn rng_timer_pscale(&mut self) -> crate::FieldWriter<'_, RNG_CFG_SPEC, 8> {
        <crate::FieldWriter<'_, RNG_CFG_SPEC, 8>>::new(self, 1)
    }
    #[doc = "Bit 9 - enable rng xor async rng timer"]
    #[inline(always)]
    pub fn rng_timer_en(&mut self) -> crate::BitWriter<'_, RNG_CFG_SPEC> {
        <crate::BitWriter<'_, RNG_CFG_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:11 - enable rng xor rtc timer: bit(0) : enable rtc timer before crc Bit(1): enable rtc timer after crc"]
    #[inline(always)]
    pub fn rtc_timer_en(&mut self) -> crate::FieldWriter<'_, RNG_CFG_SPEC, 2, RTC_TIMER_EN> {
        <crate::FieldWriter<'_, RNG_CFG_SPEC, 2, RTC_TIMER_EN>>::new(self, 10)
    }
}
#[doc = "`RNG_CFG` register"]
pub struct RNG_CFG_SPEC;
unsafe impl crate::RegisterSpec for RNG_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0ffe;
}
