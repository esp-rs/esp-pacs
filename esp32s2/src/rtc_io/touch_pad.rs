#[doc = "Register `TOUCH_PAD%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_PAD%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "The tie option of touch sensor. 0: tie low. 1: tie high.\n\nValue on reset: 0"]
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
#[doc = "Select the drive strength of the pad. 0: ~5 mA. 1: ~10 mA. 2: ~20 mA. 3: ~40 mA.\n\nValue on reset: 2"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DRV {
    #[doc = "0: 5 mA drive strength."]
    Ma5  = 0,
    #[doc = "1: 10 mA drive strength."]
    Ma10 = 1,
    #[doc = "2: 20 mA drive strength."]
    Ma20 = 2,
    #[doc = "3: 40 mA drive strength."]
    Ma40 = 3,
}
impl From<DRV> for u8 {
    #[inline(always)]
    fn from(variant: DRV) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for DRV {
    type Ux = u8;
}
impl crate::IsEnum for DRV {}
impl crate::FieldReader<DRV> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DRV {
        match self.bits {
            0 => DRV::Ma5,
            1 => DRV::Ma10,
            2 => DRV::Ma20,
            3 => DRV::Ma40,
            _ => unreachable!(),
        }
    }
    #[doc = "5 mA drive strength."]
    #[inline(always)]
    pub fn is_ma5(&self) -> bool {
        *self == DRV::Ma5
    }
    #[doc = "10 mA drive strength."]
    #[inline(always)]
    pub fn is_ma10(&self) -> bool {
        *self == DRV::Ma10
    }
    #[doc = "20 mA drive strength."]
    #[inline(always)]
    pub fn is_ma20(&self) -> bool {
        *self == DRV::Ma20
    }
    #[doc = "40 mA drive strength."]
    #[inline(always)]
    pub fn is_ma40(&self) -> bool {
        *self == DRV::Ma40
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, DRV, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "5 mA drive strength."]
    #[inline(always)]
    pub fn ma5(self) -> &'a mut REG::W {
        self.variant(DRV::Ma5)
    }
    #[doc = "10 mA drive strength."]
    #[inline(always)]
    pub fn ma10(self) -> &'a mut REG::W {
        self.variant(DRV::Ma10)
    }
    #[doc = "20 mA drive strength."]
    #[inline(always)]
    pub fn ma20(self) -> &'a mut REG::W {
        self.variant(DRV::Ma20)
    }
    #[doc = "40 mA drive strength."]
    #[inline(always)]
    pub fn ma40(self) -> &'a mut REG::W {
        self.variant(DRV::Ma40)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 13 - Input enable in normal execution."]
    #[inline(always)]
    pub fn fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Output enable in sleep mode."]
    #[inline(always)]
    pub fn slp_oe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Input enable in sleep mode."]
    #[inline(always)]
    pub fn slp_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - 0: no sleep mode. 1: enable sleep mode."]
    #[inline(always)]
    pub fn slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:18 - Function selection."]
    #[inline(always)]
    pub fn fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bit 19 - Connect the RTC pad input to digital pad input. 0 is available."]
    #[inline(always)]
    pub fn mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Touch sensor power on."]
    #[inline(always)]
    pub fn xpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - The tie option of touch sensor. 0: tie low. 1: tie high."]
    #[inline(always)]
    pub fn tie_opt(&self) -> crate::BitReader<TIE_OPT> {
        <crate::BitReader<TIE_OPT>>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Start touch sensor."]
    #[inline(always)]
    pub fn start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:25 - Touch sensor slope control. 3-bit for each touch pad, defaults to 0x4."]
    #[inline(always)]
    pub fn dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 7) as u8)
    }
    #[doc = "Bit 27 - Pull-down enable of the pad. 1: internal pull-down enabled. 0: internal pull-down disabled."]
    #[inline(always)]
    pub fn rue(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Pull-up enable of the pad. 1: internal pull-up enabled. 0: internal pull-up disabled."]
    #[inline(always)]
    pub fn rde(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 29:30 - Select the drive strength of the pad. 0: ~5 mA. 1: ~10 mA. 2: ~20 mA. 3: ~40 mA."]
    #[inline(always)]
    pub fn drv(&self) -> crate::FieldReader<DRV> {
        <crate::FieldReader<DRV>>::new(((self.bits >> 29) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 13 - Input enable in normal execution."]
    #[inline(always)]
    pub fn fun_ie(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Output enable in sleep mode."]
    #[inline(always)]
    pub fn slp_oe(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Input enable in sleep mode."]
    #[inline(always)]
    pub fn slp_ie(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - 0: no sleep mode. 1: enable sleep mode."]
    #[inline(always)]
    pub fn slp_sel(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:18 - Function selection."]
    #[inline(always)]
    pub fn fun_sel(&mut self) -> crate::FieldWriter<'_, TOUCH_PAD_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_PAD_SPEC, 2>>::new(self, 17)
    }
    #[doc = "Bit 19 - Connect the RTC pad input to digital pad input. 0 is available."]
    #[inline(always)]
    pub fn mux_sel(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Touch sensor power on."]
    #[inline(always)]
    pub fn xpd(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - The tie option of touch sensor. 0: tie low. 1: tie high."]
    #[inline(always)]
    pub fn tie_opt(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC, TIE_OPT> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC, TIE_OPT>>::new(self, 21)
    }
    #[doc = "Bit 22 - Start touch sensor."]
    #[inline(always)]
    pub fn start(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:25 - Touch sensor slope control. 3-bit for each touch pad, defaults to 0x4."]
    #[inline(always)]
    pub fn dac(&mut self) -> crate::FieldWriter<'_, TOUCH_PAD_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_PAD_SPEC, 3>>::new(self, 23)
    }
    #[doc = "Bit 27 - Pull-down enable of the pad. 1: internal pull-down enabled. 0: internal pull-down disabled."]
    #[inline(always)]
    pub fn rue(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Pull-up enable of the pad. 1: internal pull-up enabled. 0: internal pull-up disabled."]
    #[inline(always)]
    pub fn rde(&mut self) -> crate::BitWriter<'_, TOUCH_PAD_SPEC> {
        <crate::BitWriter<'_, TOUCH_PAD_SPEC>>::new(self, 28)
    }
    #[doc = "Bits 29:30 - Select the drive strength of the pad. 0: ~5 mA. 1: ~10 mA. 2: ~20 mA. 3: ~40 mA."]
    #[inline(always)]
    pub fn drv(&mut self) -> crate::FieldWriter<'_, TOUCH_PAD_SPEC, 2, DRV, crate::Safe> {
        <crate::FieldWriter<'_, TOUCH_PAD_SPEC, 2, DRV, crate::Safe>>::new(self, 29)
    }
}
#[doc = "`TOUCH_PAD%s` register"]
pub struct TOUCH_PAD_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_PAD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x5200_0000;
}
