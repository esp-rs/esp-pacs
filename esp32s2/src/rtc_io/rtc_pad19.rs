#[doc = "Register `RTC_PAD19` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RTC_PAD19` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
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
    #[doc = "Bit 16 - 1: enable sleep mode. 0: no sleep mode"]
    #[inline(always)]
    pub fn slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:18 - Function selection."]
    #[inline(always)]
    pub fn fun_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bit 19 - 1: use RTC GPIO. 0: use digital GPIO."]
    #[inline(always)]
    pub fn mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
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
    pub fn fun_ie(&mut self) -> crate::BitWriter<'_, RTC_PAD19_SPEC> {
        <crate::BitWriter<'_, RTC_PAD19_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Output enable in sleep mode."]
    #[inline(always)]
    pub fn slp_oe(&mut self) -> crate::BitWriter<'_, RTC_PAD19_SPEC> {
        <crate::BitWriter<'_, RTC_PAD19_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Input enable in sleep mode."]
    #[inline(always)]
    pub fn slp_ie(&mut self) -> crate::BitWriter<'_, RTC_PAD19_SPEC> {
        <crate::BitWriter<'_, RTC_PAD19_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - 1: enable sleep mode. 0: no sleep mode"]
    #[inline(always)]
    pub fn slp_sel(&mut self) -> crate::BitWriter<'_, RTC_PAD19_SPEC> {
        <crate::BitWriter<'_, RTC_PAD19_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:18 - Function selection."]
    #[inline(always)]
    pub fn fun_sel(&mut self) -> crate::FieldWriter<'_, RTC_PAD19_SPEC, 2> {
        <crate::FieldWriter<'_, RTC_PAD19_SPEC, 2>>::new(self, 17)
    }
    #[doc = "Bit 19 - 1: use RTC GPIO. 0: use digital GPIO."]
    #[inline(always)]
    pub fn mux_sel(&mut self) -> crate::BitWriter<'_, RTC_PAD19_SPEC> {
        <crate::BitWriter<'_, RTC_PAD19_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 27 - Pull-down enable of the pad. 1: internal pull-down enabled. 0: internal pull-down disabled."]
    #[inline(always)]
    pub fn rue(&mut self) -> crate::BitWriter<'_, RTC_PAD19_SPEC> {
        <crate::BitWriter<'_, RTC_PAD19_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Pull-up enable of the pad. 1: internal pull-up enabled. 0: internal pull-up disabled."]
    #[inline(always)]
    pub fn rde(&mut self) -> crate::BitWriter<'_, RTC_PAD19_SPEC> {
        <crate::BitWriter<'_, RTC_PAD19_SPEC>>::new(self, 28)
    }
    #[doc = "Bits 29:30 - Select the drive strength of the pad. 0: ~5 mA. 1: ~10 mA. 2: ~20 mA. 3: ~40 mA."]
    #[inline(always)]
    pub fn drv(&mut self) -> crate::FieldWriter<'_, RTC_PAD19_SPEC, 2, DRV, crate::Safe> {
        <crate::FieldWriter<'_, RTC_PAD19_SPEC, 2, DRV, crate::Safe>>::new(self, 29)
    }
}
#[doc = "`RTC_PAD19` register"]
pub struct RTC_PAD19_SPEC;
unsafe impl crate::RegisterSpec for RTC_PAD19_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x5000_0000;
}
