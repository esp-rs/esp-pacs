#[doc = "Register `TOUCH_PAD0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_PAD0` writer"]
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
#[doc = "the driver strength of the pad\n\nValue on reset: 2"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DRIVE_STRENGTH {
    #[doc = "0: Weakest drive strength (~5 mA)."]
    Ma5  = 0,
    #[doc = "1: Low drive strength (~10 mA)."]
    Ma10 = 1,
    #[doc = "2: Default drive strength (~20 mA)."]
    Ma20 = 2,
    #[doc = "3: Strongest drive strength (~40 mA)."]
    Ma40 = 3,
}
impl From<DRIVE_STRENGTH> for u8 {
    #[inline(always)]
    fn from(variant: DRIVE_STRENGTH) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for DRIVE_STRENGTH {
    type Ux = u8;
}
impl crate::IsEnum for DRIVE_STRENGTH {}
impl crate::FieldReader<DRIVE_STRENGTH> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DRIVE_STRENGTH {
        match self.bits {
            0 => DRIVE_STRENGTH::Ma5,
            1 => DRIVE_STRENGTH::Ma10,
            2 => DRIVE_STRENGTH::Ma20,
            3 => DRIVE_STRENGTH::Ma40,
            _ => unreachable!(),
        }
    }
    #[doc = "Weakest drive strength (~5 mA)."]
    #[inline(always)]
    pub fn is_ma5(&self) -> bool {
        *self == DRIVE_STRENGTH::Ma5
    }
    #[doc = "Low drive strength (~10 mA)."]
    #[inline(always)]
    pub fn is_ma10(&self) -> bool {
        *self == DRIVE_STRENGTH::Ma10
    }
    #[doc = "Default drive strength (~20 mA)."]
    #[inline(always)]
    pub fn is_ma20(&self) -> bool {
        *self == DRIVE_STRENGTH::Ma20
    }
    #[doc = "Strongest drive strength (~40 mA)."]
    #[inline(always)]
    pub fn is_ma40(&self) -> bool {
        *self == DRIVE_STRENGTH::Ma40
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, DRIVE_STRENGTH, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Weakest drive strength (~5 mA)."]
    #[inline(always)]
    pub fn ma5(self) -> &'a mut REG::W {
        self.variant(DRIVE_STRENGTH::Ma5)
    }
    #[doc = "Low drive strength (~10 mA)."]
    #[inline(always)]
    pub fn ma10(self) -> &'a mut REG::W {
        self.variant(DRIVE_STRENGTH::Ma10)
    }
    #[doc = "Default drive strength (~20 mA)."]
    #[inline(always)]
    pub fn ma20(self) -> &'a mut REG::W {
        self.variant(DRIVE_STRENGTH::Ma20)
    }
    #[doc = "Strongest drive strength (~40 mA)."]
    #[inline(always)]
    pub fn ma40(self) -> &'a mut REG::W {
        self.variant(DRIVE_STRENGTH::Ma40)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 12 - connect the rtc pad input to digital pad input Ó0Ó is availbale GPIO4"]
    #[inline(always)]
    pub fn to_gpio(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - the input enable of the pad"]
    #[inline(always)]
    pub fn fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - the output enable of the pad in sleep status"]
    #[inline(always)]
    pub fn slp_oe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - the input enable of the pad in sleep status"]
    #[inline(always)]
    pub fn slp_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - the sleep status selection signal of the pad"]
    #[inline(always)]
    pub fn slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:18 - the functional selection signal of the pad"]
    #[inline(always)]
    pub fn fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bit 19 - Ò1Ó select the digital function Ó0Óslection the rtc function"]
    #[inline(always)]
    pub fn mux_sel(&self) -> crate::BitReader {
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
    #[doc = "Bit 27 - the pull up enable of the pad"]
    #[inline(always)]
    pub fn rue(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - the pull down enable of the pad"]
    #[inline(always)]
    pub fn rde(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 29:30 - the driver strength of the pad"]
    #[inline(always)]
    pub fn drv(&self) -> crate::FieldReader<DRIVE_STRENGTH> {
        <crate::FieldReader<DRIVE_STRENGTH>>::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31 - hold the current value of the output when setting the hold to Ò1Ó"]
    #[inline(always)]
    pub fn hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 12 - connect the rtc pad input to digital pad input Ó0Ó is availbale GPIO4"]
    #[inline(always)]
    pub fn to_gpio(&mut self) -> crate::BitWriter<'_, TOUCH_PAD0_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - the input enable of the pad"]
    #[inline(always)]
    pub fn fun_ie(&mut self) -> crate::BitWriter<'_, TOUCH_PAD0_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - the output enable of the pad in sleep status"]
    #[inline(always)]
    pub fn slp_oe(&mut self) -> crate::BitWriter<'_, TOUCH_PAD0_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - the input enable of the pad in sleep status"]
    #[inline(always)]
    pub fn slp_ie(&mut self) -> crate::BitWriter<'_, TOUCH_PAD0_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD0_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - the sleep status selection signal of the pad"]
    #[inline(always)]
    pub fn slp_sel(&mut self) -> crate::BitWriter<'_, TOUCH_PAD0_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD0_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:18 - the functional selection signal of the pad"]
    #[inline(always)]
    pub fn fun_sel(&mut self) -> crate::FieldWriter<'_, TOUCH_PAD0_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_PAD0_SPEC, 2>>::new(self, 17)
    }
    #[doc = "Bit 19 - Ò1Ó select the digital function Ó0Óslection the rtc function"]
    #[inline(always)]
    pub fn mux_sel(&mut self) -> crate::BitWriter<'_, TOUCH_PAD0_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD0_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - touch sensor power on."]
    #[inline(always)]
    pub fn xpd(&mut self) -> crate::BitWriter<'_, TOUCH_PAD0_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD0_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - default touch sensor tie option. 0: tie low 1: tie high."]
    #[inline(always)]
    pub fn tie_opt(&mut self) -> crate::BitWriter<'_, TOUCH_PAD0_SPEC, TIE_OPT> {
        <crate::BitWriter<'_, TOUCH_PAD0_SPEC, TIE_OPT>>::new(self, 21)
    }
    #[doc = "Bit 22 - start touch sensor."]
    #[inline(always)]
    pub fn start(&mut self) -> crate::BitWriter<'_, TOUCH_PAD0_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD0_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:25 - touch sensor slope control. 3-bit for each touch panel default 100."]
    #[inline(always)]
    pub fn dac(&mut self) -> crate::FieldWriter<'_, TOUCH_PAD0_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_PAD0_SPEC, 3>>::new(self, 23)
    }
    #[doc = "Bit 27 - the pull up enable of the pad"]
    #[inline(always)]
    pub fn rue(&mut self) -> crate::BitWriter<'_, TOUCH_PAD0_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD0_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - the pull down enable of the pad"]
    #[inline(always)]
    pub fn rde(&mut self) -> crate::BitWriter<'_, TOUCH_PAD0_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD0_SPEC>>::new(self, 28)
    }
    #[doc = "Bits 29:30 - the driver strength of the pad"]
    #[inline(always)]
    pub fn drv(
        &mut self,
    ) -> crate::FieldWriter<'_, TOUCH_PAD0_SPEC, 2, DRIVE_STRENGTH, crate::Safe> {
        <crate::FieldWriter<'_, TOUCH_PAD0_SPEC, 2, DRIVE_STRENGTH, crate::Safe>>::new(self, 29)
    }
    #[doc = "Bit 31 - hold the current value of the output when setting the hold to Ò1Ó"]
    #[inline(always)]
    pub fn hold(&mut self) -> crate::BitWriter<'_, TOUCH_PAD0_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD0_SPEC>>::new(self, 31)
    }
}
#[doc = "`TOUCH_PAD0` register"]
pub struct TOUCH_PAD0_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_PAD0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x5200_0000;
}
